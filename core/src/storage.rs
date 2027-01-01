use std::fs;
use std::path::Path;
use std::sync::Arc;

use loro::{ExportMode, IdSpan, LoroDoc, VersionVector};
use parking_lot::Mutex;
use rusqlite::{Connection, params};

const FILE_NAME: &str = "calepin.sqlite";
const SECONDS_PER_DATED_CHANGE: i64 = 60;
const MAX_CHANGES_PER_DOCUMENT: usize = 1000;
pub const MAX_CHANGE_BYTES: usize = 262_144;

pub type Database = Arc<Mutex<Connection>>;

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum StorageError {
    #[error("The notebook folder cannot be created: {0}")]
    Folder(#[from] std::io::Error),
    #[error("The notebook file cannot be read or written: {0}")]
    File(#[from] rusqlite::Error),
    #[error("The notebook contents are damaged: {0}")]
    Contents(#[from] loro::LoroError),
    #[error("The latest changes cannot be prepared for saving: {0}")]
    Changes(#[from] loro::LoroEncodeError),
    #[error("The latest text cannot be compared with the saved text: {0}")]
    Text(#[from] loro::UpdateTimeoutError),
    #[error("The notebook contains a damaged stroke")]
    Stroke,
    #[error("The notebook contains a damaged page")]
    Page,
    #[error("A folder cannot be moved into itself or into a deleted folder")]
    Destination,
}

pub fn open_database(folder: &Path) -> Result<Database, StorageError> {
    fs::create_dir_all(folder)?;
    let connection = Connection::open(folder.join(FILE_NAME))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    with_tables(connection)
}

pub fn open_temporary_database() -> Result<Database, StorageError> {
    with_tables(Connection::open_in_memory()?)
}

fn with_tables(connection: Connection) -> Result<Database, StorageError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS changes (
            sequence INTEGER PRIMARY KEY,
            document TEXT NOT NULL,
            bytes BLOB NOT NULL
        );
        CREATE INDEX IF NOT EXISTS changes_by_document ON changes (document, sequence);
        CREATE TABLE IF NOT EXISTS sync (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            key BLOB NOT NULL,
            device BLOB NOT NULL,
            last_sequence INTEGER NOT NULL
        );",
    )?;
    if !connection.column_exists(None, "changes", "is_uploaded")? {
        connection.execute_batch(
            "ALTER TABLE changes ADD COLUMN is_uploaded INTEGER NOT NULL DEFAULT 0;",
        )?;
    }
    connection.execute_batch(
        "CREATE INDEX IF NOT EXISTS unsent_changes ON changes (sequence) WHERE is_uploaded = 0;",
    )?;
    Ok(Arc::new(Mutex::new(connection)))
}

pub fn documents_of_page(database: &Database, page_id: &str) -> Result<Vec<String>, StorageError> {
    let ids = database
        .lock()
        .prepare(
            "SELECT DISTINCT document FROM changes
             WHERE document = ?1 OR (document >= ?1 || '/' AND document < ?1 || '0')
             ORDER BY document",
        )?
        .query_map([page_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

pub fn save_new_document(
    database: &Database,
    id: &str,
    document: &LoroDoc,
) -> Result<(), StorageError> {
    let changes = changes_since(document, &VersionVector::default())?;
    insert_changes(&database.lock(), id, &changes, false)
}

pub fn delete_documents(database: &Database, ids: &[String]) -> Result<(), StorageError> {
    let mut database = database.lock();
    let transaction = database.transaction()?;
    for id in ids {
        delete_changes(&transaction, id)?;
        transaction.execute(
            "DELETE FROM changes WHERE document >= ?1 || '/' AND document < ?1 || '0'",
            [id],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn split_large_changes(database: &Database) -> Result<(), StorageError> {
    let large: Vec<String> = database
        .lock()
        .prepare(&format!(
            "SELECT DISTINCT document FROM changes WHERE length(bytes) > {MAX_CHANGE_BYTES}"
        ))?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for id in large {
        load(&mut database.lock(), &id, |_| true)?;
    }
    Ok(())
}

pub struct SavedDocument {
    pub document: LoroDoc,
    pub id: String,
    database: Database,
    saved_version: VersionVector,
}

impl SavedDocument {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let document = load(&mut database.lock(), id, |changes| {
            changes > MAX_CHANGES_PER_DOCUMENT
        })?;
        Ok(Self {
            saved_version: document.oplog_vv(),
            document,
            database,
            id: id.to_owned(),
        })
    }

    pub fn save(&mut self) -> Result<(), StorageError> {
        self.document.commit();
        let version = self.document.oplog_vv();
        if version != self.saved_version {
            let changes = changes_since(&self.document, &self.saved_version)?;
            let mut database = self.database.lock();
            let transaction = database.transaction()?;
            insert_changes(&transaction, &self.id, &changes, false)?;
            transaction.commit()?;
            self.saved_version = version;
        }
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<(), StorageError> {
        self.save()?;
        let changes = saved_changes(&self.database.lock(), &self.id)?;
        self.document.import_batch(&changes)?;
        self.saved_version = self.document.oplog_vv();
        Ok(())
    }
}

fn load(
    database: &mut Connection,
    id: &str,
    must_merge: impl Fn(usize) -> bool,
) -> Result<LoroDoc, StorageError> {
    let changes = saved_changes(database, id)?;
    let document = LoroDoc::new();
    document.set_record_timestamp(true);
    document.set_change_merge_interval(SECONDS_PER_DATED_CHANGE);
    let is_complete = document.import_batch(&changes)?.pending.is_none();
    if is_complete && must_merge(changes.len()) {
        let merged = changes_since(&document, &VersionVector::default())?;
        let transaction = database.transaction()?;
        let are_uploaded = transaction.query_row(
            "SELECT MIN(is_uploaded) FROM changes WHERE document = ?1",
            [id],
            |row| row.get(0),
        )?;
        delete_changes(&transaction, id)?;
        insert_changes(&transaction, id, &merged, are_uploaded)?;
        transaction.commit()?;
    }
    Ok(document)
}

fn changes_since(
    document: &LoroDoc,
    version: &VersionVector,
) -> Result<Vec<Vec<u8>>, StorageError> {
    let latest = document.oplog_vv();
    let spans = latest
        .iter()
        .map(|(peer, end)| IdSpan::new(*peer, version.get(peer).copied().unwrap_or(0), *end))
        .filter(|span| span.counter.start < span.counter.end);
    changes_in_pieces(document, spans.collect())
}

fn changes_in_pieces(document: &LoroDoc, spans: Vec<IdSpan>) -> Result<Vec<Vec<u8>>, StorageError> {
    let bytes = document.export(ExportMode::updates_in_range(spans.as_slice()))?;
    let total: i32 = spans
        .iter()
        .map(|span| span.counter.end - span.counter.start)
        .sum();
    if bytes.len() <= MAX_CHANGE_BYTES || total < 2 {
        return Ok(vec![bytes]);
    }
    let (mut first, mut second) = (Vec::new(), Vec::new());
    let mut left = total / 2;
    for span in spans {
        let (start, end) = (span.counter.start, span.counter.end);
        let middle = end.min(start + left);
        left -= middle - start;
        if start < middle {
            first.push(IdSpan::new(span.peer, start, middle));
        }
        if middle < end {
            second.push(IdSpan::new(span.peer, middle, end));
        }
    }
    let mut pieces = changes_in_pieces(document, first)?;
    pieces.extend(changes_in_pieces(document, second)?);
    Ok(pieces)
}

fn saved_changes(connection: &Connection, id: &str) -> Result<Vec<Vec<u8>>, StorageError> {
    let changes = connection
        .prepare("SELECT bytes FROM changes WHERE document = ?1 ORDER BY sequence")?
        .query_map([id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(changes)
}

fn delete_changes(connection: &Connection, id: &str) -> Result<(), StorageError> {
    connection.execute("DELETE FROM changes WHERE document = ?1", [id])?;
    Ok(())
}

fn insert_changes(
    connection: &Connection,
    id: &str,
    changes: &[Vec<u8>],
    are_uploaded: bool,
) -> Result<(), StorageError> {
    for bytes in changes {
        connection.execute(
            "INSERT INTO changes (document, bytes, is_uploaded) VALUES (?1, ?2, ?3)",
            params![id, bytes, are_uploaded],
        )?;
    }
    Ok(())
}
