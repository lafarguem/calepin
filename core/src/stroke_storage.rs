use loro::{LoroMap, LoroValue, UndoManager, ValueOrContainer};
use uuid::Uuid;

use crate::storage::{Database, SavedDocument, StorageError};
use crate::stroke::{Stroke, Strokes};

pub struct StrokeStorage {
    saved: SavedDocument,
    undo_manager: UndoManager,
}

impl StrokeStorage {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let saved = SavedDocument::open(database, id)?;
        Ok(Self {
            undo_manager: UndoManager::new(&saved.document),
            saved,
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
        self.saved.document.commit();
        Ok(id)
    }

    pub fn remove<'a>(&self, ids: impl Iterator<Item = &'a String>) -> Result<(), StorageError> {
        for id in ids {
            self.stroke_map().delete(id)?;
        }
        self.saved.document.commit();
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
        self.saved.save()
    }

    fn stroke_map(&self) -> LoroMap {
        self.saved.document.get_map("strokes")
    }
}

fn decoded(value: &ValueOrContainer) -> Option<Stroke> {
    match value {
        ValueOrContainer::Value(LoroValue::Binary(bytes)) => Stroke::from_bytes(bytes),
        _ => None,
    }
}
