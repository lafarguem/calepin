use loro::{LoroDoc, LoroMap, LoroValue, UndoManager, ValueOrContainer};
use uuid::Uuid;

use crate::geometry::Position;
use crate::storage::{Database, SavedDocument, StorageError};
use crate::stroke::{Stroke, Strokes};
use crate::text_layout::Anchor;

const OUTSIDE_UNDO: &str = "outside-undo";

pub struct StrokeStorage {
    saved: SavedDocument,
    undo_manager: UndoManager,
}

impl StrokeStorage {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let saved = SavedDocument::open(database, id)?;
        let mut undo_manager = UndoManager::new(&saved.document);
        undo_manager.add_exclude_origin_prefix(OUTSIDE_UNDO);
        Ok(Self {
            saved,
            undo_manager,
        })
    }

    pub fn refresh(&mut self) -> Result<(), StorageError> {
        self.saved.refresh()
    }

    pub fn strokes(&self) -> Result<Strokes, StorageError> {
        let mut strokes = Ok(Strokes::new());
        self.stroke_map().for_each(|id, value| {
            if let Ok(found) = &mut strokes {
                match decoded(&value) {
                    Some(mut stroke) => {
                        stroke.move_by(self.offset(id));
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
        Ok(id)
    }

    pub fn remove<'a>(&self, ids: impl Iterator<Item = &'a String>) -> Result<(), StorageError> {
        for id in ids {
            self.stroke_map().delete(id)?;
        }
        Ok(())
    }

    pub fn move_by(&self, id: &str, by: Position) -> Result<(), StorageError> {
        let Position { x, y } = self.offset(id).moved(by);
        let bytes = [x.to_le_bytes(), y.to_le_bytes()].concat();
        self.offset_map().insert(id, bytes)?;
        Ok(())
    }

    pub fn anchor(&self, id: &str) -> Option<Anchor> {
        decoded_anchor(&self.anchor_map().get(id)?)
    }

    pub fn set_anchor(&self, id: &str, anchor: &Anchor) -> Result<(), StorageError> {
        self.anchor_map().insert(id, anchor.to_bytes())?;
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

    pub fn save_outside_undo(&mut self) -> Result<(), StorageError> {
        self.saved.document.set_next_commit_origin(OUTSIDE_UNDO);
        self.saved.save()
    }

    fn offset(&self, id: &str) -> Position {
        self.offset_map()
            .get(id)
            .and_then(|value| decoded_offset(&value))
            .unwrap_or(Position { x: 0.0, y: 0.0 })
    }

    fn offset_map(&self) -> LoroMap {
        self.saved.document.get_map("offsets")
    }

    fn anchor_map(&self) -> LoroMap {
        anchor_map(&self.saved.document)
    }

    fn stroke_map(&self) -> LoroMap {
        self.saved.document.get_map("strokes")
    }
}

pub fn attach_to_same_characters(
    ink: &LoroDoc,
    from: &LoroDoc,
    to: &LoroDoc,
) -> Result<(), StorageError> {
    let anchors = anchor_map(ink);
    let mut moved = Vec::new();
    anchors.for_each(|id, value| {
        let anchor = decoded_anchor(&value);
        if let Some(anchor) = anchor.and_then(|anchor| anchor.on_same_character(from, to)) {
            moved.push((id.to_owned(), anchor));
        }
    });
    for (id, anchor) in moved {
        anchors.insert(&id, anchor.to_bytes())?;
    }
    Ok(())
}

fn anchor_map(document: &LoroDoc) -> LoroMap {
    document.get_map("anchors")
}

fn decoded_anchor(value: &ValueOrContainer) -> Option<Anchor> {
    match value {
        ValueOrContainer::Value(LoroValue::Binary(bytes)) => Anchor::from_bytes(bytes),
        _ => None,
    }
}

fn decoded(value: &ValueOrContainer) -> Option<Stroke> {
    match value {
        ValueOrContainer::Value(LoroValue::Binary(bytes)) => Stroke::from_bytes(bytes),
        _ => None,
    }
}

fn decoded_offset(value: &ValueOrContainer) -> Option<Position> {
    let ValueOrContainer::Value(LoroValue::Binary(bytes)) = value else {
        return None;
    };
    let (&[x, y], []) = bytes.as_chunks::<4>() else {
        return None;
    };
    Some(Position {
        x: f32::from_le_bytes(x),
        y: f32::from_le_bytes(y),
    })
}
