use std::collections::BTreeMap;
use std::iter::successors;

use loro::{LoroMap, LoroValue, ValueOrContainer};
use uuid::Uuid;

use crate::search::folded;
use crate::storage::{Database, SavedDocument, StorageError};

const DOCUMENT_ID: &str = "index";
const KINDS: &str = "kinds";
const NAMES: &str = "names";
const FOLDERS: &str = "folders";
const DELETED: &str = "deleted";
const MAPS: [&str; 4] = [KINDS, NAMES, FOLDERS, DELETED];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, uniffi::Enum)]
pub enum ItemKind {
    Folder,
    Note,
    Whiteboard,
}

impl ItemKind {
    const ALL: [Self; 3] = [Self::Folder, Self::Note, Self::Whiteboard];

    const fn saved_name(self) -> &'static str {
        match self {
            Self::Folder => "folder",
            Self::Note => "note",
            Self::Whiteboard => "whiteboard",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub kind: ItemKind,
    pub name: String,
    folder_id: Option<String>,
    pub is_marked_deleted: bool,
}

pub struct Index {
    saved: SavedDocument,
}

impl Index {
    pub fn open(database: Database) -> Result<Self, StorageError> {
        let saved = SavedDocument::open(database, DOCUMENT_ID)?;
        Ok(Self { saved })
    }

    pub fn tree(&self) -> Result<Tree, StorageError> {
        let ids: Vec<String> = self.map(KINDS).keys().map(|id| id.to_string()).collect();
        let mut entries = ids
            .into_iter()
            .map(|id| self.entry(id))
            .collect::<Result<Vec<_>, _>>()?;
        place_looped_folders_at_top(&mut entries);
        entries.sort_unstable_by(|a, b| {
            let is_page = |entry: &Entry| entry.kind != ItemKind::Folder;
            is_page(a).cmp(&is_page(b)).then_with(|| b.id.cmp(&a.id))
        });
        Ok(Tree { entries })
    }

    pub fn refresh(&mut self) -> Result<(), StorageError> {
        self.saved.refresh()
    }

    pub fn create(
        &mut self,
        kind: ItemKind,
        name: &str,
        folder_id: Option<String>,
    ) -> Result<String, StorageError> {
        let id = Uuid::now_v7().to_string();
        self.map(KINDS).insert(&id, kind.saved_name())?;
        self.map(NAMES).insert(&id, name)?;
        self.place(&id, folder_id)?;
        Ok(id)
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), StorageError> {
        self.map(NAMES).insert(id, name)?;
        self.saved.save()
    }

    pub fn place(&mut self, id: &str, folder_id: Option<String>) -> Result<(), StorageError> {
        match folder_id {
            Some(folder_id) => self.map(FOLDERS).insert(id, folder_id)?,
            None => remove(&self.map(FOLDERS), id)?,
        }
        self.saved.save()
    }

    pub fn mark_deleted(&mut self, id: &str) -> Result<(), StorageError> {
        self.map(DELETED).insert(id, true)?;
        self.saved.save()
    }

    pub fn unmark_deleted(&mut self, id: &str) -> Result<(), StorageError> {
        remove(&self.map(DELETED), id)?;
        self.saved.save()
    }

    pub fn forget(&mut self, ids: &[String]) -> Result<(), StorageError> {
        for id in ids {
            for map in MAPS {
                remove(&self.map(map), id)?;
            }
        }
        self.saved.save()
    }

    fn entry(&self, id: String) -> Result<Entry, StorageError> {
        let kind = self.text(KINDS, &id).ok_or(StorageError::Page)?;
        Ok(Entry {
            kind: ItemKind::ALL
                .into_iter()
                .find(|known| known.saved_name() == kind)
                .ok_or(StorageError::Page)?,
            name: self.text(NAMES, &id).ok_or(StorageError::Page)?,
            folder_id: self.text(FOLDERS, &id),
            is_marked_deleted: self.map(DELETED).get(&id).is_some(),
            id,
        })
    }

    fn map(&self, name: &str) -> LoroMap {
        self.saved.document.get_map(name)
    }

    fn text(&self, map: &str, id: &str) -> Option<String> {
        match self.map(map).get(id) {
            Some(ValueOrContainer::Value(LoroValue::String(text))) => Some(text.to_string()),
            _ => None,
        }
    }
}

fn remove(map: &LoroMap, id: &str) -> Result<(), StorageError> {
    if map.get(id).is_some() {
        map.delete(id)?;
    }
    Ok(())
}

fn place_looped_folders_at_top(entries: &mut [Entry]) {
    let folders: BTreeMap<String, Option<String>> = entries
        .iter()
        .map(|entry| (entry.id.clone(), entry.folder_id.clone()))
        .collect();
    let outer = |id: &String| folders.get(id).cloned().flatten();
    for entry in entries {
        let enclosing: Vec<String> =
            successors(outer(&entry.id), |id| outer(id).filter(|_| *id != entry.id))
                .take(folders.len())
                .collect();
        let is_looped = enclosing.last() == Some(&entry.id);
        if is_looped && enclosing.iter().min() == Some(&entry.id) {
            entry.folder_id = None;
        }
    }
}

pub struct Tree {
    entries: Vec<Entry>,
}

impl Tree {
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn page_named(&self, name: &str) -> Option<&Entry> {
        self.live_pages()
            .find(|page| page.name == name)
            .or_else(|| {
                self.live_pages()
                    .find(|page| folded(&page.name) == folded(name))
            })
    }

    pub fn live_pages(&self) -> impl DoubleEndedIterator<Item = &Entry> {
        self.entries
            .iter()
            .filter(|entry| entry.kind != ItemKind::Folder && !self.is_deleted(entry))
    }

    pub fn unused_page_name(&self, name: &str, named_id: Option<&str>) -> String {
        let is_used = |candidate: &str| {
            self.live_pages()
                .any(|page| page.name == candidate && Some(page.id.as_str()) != named_id)
        };
        let mut candidate = name.to_owned();
        let mut number = 2;
        while is_used(&candidate) {
            candidate = format!("{name} {number}");
            number += 1;
        }
        candidate
    }

    pub fn folder(&self, entry: &Entry) -> Option<&Entry> {
        entry.folder_id.as_deref().and_then(|id| self.entry(id))
    }

    pub fn is_deleted(&self, entry: &Entry) -> bool {
        self.with_enclosing_folders(entry)
            .any(|entry| entry.is_marked_deleted)
    }

    pub fn is_inside_or_same(&self, entry: &Entry, outer_id: &str) -> bool {
        self.with_enclosing_folders(entry)
            .any(|entry| entry.id == outer_id)
    }

    pub fn contents<'a>(&'a self, folder: Option<&'a Entry>) -> impl Iterator<Item = &'a Entry> {
        self.entries
            .iter()
            .filter(move |entry| !entry.is_marked_deleted && self.folder(entry) == folder)
    }

    pub fn with_all_contents<'a>(&'a self, entry: &'a Entry) -> Vec<&'a Entry> {
        let inner = self
            .contents(Some(entry))
            .flat_map(|inner| self.with_all_contents(inner));
        std::iter::once(entry).chain(inner).collect()
    }

    pub fn path(&self, entry: &Entry) -> String {
        let mut names: Vec<&str> = self
            .with_enclosing_folders(entry)
            .map(|entry| entry.name.as_str())
            .collect();
        names.reverse();
        names.join(" / ")
    }

    pub fn with_enclosing_folders<'a>(
        &'a self,
        entry: &'a Entry,
    ) -> impl Iterator<Item = &'a Entry> {
        successors(Some(entry), |entry| self.folder(entry))
    }
}
