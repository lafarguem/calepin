use std::path::Path;

use parking_lot::Mutex;
use rusqlite::params;

use crate::board::Board;
use crate::export::{ExportedFile, exported_files, shared_files};
use crate::history::{PageHistory, PageVersion};
use crate::index::{Entry, Index, ItemKind, Tree};
use crate::item_list::{Destination, Item, ListDirection, RowBuilder, RowLists, destinations};
use crate::links::with_renamed_links;
use crate::markdown::{LinkedPage, MarkdownSpan, markdown_spans};
use crate::note::Note;
use crate::search::Search;
use crate::storage::{Database, StorageError, delete_documents, open_database};
use crate::sync::{self, CloudflareServer, Server, SyncError};
use crate::sync_key::SyncKey;

#[derive(uniffi::Object)]
pub struct Notebook {
    database: Database,
    index: Mutex<Index>,
    sync: Mutex<()>,
}

#[uniffi::export]
impl Notebook {
    #[uniffi::constructor]
    pub fn open(folder: &str) -> Result<Self, StorageError> {
        let database = open_database(Path::new(folder))?;
        let notebook = Self {
            index: Mutex::new(Index::open(database.clone())?),
            sync: Mutex::new(()),
            database,
        };
        notebook.adopt_whiteboard_from_version_0_1()?;
        let tree = notebook.index.lock().tree()?;
        notebook.number_repeated_names(&tree, tree.live_pages().rev())?;
        Ok(notebook)
    }

    pub fn row_lists(
        &self,
        expanded_folder_ids: &[String],
        direction: ListDirection,
    ) -> Result<RowLists, StorageError> {
        let tree = self.index.lock().tree()?;
        let builder = RowBuilder::new(&tree, expanded_folder_ids, direction);
        let deleted = tree.entries().filter(|entry| entry.is_marked_deleted);
        Ok(RowLists {
            main: builder.rows(tree.contents(None), 0),
            recently_deleted: builder.rows(deleted, 0),
        })
    }

    pub fn item(&self, id: &str) -> Result<Option<Item>, StorageError> {
        let tree = self.index.lock().tree()?;
        Ok(tree.entry(id).map(|entry| Item::new(&tree, entry)))
    }

    pub fn create_item(
        &self,
        kind: ItemKind,
        name: &str,
        folder_id: Option<String>,
    ) -> Result<Item, StorageError> {
        let mut index = self.index.lock();
        let name = match kind {
            ItemKind::Folder => name.to_owned(),
            ItemKind::Note | ItemKind::Whiteboard => index.tree()?.unused_page_name(name, None),
        };
        let id = index.create(kind, &name, folder_id)?;
        Ok(Item {
            id,
            kind,
            name,
            is_deleted: false,
        })
    }

    pub fn rename_item(&self, id: &str, name: &str) -> Result<(), StorageError> {
        let mut index = self.index.lock();
        let tree = index.tree()?;
        let name = match tree.entry(id).ok_or(StorageError::Page)?.kind {
            ItemKind::Folder => name.to_owned(),
            ItemKind::Note | ItemKind::Whiteboard => tree.unused_page_name(name, Some(id)),
        };
        let is_renamed = |linked: &str| tree.page_named(linked).is_some_and(|page| page.id == id);
        for entry in tree.entries().filter(|entry| entry.kind == ItemKind::Note) {
            let note = self.open_note(&entry.id)?;
            if let Some(text) = with_renamed_links(&note.text(), is_renamed, &name) {
                note.set_text(&text)?;
            }
        }
        index.rename(id, &name)
    }

    pub fn destinations(&self, id: &str) -> Result<Vec<Destination>, StorageError> {
        let tree = self.index.lock().tree()?;
        let moved = tree.entry(id).ok_or(StorageError::Page)?;
        Ok(destinations(&tree, moved))
    }

    pub fn move_item(&self, id: &str, destination: &Destination) -> Result<(), StorageError> {
        let mut index = self.index.lock();
        let tree = index.tree()?;
        let moved = tree.entry(id).ok_or(StorageError::Page)?;
        if !destinations(&tree, moved).contains(destination) {
            return Err(StorageError::Destination);
        }
        index.place(id, destination.folder_id.clone())
    }

    pub fn move_to_recently_deleted(&self, id: &str) -> Result<(), StorageError> {
        self.index.lock().mark_deleted(id)
    }

    pub fn restore(&self, id: &str) -> Result<(), StorageError> {
        let tree = self.index.lock().tree()?;
        let restored = tree.entry(id).ok_or(StorageError::Page)?;
        let pages = tree.with_all_contents(restored).into_iter();
        self.number_repeated_names(&tree, pages.filter(|entry| entry.kind != ItemKind::Folder))?;
        let mut index = self.index.lock();
        index.unmark_deleted(id)?;
        let tree = index.tree()?;
        let restored = tree.entry(id).ok_or(StorageError::Page)?;
        if tree.folder(restored).is_none() || tree.is_deleted(restored) {
            index.place(id, None)?;
        }
        Ok(())
    }

    pub fn delete_forever(&self, id: &str) -> Result<(), StorageError> {
        let mut index = self.index.lock();
        let tree = index.tree()?;
        let deleted = tree.entry(id).ok_or(StorageError::Page)?;
        let ids: Vec<String> = tree
            .with_all_contents(deleted)
            .into_iter()
            .map(|entry| entry.id.clone())
            .collect();
        delete_documents(&self.database, &ids)?;
        index.forget(&ids)
    }

    pub fn markdown_spans(&self, text: &str) -> Vec<MarkdownSpan> {
        let tree = self.index.lock().tree().ok();
        markdown_spans(text, |name| {
            let page = tree.as_ref()?.page_named(name)?;
            Some(LinkedPage {
                id: page.id.clone(),
                kind: page.kind,
            })
        })
    }

    pub fn search(&self) -> Result<Search, StorageError> {
        let tree = self.index.lock().tree()?;
        let pages = tree
            .entries()
            .filter(|entry| entry.kind != ItemKind::Folder && !tree.is_deleted(entry))
            .map(|entry| {
                let text = match entry.kind {
                    ItemKind::Note => self.open_note(&entry.id)?.text(),
                    ItemKind::Whiteboard | ItemKind::Folder => String::new(),
                };
                Ok((Item::new(&tree, entry), text))
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(Search::new(pages))
    }

    pub fn exported_files(&self) -> Result<Vec<ExportedFile>, StorageError> {
        let tree = self.index.lock().tree()?;
        exported_files(&self.database, &tree)
    }

    pub fn shared_files(&self, page_id: &str) -> Result<Vec<ExportedFile>, StorageError> {
        let tree = self.index.lock().tree()?;
        shared_files(&self.database, &tree, page_id)
    }

    pub fn versions_newest_first(&self, id: &str) -> Result<Vec<PageVersion>, StorageError> {
        PageHistory::open(&self.database, id)?.versions_newest_first()
    }

    pub fn open_past_note(&self, id: &str, version: &PageVersion) -> Result<Note, StorageError> {
        let history = PageHistory::open(&self.database, id)?;
        Note::open(history.temporary_copy(version)?, id)
    }

    pub fn open_past_whiteboard(
        &self,
        id: &str,
        version: &PageVersion,
    ) -> Result<Board, StorageError> {
        let history = PageHistory::open(&self.database, id)?;
        Board::open(history.temporary_copy(version)?, id)
    }

    pub fn restore_version(&self, id: &str, version: &PageVersion) -> Result<(), StorageError> {
        PageHistory::open(&self.database, id)?.restore(version)
    }

    pub fn open_note(&self, id: &str) -> Result<Note, StorageError> {
        Note::open(self.database.clone(), id)
    }

    pub fn open_whiteboard(&self, id: &str) -> Result<Board, StorageError> {
        Board::open(self.database.clone(), id)
    }
}

#[uniffi::export]
impl Notebook {
    pub fn recovery_key(&self) -> Result<Option<String>, SyncError> {
        sync::saved_key(&self.database)?
            .map(|key| key.recovery_key())
            .transpose()
    }

    pub fn start_sync(&self) -> Result<(), SyncError> {
        self.start_sync_through(&CloudflareServer, &SyncKey::random()?)
    }

    pub fn join_sync(&self, recovery_key: &str) -> Result<(), SyncError> {
        let key = SyncKey::from_recovery_key(recovery_key)?;
        self.start_sync_through(&CloudflareServer, &key)
    }

    pub fn sync(&self) -> Result<Vec<String>, SyncError> {
        self.sync_through(&CloudflareServer)
    }
}

impl Notebook {
    fn start_sync_through(&self, server: &impl Server, key: &SyncKey) -> Result<(), SyncError> {
        let _running = self.sync.lock();
        sync::start(&self.database, server, key)
    }

    fn sync_through(&self, server: &impl Server) -> Result<Vec<String>, SyncError> {
        let _running = self.sync.lock();
        let changed_page_ids = sync::exchange_all(&self.database, server)?;
        if !changed_page_ids.is_empty() {
            self.adopt_received_changes()?;
        }
        Ok(changed_page_ids.into_iter().collect())
    }

    fn adopt_received_changes(&self) -> Result<(), StorageError> {
        let mut index = self.index.lock();
        let before = index.tree()?;
        index.refresh()?;
        let tree = index.tree()?;
        drop(index);
        let forgotten: Vec<String> = before
            .entries()
            .filter(|entry| tree.entry(&entry.id).is_none())
            .map(|entry| entry.id.clone())
            .collect();
        delete_documents(&self.database, &forgotten)?;
        self.number_repeated_names(&tree, tree.live_pages().rev())
    }

    fn number_repeated_names<'a>(
        &self,
        tree: &Tree,
        pages: impl Iterator<Item = &'a Entry>,
    ) -> Result<(), StorageError> {
        for page in pages {
            if tree.unused_page_name(&page.name, Some(&page.id)) != page.name {
                self.rename_item(&page.id, &page.name)?;
            }
        }
        Ok(())
    }

    fn adopt_whiteboard_from_version_0_1(&self) -> Result<(), StorageError> {
        let exists = self
            .database
            .lock()
            .table_exists(None, "whiteboard_changes")?;
        if exists {
            let page = self.create_item(ItemKind::Whiteboard, "Whiteboard", None)?;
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tempfile::TempDir;

    use super::*;
    use crate::item_list::Row;
    use crate::markdown::MarkdownStyle;
    use crate::storage::SavedDocument;
    use crate::{LineExtent, Position, Sample, TextLayout, Tool};

    fn open(folder: &TempDir) -> Notebook {
        Notebook::open(folder.path().to_str().unwrap()).unwrap()
    }

    fn create(notebook: &Notebook, kind: ItemKind, name: &str, folder: Option<&Item>) -> Item {
        let folder_id = folder.map(|folder| folder.id.clone());
        notebook.create_item(kind, name, folder_id).unwrap()
    }

    fn outline(rows: Vec<Row>) -> Vec<String> {
        rows.into_iter()
            .map(|row| {
                let indent = "  ".repeat(row.depth as usize);
                let count = row.page_count.map_or(String::new(), |c| format!(" {c}"));
                format!("{indent}{}{count}", row.item.name)
            })
            .collect()
    }

    fn main_rows(notebook: &Notebook, expanded: &[&Item]) -> Vec<Row> {
        let ids: Vec<String> = expanded.iter().map(|item| item.id.clone()).collect();
        notebook
            .row_lists(&ids, ListDirection::TopDown)
            .unwrap()
            .main
    }

    fn live(notebook: &Notebook, expanded: &[&Item]) -> Vec<String> {
        outline(main_rows(notebook, expanded))
    }

    fn deleted(notebook: &Notebook) -> Vec<Row> {
        notebook
            .row_lists(&[], ListDirection::TopDown)
            .unwrap()
            .recently_deleted
    }

    fn with_house() -> (TempDir, Notebook, Item) {
        let folder = tempfile::tempdir().unwrap();
        let notebook = open(&folder);
        let house = create(&notebook, ItemKind::Folder, "House", None);
        (folder, notebook, house)
    }

    fn move_to(notebook: &Notebook, item: &Item, path: &str) {
        let destinations = notebook.destinations(&item.id).unwrap();
        let destination = destinations.iter().find(|d| d.path == path).unwrap();
        notebook.move_item(&item.id, destination).unwrap();
    }

    #[test]
    fn folders_nest_and_are_kept_after_reopening() {
        let (folder, notebook, house) = with_house();
        let kitchen = create(&notebook, ItemKind::Folder, "Kitchen", Some(&house));
        create(&notebook, ItemKind::Note, "Shelves", Some(&kitchen));
        let plan = create(&notebook, ItemKind::Whiteboard, "Plan", None);
        create(&notebook, ItemKind::Note, "Crêpes", None);
        move_to(&notebook, &plan, "House");
        drop(notebook);

        let notebook = open(&folder);
        assert_eq!(live(&notebook, &[]), ["House 2", "Crêpes"]);
        assert_eq!(
            live(&notebook, &[&house, &kitchen]),
            ["House 2", "  Kitchen 1", "    Shelves", "  Plan", "Crêpes"]
        );
        let bottom_up = notebook
            .row_lists(&[house.id], ListDirection::BottomUp)
            .unwrap()
            .main;
        assert_eq!(
            outline(bottom_up),
            ["  Kitchen 1", "  Plan", "House 2", "Crêpes"]
        );
    }

    #[test]
    fn dropping_on_a_folder_or_its_pages_lands_in_that_folder() {
        let (_folder, notebook, house) = with_house();
        create(&notebook, ItemKind::Note, "Shelves", Some(&house));
        create(&notebook, ItemKind::Note, "Crêpes", None);
        let targets: Vec<Option<String>> = main_rows(&notebook, &[&house])
            .into_iter()
            .map(|row| row.drop_folder_id)
            .collect();
        assert_eq!(targets, [Some(house.id.clone()), Some(house.id), None]);
    }

    #[test]
    fn a_folder_cannot_be_moved_into_itself() {
        let (_folder, notebook, house) = with_house();
        let kitchen = create(&notebook, ItemKind::Folder, "Kitchen", Some(&house));
        create(&notebook, ItemKind::Folder, "Work", None);
        let paths = |item: &Item| -> Vec<String> {
            let destinations = notebook.destinations(&item.id).unwrap();
            destinations.into_iter().map(|d| d.path).collect()
        };
        assert_eq!(paths(&house), ["Work"]);
        assert_eq!(paths(&kitchen), ["Main list", "Work"]);
        let inside = Destination {
            folder_id: Some(kitchen.id),
            path: "House / Kitchen".to_owned(),
        };
        assert!(notebook.move_item(&house.id, &inside).is_err());
    }

    #[test]
    fn a_deleted_folder_is_restored_with_its_pages() {
        let (_folder, notebook, house) = with_house();
        create(&notebook, ItemKind::Note, "Shelves", Some(&house));
        let plan = create(&notebook, ItemKind::Whiteboard, "Plan", Some(&house));
        notebook.move_to_recently_deleted(&house.id).unwrap();
        assert_eq!(live(&notebook, &[]), [""; 0]);
        assert_eq!(outline(deleted(&notebook)), ["House 2"]);

        notebook.restore(&plan.id).unwrap();
        assert_eq!(live(&notebook, &[]), ["Plan"]);
        notebook.restore(&house.id).unwrap();
        assert_eq!(live(&notebook, &[&house]), ["House 1", "  Shelves", "Plan"]);
        assert_eq!(deleted(&notebook), []);
    }

    #[test]
    fn deleting_forever_erases_only_that_folder_and_its_pages() {
        let (folder, notebook, house) = with_house();
        let shelves = create(&notebook, ItemKind::Note, "Shelves", Some(&house));
        let bill = create(&notebook, ItemKind::Note, "Bill", Some(&house));
        for page in [&shelves, &bill] {
            let note = notebook.open_note(&page.id).unwrap();
            note.set_text("private").unwrap();
        }
        notebook.move_to_recently_deleted(&bill.id).unwrap();
        notebook.move_to_recently_deleted(&house.id).unwrap();
        notebook.delete_forever(&house.id).unwrap();
        drop(notebook);

        let notebook = open(&folder);
        assert_eq!(outline(deleted(&notebook)), ["Bill"]);
        assert_eq!(notebook.open_note(&shelves.id).unwrap().text(), "");
        assert_eq!(notebook.open_note(&bill.id).unwrap().text(), "private");
        notebook.restore(&bill.id).unwrap();
        assert_eq!(live(&notebook, &[]), ["Bill"]);
    }

    #[test]
    fn deleting_asks_first_when_pages_go_with_it_or_it_is_forever() {
        let (_folder, notebook, house) = with_house();
        create(&notebook, ItemKind::Note, "Shelves", Some(&house));
        create(&notebook, ItemKind::Note, "Plan", Some(&house));
        create(&notebook, ItemKind::Note, "Crêpes", None);
        let rows = main_rows(&notebook, &[]);
        assert_eq!(
            rows[0].deletion_question.as_deref(),
            Some("Delete “House” and its 2 pages?")
        );
        assert_eq!(rows[1].deletion_question, None);
        notebook.move_to_recently_deleted(&rows[1].item.id).unwrap();
        assert_eq!(
            deleted(&notebook)[0].deletion_question.as_deref(),
            Some("Delete “Crêpes” forever?")
        );
    }

    #[test]
    fn pages_and_their_text_are_kept_after_reopening() {
        let folder = tempfile::tempdir().unwrap();
        let notebook = open(&folder);
        let recipe = create(&notebook, ItemKind::Note, "Recipe", None);
        create(&notebook, ItemKind::Whiteboard, "Plan", None);
        let note = notebook.open_note(&recipe.id).unwrap();
        note.set_text("# Crêpes\n\neggs 🥚").unwrap();
        note.set_text("# Crêpes\n\nmilk, eggs 🥚🥚").unwrap();
        notebook.rename_item(&recipe.id, "Crêpes").unwrap();
        drop((note, notebook));

        let notebook = open(&folder);
        assert_eq!(live(&notebook, &[]), ["Plan", "Crêpes"]);
        let note = notebook.open_note(&recipe.id).unwrap();
        assert_eq!(note.text(), "# Crêpes\n\nmilk, eggs 🥚🥚");
    }

    #[test]
    fn search_finds_names_then_text_ignoring_case_and_accents() {
        let (_folder, notebook, house) = with_house();
        let write = |name: &str, text: &str| {
            let page = create(&notebook, ItemKind::Note, name, Some(&house));
            notebook
                .open_note(&page.id)
                .unwrap()
                .set_text(text)
                .unwrap();
            page
        };
        write("Crêpes", "Flour\n\n- **Œufs** frais");
        write("Shopping", "Milk\nFlour for the crêpes");
        create(&notebook, ItemKind::Whiteboard, "Shop plan", None);
        let old = write("Old crepes", "");
        notebook.move_to_recently_deleted(&old.id).unwrap();

        let search = notebook.search().unwrap();
        let find = |query: &str| -> Vec<(String, String)> {
            let results = search.results(query).into_iter();
            results.map(|found| (found.page.name, found.line)).collect()
        };
        let pair = |name: &str, line: &str| (name.to_owned(), line.to_owned());
        assert_eq!(
            find("CREPES"),
            [
                pair("Crêpes", "Flour"),
                pair("Shopping", "Flour for the crêpes")
            ]
        );
        assert_eq!(find("oeuf crêpe"), [pair("Crêpes", "Œufs frais")]);
        assert_eq!(
            find("shop p"),
            [
                pair("Shop plan", ""),
                pair("Shopping", "Flour for the crêpes")
            ]
        );
        assert_eq!(find("").len(), 3);
    }

    #[test]
    fn renaming_a_page_keeps_the_links_to_it() {
        let folder = tempfile::tempdir().unwrap();
        let notebook = open(&folder);
        let plan = create(&notebook, ItemKind::Whiteboard, "Plan", None);
        let diary = create(&notebook, ItemKind::Note, "Diary", None);
        let note = notebook.open_note(&diary.id).unwrap();
        note.set_text("🥚 [[Plan]], [[plan]], [[Planet]] and `[[Plan]]`")
            .unwrap();
        notebook.rename_item(&plan.id, "Kitchen plan").unwrap();
        let note = notebook.open_note(&diary.id).unwrap();
        assert_eq!(
            note.text(),
            "🥚 [[Kitchen plan]], [[Kitchen plan]], [[Planet]] and `[[Plan]]`"
        );
        assert_eq!(
            note.first_line(),
            "🥚 Kitchen plan, Kitchen plan, Planet and [[Plan]]"
        );

        let is_linked = || {
            let spans = notebook.markdown_spans("[[Kitchen plan]]");
            let is_link = |span: &MarkdownSpan| matches!(&span.style, MarkdownStyle::PageLink { page } if page.id == plan.id);
            spans.iter().any(is_link)
        };
        assert!(is_linked());
        notebook.move_to_recently_deleted(&plan.id).unwrap();
        assert!(!is_linked());
    }

    #[test]
    fn a_link_opens_the_chosen_page_even_when_two_were_given_the_same_name() {
        let (folder, notebook, house) = with_house();
        let first = create(&notebook, ItemKind::Note, "Plan", None);
        let second = create(&notebook, ItemKind::Whiteboard, "Plan", Some(&house));
        let third = create(&notebook, ItemKind::Note, "Draft", None);
        notebook.rename_item(&third.id, "Plan").unwrap();
        notebook.rename_item(&third.id, "Plan 3").unwrap();
        assert_eq!(
            live(&notebook, &[&house]),
            ["House 1", "  Plan 2", "Plan 3", "Plan"]
        );

        let linked_id = |notebook: &Notebook, name: &str| {
            let spans = notebook.markdown_spans(&format!("[[{name}]]"));
            spans.into_iter().find_map(|span| match span.style {
                MarkdownStyle::PageLink { page } => Some(page.id),
                _ => None,
            })
        };
        assert_eq!(linked_id(&notebook, "Plan"), Some(first.id.clone()));
        assert_eq!(linked_id(&notebook, "Plan 2"), Some(second.id));

        notebook.move_to_recently_deleted(&first.id).unwrap();
        create(&notebook, ItemKind::Note, "Plan", None);
        notebook.restore(&first.id).unwrap();
        assert_eq!(linked_id(&notebook, "Plan 4"), Some(first.id.clone()));

        notebook.index.lock().rename(&first.id, "Plan 3").unwrap();
        drop(notebook);
        let notebook = open(&folder);
        assert_eq!(linked_id(&notebook, "Plan 3"), Some(third.id));
        assert_eq!(linked_id(&notebook, "Plan 3 2"), Some(first.id));
    }

    #[derive(Default)]
    struct FakeServer {
        owner: Mutex<Option<String>>,
        batches: Mutex<Vec<String>>,
    }

    impl Server for FakeServer {
        fn exchange(&self, token: &str, after: i64, encrypted: &str) -> Result<String, SyncError> {
            if self.owner.lock().get_or_insert_with(|| token.to_owned()) != token {
                return Err(SyncError::OtherNotebook);
            }
            assert!(encrypted.len() < 1_500_000);
            let mut batches = self.batches.lock();
            if !encrypted.is_empty() {
                batches.push(encrypted.to_owned());
            }
            let numbered = (1..)
                .zip(batches.iter())
                .filter(|(number, _)| *number > after);
            let lines = numbered
                .take(4)
                .map(|(number, batch)| format!("{number} {batch}"));
            Ok(lines.collect::<Vec<_>>().join("\n"))
        }
    }

    struct Devices {
        _folders: [TempDir; 2],
        server: FakeServer,
        mac: Notebook,
        phone: Notebook,
    }

    impl Devices {
        fn new() -> Self {
            let folders = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
            let [mac, phone] = [open(&folders[0]), open(&folders[1])];
            Self {
                _folders: folders,
                server: FakeServer::default(),
                mac,
                phone,
            }
        }

        fn link(&self) {
            self.mac
                .start_sync_through(&self.server, &SyncKey::random().unwrap())
                .unwrap();
            let typed = self.mac.recovery_key().unwrap().unwrap().to_lowercase();
            let key = SyncKey::from_recovery_key(&typed.replace('-', " ")).unwrap();
            self.phone.start_sync_through(&self.server, &key).unwrap();
            self.sync();
        }

        fn sync(&self) {
            let is_settled = (0..4).any(|_| {
                let mac = self.mac.sync_through(&self.server).unwrap();
                let phone = self.phone.sync_through(&self.server).unwrap();
                mac.is_empty() && phone.is_empty()
            });
            assert!(is_settled);
        }
    }

    fn names(notebook: &Notebook) -> Vec<String> {
        let lists = notebook.row_lists(&[], ListDirection::TopDown).unwrap();
        lists.main.into_iter().map(|row| row.item.name).collect()
    }

    #[test]
    fn notes_made_apart_meet_and_edits_to_the_same_note_merge() {
        let devices = Devices::new();
        let (mac, phone) = (&devices.mac, &devices.phone);
        let page = create(mac, ItemKind::Note, "Shelves", None);
        let on_mac = mac.open_note(&page.id).unwrap();
        on_mac.set_text("oak\nand glue").unwrap();
        create(phone, ItemKind::Note, "Shelves", None);
        devices.link();
        assert_eq!(names(mac), names(phone));
        assert_eq!(names(mac).len(), 2);
        assert!(names(mac).contains(&"Shelves 2".to_owned()));

        let on_phone = phone.open_note(&page.id).unwrap();
        let ink = on_mac.open_ink().unwrap();
        on_mac.set_text("dark oak\nand glue").unwrap();
        on_phone.set_text("oak\nand strong glue").unwrap();
        draw(&on_phone.open_ink().unwrap(), (5.0, 5.0), (9.0, 9.0));
        devices.sync();
        assert_eq!(on_mac.refresh().unwrap(), "dark oak\nand strong glue");
        assert_eq!(on_phone.refresh().unwrap(), "dark oak\nand strong glue");
        ink.refresh().unwrap();
        assert_eq!(starts(&ink), [(5.0, 5.0)]);
    }

    #[test]
    fn a_page_deleted_forever_disappears_from_the_other_device() {
        let devices = Devices::new();
        let page = create(&devices.mac, ItemKind::Note, "Shelves", None);
        let note = devices.mac.open_note(&page.id).unwrap();
        note.set_text("oak").unwrap();
        devices.link();
        devices.mac.delete_forever(&page.id).unwrap();
        devices.sync();
        assert_eq!(names(&devices.phone), Vec::<String>::new());
        assert_eq!(devices.phone.open_note(&page.id).unwrap().text(), "");
    }

    #[test]
    fn folders_moved_into_each_other_apart_stay_reachable() {
        let devices = Devices::new();
        let (mac, phone) = (&devices.mac, &devices.phone);
        let house = create(mac, ItemKind::Folder, "House", None);
        let garden = create(mac, ItemKind::Folder, "Garden", None);
        devices.link();
        mac.index.lock().place(&house.id, Some(garden.id)).unwrap();
        let garden = phone.index.lock().tree().unwrap();
        let garden = garden
            .entries()
            .find(|entry| entry.name == "Garden")
            .unwrap();
        phone
            .index
            .lock()
            .place(&garden.id, Some(house.id))
            .unwrap();
        devices.sync();
        assert_eq!(names(mac).len(), 1);
        assert_eq!(names(mac), names(phone));
    }

    #[test]
    fn the_server_sees_no_text_and_refuses_other_keys() {
        let devices = Devices::new();
        create(&devices.mac, ItemKind::Note, "Secret shelves", None);
        devices.link();
        let batches = devices.server.batches.lock().clone();
        for batch in batches {
            let sent = data_encoding::BASE64.decode(batch.as_bytes()).unwrap();
            let secret = b"Secret shelves";
            assert!(!sent.windows(secret.len()).any(|bytes| bytes == secret));
        }
        let stranger = devices
            .phone
            .start_sync_through(&devices.server, &SyncKey::random().unwrap());
        assert!(matches!(stranger, Err(SyncError::OtherNotebook)));
        assert!(SyncKey::from_recovery_key("not a key").is_err());
    }

    #[test]
    fn a_very_long_note_is_sent_in_pieces() {
        let devices = Devices::new();
        let page = create(&devices.mac, ItemKind::Note, "Shelves", None);
        let noise: String = (0..3_000_000u64)
            .map(|index| char::from(b'a' + u8::try_from(index * index * 7 / 11 % 26).unwrap()))
            .collect();
        devices
            .mac
            .open_note(&page.id)
            .unwrap()
            .set_text(&noise)
            .unwrap();
        devices.link();
        assert!(devices.server.batches.lock().len() > 1);
        let received = devices.phone.open_note(&page.id).unwrap().text();
        assert_eq!(received.len(), noise.len());
        assert_eq!(received.find(&noise), Some(0));
    }

    fn with_note() -> (TempDir, Notebook, Item, Note) {
        let (folder, notebook, _house) = with_house();
        let page = create(&notebook, ItemKind::Note, "Shelves", None);
        let note = notebook.open_note(&page.id).unwrap();
        (folder, notebook, page, note)
    }

    fn at(x: f32, y: f32) -> Sample {
        Sample {
            position: Position { x, y },
            time: Duration::ZERO,
        }
    }

    #[test]
    fn former_sketches_become_ink_over_empty_lines_until_deleted_forever() {
        let (_folder, notebook, page, note) = with_note();
        note.set_text("🥚\n\u{F0001}\n\u{F0002}\nOak").unwrap();
        let sketch = Board::open(notebook.database.clone(), &format!("{}/\u{F0001}", page.id));
        let sketch = sketch.unwrap();
        sketch.touch_down(Tool::Pen, at(10.0, 10.0));
        sketch.touch_move(at(90.0, 45.0));
        sketch.touch_up().unwrap();

        let exported = notebook.exported_files().unwrap();
        assert!(exported[1].contents.contains("<path"));
        assert_eq!(
            exported[0].contents,
            "🥚\n\n\nOak\n\n![Drawing](<Shelves.svg>)\n"
        );

        let converted = note.text_with_empty_lines_for_sketches(20.0).unwrap();
        assert_eq!(converted.text, "🥚\n\n\n\nOak");
        assert_eq!(converted.sketches.len(), 1);
        assert_eq!(converted.sketches[0].start_utf16, 3);
        let ink = note.open_ink().unwrap();
        note.adopt_sketch(&ink, &converted.sketches[0].id, 20.0)
            .unwrap();
        note.set_text(&converted.text).unwrap();
        lay_out(&ink, &note, 100, 600.0);
        ink.undo().unwrap();
        assert_eq!(starts(&ink), [(10.0, 30.0)]);
        note.set_text(&format!("new\n{}", converted.text)).unwrap();
        lay_out(&ink, &note, 100, 600.0);
        assert_eq!(starts(&ink), [(10.0, 54.0)]);
        note.set_text(&converted.text).unwrap();
        drop(ink);

        let bottom = || {
            let note = notebook.open_note(&page.id).unwrap();
            note.open_ink().unwrap().bottom()
        };
        notebook.move_to_recently_deleted(&page.id).unwrap();
        assert_eq!(bottom(), 65.0);
        notebook.delete_forever(&page.id).unwrap();
        assert_eq!(bottom(), 0.0);
    }

    fn lay_out(ink: &Board, note: &Note, characters_per_row: usize, width_for_ink: f32) {
        let mut top = 0.0;
        let mut lines = Vec::new();
        for line in note.text().split('\n') {
            let mut bottom = top;
            for _ in 0..line.len().div_ceil(characters_per_row).max(1) {
                bottom += 20.0;
            }
            lines.push(LineExtent { top, bottom });
            top = bottom + 4.0;
        }
        ink.lay_out_text(TextLayout {
            lines,
            width_for_ink,
            narrowest_width_for_ink: width_for_ink.min(600.0),
        })
        .unwrap();
    }

    fn draw(ink: &Board, from: (f32, f32), to: (f32, f32)) {
        ink.touch_down(Tool::Pen, at(from.0, from.1));
        ink.touch_move(at(to.0, to.1));
        ink.touch_up().unwrap();
    }

    fn starts(ink: &Board) -> Vec<(f32, f32)> {
        let placements = ink.stroke_placements().into_iter();
        placements
            .map(|stroke| (stroke.position.x, stroke.position.y))
            .collect()
    }

    #[test]
    fn ink_stays_beside_its_line_when_text_changes_or_wraps_differently() {
        let (_folder, _notebook, _page, note) = with_note();
        note.set_text(
            "a long line that wraps when it is narrow\ntwo\n\n\n\nthe end wraps when narrow",
        )
        .unwrap();
        let ink = note.open_ink().unwrap();
        lay_out(&ink, &note, 100, 600.0);
        draw(&ink, (0.0, 30.0), (50.0, 30.0));
        draw(&ink, (0.0, 50.0), (0.0, 110.0));
        draw(&ink, (0.0, 51.0), (40.0, 51.0));
        draw(&ink, (0.0, 160.0), (40.0, 160.0));
        let drawn = [(0.0, 30.0), (0.0, 50.0), (0.0, 51.0), (0.0, 160.0)];
        assert_eq!(starts(&ink), drawn);

        let edit = |from: &str, to: &str| {
            note.set_text(&note.text().replacen(from, to, 1)).unwrap();
            lay_out(&ink, &note, 100, 600.0);
        };
        edit("is narrow\n", "is narrow\nnew\n");
        assert_eq!(starts(&ink), drawn.map(|(x, y)| (x, y + 24.0)));
        edit("when narrow", "when narrow\nmore\nand more");
        assert_eq!(starts(&ink), drawn.map(|(x, y)| (x, y + 24.0)));
        edit("\nmore\nand more", "");
        edit("new\n", "");
        assert_eq!(starts(&ink), drawn);
        edit("two\n\n", "two\n\nnew\n");
        let lower_drawing = [(0.0, 30.0), (0.0, 74.0), (0.0, 75.0), (0.0, 184.0)];
        assert_eq!(starts(&ink), lower_drawing);
        edit("new\n", "");

        let narrow = note.open_ink().unwrap();
        lay_out(&narrow, &note, 20, 600.0);
        let wrapped = [(0.0, 50.0), (0.0, 70.0), (0.0, 71.0), (0.0, 200.0)];
        assert_eq!(starts(&narrow), wrapped);
        ink.undo().unwrap();
        assert_eq!(starts(&ink), drawn[..3]);
    }

    #[test]
    fn ink_from_a_wider_screen_fits_and_can_be_moved_without_drifting() {
        let (_folder, _notebook, _page, note) = with_note();
        note.set_text("one\ntwo\nthree").unwrap();
        let wide = note.open_ink().unwrap();
        lay_out(&wide, &note, 100, 600.0);
        draw(&wide, (398.0, 58.0), (598.0, 58.0));

        let narrow = note.open_ink().unwrap();
        lay_out(&narrow, &note, 20, 300.0);
        assert_eq!(starts(&narrow), [(199.0, 53.0)]);
        draw(&narrow, (10.0, 90.0), (20.0, 90.0));
        narrow.touch_down(Tool::Select, at(250.0, 53.0));
        narrow.touch_up().unwrap();
        narrow.touch_down(Tool::Select, at(250.0, 53.0));
        narrow.touch_move(at(240.0, 13.0));
        narrow.touch_up().unwrap();
        assert_eq!(starts(&narrow), [(189.0, 13.0), (10.0, 90.0)]);
        draw(&narrow, (189.0, 6.0), (200.0, 6.0));
        let reopened = note.open_ink().unwrap();
        lay_out(&reopened, &note, 20, 300.0);
        assert_eq!(starts(&reopened), starts(&narrow));
    }

    #[test]
    fn ink_drawn_past_the_text_of_a_wide_window_still_fits_a_phone() {
        let (_folder, _notebook, _page, note) = with_note();
        note.set_text("one").unwrap();
        let wide = note.open_ink().unwrap();
        lay_out(&wide, &note, 100, 900.0);
        draw(&wide, (850.0, 10.0), (850.0, 20.0));
        lay_out(&wide, &note, 100, 900.0);
        assert_eq!(starts(&wide), [(850.0, 10.0)]);
        let phone = note.open_ink().unwrap();
        lay_out(&phone, &note, 100, 300.0);
        assert!(starts(&phone).iter().all(|(x, _)| *x < 300.0));
    }

    fn write_at(notebook: &Notebook, id: &str, minutes: i64, new_text: &str) {
        let mut saved = SavedDocument::open(notebook.database.clone(), id).unwrap();
        let text = crate::note::text(&saved.document);
        text.update(new_text, loro::UpdateOptions::default())
            .unwrap();
        saved.document.set_next_commit_timestamp(minutes * 60);
        saved.save().unwrap();
    }

    fn erase_all_ink_at(notebook: &Notebook, id: &str, minutes: i64) {
        let ink_id = format!("{id}/ink");
        let mut saved = SavedDocument::open(notebook.database.clone(), &ink_id).unwrap();
        saved.document.get_map("strokes").clear().unwrap();
        saved.document.set_next_commit_timestamp(minutes * 60);
        saved.save().unwrap();
    }

    fn texts_newest_first(notebook: &Notebook, id: &str) -> Vec<String> {
        let versions = notebook.versions_newest_first(id).unwrap().into_iter();
        versions
            .map(|version| notebook.open_past_note(id, &version).unwrap().text())
            .collect()
    }

    #[test]
    fn past_versions_of_a_note_can_be_read_and_restored_with_their_ink() {
        let (_folder, notebook, page, note) = with_note();
        write_at(&notebook, &page.id, 0, "undated");
        write_at(&notebook, &page.id, 100, "oak\npine");
        write_at(&notebook, &page.id, 104, "oak\npine\nash");
        note.refresh().unwrap();
        let ink = note.open_ink().unwrap();
        lay_out(&ink, &note, 100, 600.0);
        let beside_each_line = [(0.0, 5.0), (0.0, 30.0), (0.0, 55.0)];
        for (x, y) in beside_each_line {
            draw(&ink, (x, y), (x + 30.0, y));
        }
        write_at(&notebook, &page.id, 200_000_000, "elm");
        erase_all_ink_at(&notebook, &page.id, 200_000_000);
        ink.refresh().unwrap();
        assert_eq!(starts(&ink), []);

        let trees = "oak\npine\nash";
        let texts = texts_newest_first(&notebook, &page.id);
        assert_eq!(texts, ["elm", trees, trees, "undated"]);
        let versions = notebook.versions_newest_first(&page.id).unwrap();
        let dated = versions.iter().filter(|past| past.edited_until.is_some());
        assert_eq!(dated.count(), 3);

        let with_ink = versions.get(1).unwrap();
        notebook.restore_version(&page.id, with_ink).unwrap();
        assert_eq!(note.refresh().unwrap(), trees);
        lay_out(&ink, &note, 100, 600.0);
        ink.refresh().unwrap();
        assert_eq!(starts(&ink), beside_each_line);
        let texts = texts_newest_first(&notebook, &page.id);
        assert_eq!(texts, [trees, "elm", trees, trees, "undated"]);
    }

    #[test]
    fn exporting_keeps_folders_text_links_and_drawings() {
        let (_folder, notebook, page, note) = with_note();
        notebook.rename_item(&page.id, "Trees").unwrap();
        let house = create(&notebook, ItemKind::Folder, "House: old", None);
        let plan = create(&notebook, ItemKind::Whiteboard, "Plan #1", Some(&house));
        let old = create(&notebook, ItemKind::Note, "Old", None);
        notebook.move_to_recently_deleted(&old.id).unwrap();
        create(&notebook, ItemKind::Note, "trees", None);
        note.set_text("# Oak\n\nSee [[Plan #1]]").unwrap();
        let ink = note.open_ink().unwrap();
        lay_out(&ink, &note, 100, 600.0);
        draw(&ink, (10.0, 5.0), (40.0, 5.0));
        let board = notebook.open_whiteboard(&plan.id).unwrap();
        draw(&board, (-50.0, -50.0), (50.0, 50.0));

        let files = notebook.exported_files().unwrap();
        let contents = |path: &str| {
            let file = files.iter().find(|file| file.path == path);
            file.map(|file| file.contents.as_str()).unwrap()
        };
        assert_eq!(files.len(), 5);
        assert_eq!(
            contents("Trees.md"),
            "# Oak\n\nSee [[Plan -1]]\n\n![Drawing](<Trees.svg>)\n"
        );
        assert_eq!(
            contents("House- old/Plan -1.md"),
            "![Drawing](<Plan -1.svg>)\n"
        );
        assert_eq!(contents("trees 2.md"), "");
        let line: Vec<&str> = contents("Trees.svg")
            .lines()
            .filter(|line| line.starts_with("<path"))
            .collect();
        assert_eq!(
            line,
            [
                r#"<path stroke-width="2.8" d="M12.0 12.0Q12.0 12.0 27.0 12.0"/>"#,
                r#"<path stroke-width="2.6" d="M27.0 12.0Q42.0 12.0 42.0 12.0"/>"#,
            ]
        );
        assert!(contents("House- old/Plan -1.svg").contains("viewBox=\"0 0 124.0 124.0\""));
    }

    #[test]
    fn sharing_a_page_gives_only_its_own_text_and_drawing() {
        let (_folder, notebook, house) = with_house();
        let plan = create(&notebook, ItemKind::Whiteboard, "Plan", Some(&house));
        let note = create(&notebook, ItemKind::Note, "Note", Some(&house));
        let board = notebook.open_whiteboard(&plan.id).unwrap();
        draw(&board, (0.0, 0.0), (50.0, 50.0));
        let paths = |page: &Item| -> Vec<String> {
            let files = notebook.shared_files(&page.id).unwrap().into_iter();
            files.map(|file| file.path).collect()
        };
        assert_eq!(paths(&plan), ["Plan.md", "Plan.svg"]);
        assert_eq!(paths(&note), ["Note.md"]);
    }

    #[test]
    fn restoring_a_version_keeps_what_the_other_device_adds_meanwhile() {
        let devices = Devices::new();
        let (mac, phone) = (&devices.mac, &devices.phone);
        let page = create(mac, ItemKind::Note, "Trees", None);
        write_at(mac, &page.id, 100, "oak\npine");
        write_at(mac, &page.id, 200, "elm\npine");
        devices.link();
        let versions = mac.versions_newest_first(&page.id).unwrap();
        assert_eq!(phone.versions_newest_first(&page.id).unwrap(), versions);

        mac.restore_version(&page.id, versions.get(1).unwrap())
            .unwrap();
        let on_phone = phone.open_note(&page.id).unwrap();
        on_phone.set_text("elm\npine\nash").unwrap();
        devices.sync();
        for notebook in [mac, phone] {
            let note = notebook.open_note(&page.id).unwrap();
            assert_eq!(note.text(), "oak\npine\nash");
        }
    }

    #[test]
    fn looking_at_a_past_whiteboard_changes_nothing() {
        let (_folder, notebook, _house) = with_house();
        let page = create(&notebook, ItemKind::Whiteboard, "Plan", None);
        draw(
            &notebook.open_whiteboard(&page.id).unwrap(),
            (1.0, 1.0),
            (9.0, 9.0),
        );
        let versions = notebook.versions_newest_first(&page.id).unwrap();
        let past = notebook
            .open_past_whiteboard(&page.id, versions.first().unwrap())
            .unwrap();
        draw(&past, (50.0, 50.0), (60.0, 60.0));
        assert_eq!(starts(&past).len(), 2);
        let current = notebook.open_whiteboard(&page.id).unwrap();
        assert_eq!(starts(&current), [(1.0, 1.0)]);
    }

    #[test]
    fn long_typing_sessions_survive_merging_their_changes() {
        let folder = tempfile::tempdir().unwrap();
        let notebook = open(&folder);
        let first = create(&notebook, ItemKind::Note, "First", None);
        let other = create(&notebook, ItemKind::Note, "Other", None);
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
            let rows = main_rows(&notebook, &[]);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].item.name, "Whiteboard");
            let board = notebook.open_whiteboard(&rows[0].item.id).unwrap();
            assert_eq!(board.stroke_placements().len(), 3);
        }
    }
}
