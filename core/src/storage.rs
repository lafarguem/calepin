use std::fs;
use std::path::Path;

use loro::{ExportMode, LoroDoc, LoroMap, LoroValue, UndoManager, ValueOrContainer, VersionVector};
use rusqlite::Connection;
use uuid::Uuid;

use crate::stroke::{Stroke, Strokes};

const FILE_NAME: &str = "calepin.sqlite";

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
    #[error("The notebook contains a damaged stroke")]
    Stroke,
}

pub struct StrokeStorage {
    database: Connection,
    document: LoroDoc,
    undo_manager: UndoManager,
    saved_version: VersionVector,
}

impl StrokeStorage {
    pub fn open(folder: &Path) -> Result<Self, StorageError> {
        fs::create_dir_all(folder)?;
        let database = Connection::open(folder.join(FILE_NAME))?;
        database.pragma_update(None, "journal_mode", "WAL")?;
        database.pragma_update(None, "synchronous", "NORMAL")?;
        database.execute(
            "CREATE TABLE IF NOT EXISTS whiteboard_changes (
                sequence INTEGER PRIMARY KEY,
                bytes BLOB NOT NULL
            )",
            [],
        )?;
        let changes = database
            .prepare("SELECT bytes FROM whiteboard_changes ORDER BY sequence")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<Vec<u8>>, _>>()?;
        let document = LoroDoc::new();
        document.import_batch(&changes)?;
        Ok(Self {
            database,
            undo_manager: UndoManager::new(&document),
            saved_version: document.oplog_vv(),
            document,
        })
    }

    pub fn strokes(&self) -> Result<Strokes, StorageError> {
        let mut strokes = Ok(Strokes::new());
        self.stroke_map().for_each(|id, value| {
            if let Ok(found) = &mut strokes {
                match decoded(&value) {
                    Some(stroke) => {
                        found.insert(id.to_owned(), stroke);
                    }
                    None => strokes = Err(StorageError::Stroke),
                }
            }
        });
        strokes
    }

    pub fn add(&self, stroke: &Stroke) -> Result<String, StorageError> {
        let id = Uuid::now_v7().to_string();
        self.stroke_map().insert(&id, stroke.to_bytes())?;
        self.document.commit();
        Ok(id)
    }

    pub fn remove<'a>(&self, ids: impl Iterator<Item = &'a String>) -> Result<(), StorageError> {
        for id in ids {
            self.stroke_map().delete(id)?;
        }
        self.document.commit();
        Ok(())
    }

    pub fn undo(&mut self) -> Result<(), StorageError> {
        self.undo_manager.undo()?;
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), StorageError> {
        self.undo_manager.redo()?;
        Ok(())
    }

    pub fn save(&mut self) -> Result<(), StorageError> {
        let version = self.document.oplog_vv();
        if version != self.saved_version {
            let changes = self
                .document
                .export(ExportMode::updates(&self.saved_version))?;
            self.database.execute(
                "INSERT INTO whiteboard_changes (bytes) VALUES (?1)",
                [changes],
            )?;
            self.saved_version = version;
        }
        Ok(())
    }

    fn stroke_map(&self) -> LoroMap {
        self.document.get_map("strokes")
    }
}

fn decoded(value: &ValueOrContainer) -> Option<Stroke> {
    match value {
        ValueOrContainer::Value(LoroValue::Binary(bytes)) => Stroke::from_bytes(bytes),
        _ => None,
    }
}
