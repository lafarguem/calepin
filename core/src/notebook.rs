use std::path::Path;

use loro::{LoroMap, LoroValue, ValueOrContainer};
use parking_lot::Mutex;
use rusqlite::params;
use uuid::Uuid;

use crate::board::Board;
use crate::note::Note;
use crate::storage::{Database, SavedDocument, StorageError, open_database};

const INDEX_ID: &str = "index";
const NOTE: &str = "note";
const WHITEBOARD: &str = "whiteboard";

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PageKind {
    Note,
    Whiteboard,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Page {
    pub id: String,
    pub kind: PageKind,
    pub name: String,
}

#[derive(uniffi::Object)]
pub struct Notebook {
    database: Database,
    index: Mutex<SavedDocument>,
}

#[uniffi::export]
impl Notebook {
    #[uniffi::constructor]
    pub fn open(folder: &str) -> Result<Self, StorageError> {
        let database = open_database(Path::new(folder))?;
        let notebook = Self {
            index: Mutex::new(SavedDocument::open(database.clone(), INDEX_ID)?),
            database,
        };
        notebook.adopt_whiteboard_from_version_0_1()?;
        Ok(notebook)
    }

    pub fn pages_newest_first(&self) -> Result<Vec<Page>, StorageError> {
        let index = self.index.lock();
        let (kinds, names) = (kinds(&index), names(&index));
        let mut ids: Vec<String> = kinds.keys().map(|id| id.to_string()).collect();
        ids.sort_unstable_by(|a, b| b.cmp(a));
        ids.into_iter()
            .map(|id| {
                let kind = match string(&kinds, &id)?.as_str() {
                    NOTE => PageKind::Note,
                    WHITEBOARD => PageKind::Whiteboard,
                    _ => return Err(StorageError::Page),
                };
                let name = string(&names, &id)?;
                Ok(Page { id, kind, name })
            })
            .collect()
    }

    pub fn create_page(&self, kind: PageKind, name: &str) -> Result<Page, StorageError> {
        let id = Uuid::now_v7().to_string();
        let mut index = self.index.lock();
        let kind_name = match kind {
            PageKind::Note => NOTE,
            PageKind::Whiteboard => WHITEBOARD,
        };
        kinds(&index).insert(&id, kind_name)?;
        names(&index).insert(&id, name)?;
        index.save()?;
        let name = name.to_owned();
        Ok(Page { id, kind, name })
    }

    pub fn rename_page(&self, id: &str, name: &str) -> Result<(), StorageError> {
        let mut index = self.index.lock();
        names(&index).insert(id, name)?;
        index.save()
    }

    pub fn open_note(&self, id: &str) -> Result<Note, StorageError> {
        Note::open(self.database.clone(), id)
    }

    pub fn open_whiteboard(&self, id: &str) -> Result<Board, StorageError> {
        Board::open(self.database.clone(), id)
    }
}

impl Notebook {
    fn adopt_whiteboard_from_version_0_1(&self) -> Result<(), StorageError> {
        let exists = self
            .database
            .lock()
            .table_exists(None, "whiteboard_changes")?;
        if exists {
            let page = self.create_page(PageKind::Whiteboard, "Whiteboard")?;
            let mut database = self.database.lock();
            let transaction = database.transaction()?;
            transaction.execute(
                "INSERT INTO changes (document, bytes)
                 SELECT ?1, bytes FROM whiteboard_changes ORDER BY sequence",
                params![page.id],
            )?;
            transaction.execute("DROP TABLE whiteboard_changes", [])?;
            transaction.commit()?;
        }
        Ok(())
    }
}

fn kinds(index: &SavedDocument) -> LoroMap {
    index.document.get_map("kinds")
}

fn names(index: &SavedDocument) -> LoroMap {
    index.document.get_map("names")
}

fn string(map: &LoroMap, id: &str) -> Result<String, StorageError> {
    match map.get(id) {
        Some(ValueOrContainer::Value(LoroValue::String(text))) => Ok(text.to_string()),
        _ => Err(StorageError::Page),
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    fn open(folder: &TempDir) -> Notebook {
        Notebook::open(folder.path().to_str().unwrap()).unwrap()
    }

    #[test]
    fn pages_and_their_text_are_kept_after_reopening() {
        let folder = tempfile::tempdir().unwrap();
        let notebook = open(&folder);
        let recipe = notebook.create_page(PageKind::Note, "Recipe").unwrap();
        let plan = notebook.create_page(PageKind::Whiteboard, "Plan").unwrap();
        let note = notebook.open_note(&recipe.id).unwrap();
        note.set_text("# Crêpes\n\neggs 🥚").unwrap();
        note.set_text("# Crêpes\n\nmilk, eggs 🥚🥚").unwrap();
        notebook.rename_page(&recipe.id, "Crêpes").unwrap();
        drop((note, notebook));

        let notebook = open(&folder);
        let renamed = Page {
            name: "Crêpes".to_owned(),
            ..recipe
        };
        assert_eq!(
            notebook.pages_newest_first().unwrap(),
            [plan, renamed.clone()]
        );
        let note = notebook.open_note(&renamed.id).unwrap();
        assert_eq!(note.text(), "# Crêpes\n\nmilk, eggs 🥚🥚");
    }

    #[test]
    fn long_typing_sessions_survive_merging_their_changes() {
        let folder = tempfile::tempdir().unwrap();
        let notebook = open(&folder);
        let first = notebook.create_page(PageKind::Note, "First").unwrap();
        let other = notebook.create_page(PageKind::Note, "Other").unwrap();
        notebook
            .open_note(&other.id)
            .unwrap()
            .set_text("kept")
            .unwrap();
        let note = notebook.open_note(&first.id).unwrap();
        let mut typed = String::new();
        for _ in 0..=1000 {
            typed.push('a');
            note.set_text(&typed).unwrap();
        }
        for _ in 0..2 {
            let note = notebook.open_note(&first.id).unwrap();
            assert_eq!(note.text(), typed);
            typed.push('b');
            note.set_text(&typed).unwrap();
        }
        assert_eq!(notebook.open_note(&other.id).unwrap().text(), "kept");
    }

    #[test]
    fn whiteboard_from_version_0_1_becomes_a_page_once() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(
            folder.path().join("calepin.sqlite"),
            include_bytes!("../tests/version_0_1.sqlite"),
        )
        .unwrap();
        for _ in 0..2 {
            let notebook = open(&folder);
            let pages = notebook.pages_newest_first().unwrap();
            assert_eq!(pages.len(), 1);
            assert_eq!(pages[0].name, "Whiteboard");
            let board = notebook.open_whiteboard(&pages[0].id).unwrap();
            assert_eq!(board.stroke_ids().len(), 3);
        }
    }
}
