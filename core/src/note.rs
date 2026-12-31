use loro::{LoroText, UpdateOptions};
use parking_lot::Mutex;

use crate::board::Board;
use crate::markdown::first_line_without_symbols;
use crate::storage::{Database, SavedDocument, StorageError};

#[derive(uniffi::Object)]
pub struct Note {
    database: Database,
    id: String,
    saved: Mutex<SavedDocument>,
}

impl Note {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let saved = SavedDocument::open(database.clone(), id)?;
        Ok(Self {
            database,
            id: id.to_owned(),
            saved: Mutex::new(saved),
        })
    }
}

#[uniffi::export]
impl Note {
    pub fn text(&self) -> String {
        text(&self.saved.lock()).to_string()
    }

    pub fn first_line(&self) -> String {
        first_line_without_symbols(&self.text())
    }

    pub fn open_sketch(&self, sketch: &str) -> Result<Board, StorageError> {
        Board::open(self.database.clone(), &format!("{}/{sketch}", self.id))
    }

    pub fn set_text(&self, new_text: &str) -> Result<(), StorageError> {
        let mut saved = self.saved.lock();
        text(&saved).update(new_text, UpdateOptions::default())?;
        saved.save()
    }
}

fn text(saved: &SavedDocument) -> LoroText {
    saved.document.get_text("text")
}
