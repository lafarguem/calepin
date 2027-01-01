use loro::{LoroDoc, LoroText, UpdateOptions};
use parking_lot::Mutex;

use crate::board::Board;
use crate::geometry::Position;
use crate::markdown::first_line_without_symbols;
use crate::sketch::{FormerSketch, TextWithFormerSketches, is_sketch};
use crate::storage::{Database, SavedDocument, StorageError};
use crate::stroke::{Bounds, Stroke};
use crate::text_position::utf16_length;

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
        text(&self.saved.lock().document).to_string()
    }

    pub fn refresh(&self) -> Result<String, StorageError> {
        let mut saved = self.saved.lock();
        saved.refresh()?;
        Ok(text(&saved.document).to_string())
    }

    pub fn first_line(&self) -> String {
        first_line_without_symbols(&self.text())
    }

    pub fn open_ink(&self) -> Result<Board, StorageError> {
        let text = self.saved.lock().document.clone();
        Board::open_over_text(self.database.clone(), &format!("{}/ink", self.id), text)
    }

    pub fn text_with_empty_lines_for_sketches(
        &self,
        line_height: f32,
    ) -> Result<TextWithFormerSketches, StorageError> {
        let mut text = String::new();
        let mut sketches = Vec::new();
        for line in self.text().split_inclusive('\n') {
            let Some(sketch) = line.chars().find(|character| is_sketch(*character)) else {
                text.push_str(line);
                continue;
            };
            let id = sketch.to_string();
            let bottom = self.open_former_sketch(&id)?.bottom();
            if bottom > 0.0 {
                sketches.push(FormerSketch {
                    id,
                    start_utf16: utf16_length(&text),
                });
                let mut covered = 0.0;
                while covered <= bottom {
                    text.push('\n');
                    covered += line_height;
                }
            }
        }
        Ok(TextWithFormerSketches { text, sketches })
    }

    pub fn adopt_sketch(&self, ink: &Board, sketch_id: &str, top: f32) -> Result<(), StorageError> {
        ink.adopt_strokes(
            &self.open_former_sketch(sketch_id)?,
            Position { x: 0.0, y: top },
        )
    }

    pub fn set_text(&self, new_text: &str) -> Result<(), StorageError> {
        let mut saved = self.saved.lock();
        text(&saved.document).update(new_text, UpdateOptions::default())?;
        saved.save()
    }
}

impl Note {
    pub fn text_and_drawings(&self) -> Result<(String, Vec<Stroke>), StorageError> {
        let (sketches, text): (String, String) = self.text().chars().partition(|c| is_sketch(*c));
        let mut strokes = self.open_ink()?.saved_strokes()?;
        for sketch in sketches.chars() {
            let bottom = Bounds::around(strokes.iter()).map_or(0.0, |drawn| drawn.max.y);
            for mut stroke in self
                .open_former_sketch(&sketch.to_string())?
                .saved_strokes()?
            {
                stroke.move_by(Position { x: 0.0, y: bottom });
                strokes.push(stroke);
            }
        }
        Ok((text, strokes))
    }

    fn open_former_sketch(&self, sketch_id: &str) -> Result<Board, StorageError> {
        Board::open(self.database.clone(), &format!("{}/{sketch_id}", self.id))
    }
}

pub fn text(document: &LoroDoc) -> LoroText {
    document.get_text("text")
}
