use std::fs;
use std::path::Path;
use std::sync::Arc;

use loro::{ExportMode, LoroDoc, VersionVector};
use parking_lot::Mutex;
use rusqlite::{Connection, params};

const FILE_NAME: &str = "calepin.sqlite";
const MAX_CHANGES_PER_DOCUMENT: usize = 1000;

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
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS changes (
            sequence INTEGER PRIMARY KEY,
            document TEXT NOT NULL,
            bytes BLOB NOT NULL
        );
        CREATE INDEX IF NOT EXISTS changes_by_document ON changes (document, sequence);",
    )?;
    Ok(Arc::new(Mutex::new(connection)))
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

pub struct SavedDocument {
    pub document: LoroDoc,
    database: Database,
    id: String,
    saved_version: VersionVector,
}

impl SavedDocument {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let changes = database
            .lock()
            .prepare("SELECT bytes FROM changes WHERE document = ?1 ORDER BY sequence")?
            .query_map([id], |row| row.get(0))?
            .collect::<Result<Vec<Vec<u8>>, _>>()?;
        let document = LoroDoc::new();
        document.import_batch(&changes)?;
        let saved = Self {
            saved_version: document.oplog_vv(),
            document,
            database,
            id: id.to_owned(),
        };
        if changes.len() > MAX_CHANGES_PER_DOCUMENT {
            saved.merge_changes()?;
        }
        Ok(saved)
    }

    pub fn save(&mut self) -> Result<(), StorageError> {
        self.document.commit();
        let version = self.document.oplog_vv();
        if version != self.saved_version {
            let changes = self
                .document
                .export(ExportMode::updates(&self.saved_version))?;
            insert_changes(&self.database.lock(), &self.id, &changes)?;
            self.saved_version = version;
        }
        Ok(())
    }

    fn merge_changes(&self) -> Result<(), StorageError> {
        let changes = self.document.export(ExportMode::all_updates())?;
        let mut database = self.database.lock();
        let transaction = database.transaction()?;
        delete_changes(&transaction, &self.id)?;
        insert_changes(&transaction, &self.id, &changes)?;
        transaction.commit()?;
        Ok(())
    }
}

fn delete_changes(connection: &Connection, id: &str) -> Result<(), StorageError> {
    connection.execute("DELETE FROM changes WHERE document = ?1", [id])?;
    Ok(())
}

fn insert_changes(connection: &Connection, id: &str, changes: &[u8]) -> Result<(), StorageError> {
    connection.execute(
        "INSERT INTO changes (document, bytes) VALUES (?1, ?2)",
        params![id, changes],
    )?;
    Ok(())
}
