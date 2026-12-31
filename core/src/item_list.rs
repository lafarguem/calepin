use crate::index::{Entry, ItemKind, Tree};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Item {
    pub id: String,
    pub kind: ItemKind,
    pub name: String,
    pub is_deleted: bool,
}

impl Item {
    pub fn new(tree: &Tree, entry: &Entry) -> Self {
        Self {
            id: entry.id.clone(),
            kind: entry.kind,
            name: entry.name.clone(),
            is_deleted: tree.is_deleted(entry),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Row {
    pub item: Item,
    pub depth: u32,
    pub page_count: Option<u32>,
    pub deletion_question: Option<String>,
    pub drop_folder_id: Option<String>,
}

#[derive(uniffi::Record)]
pub struct RowLists {
    pub main: Vec<Row>,
    pub recently_deleted: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Destination {
    pub folder_id: Option<String>,
    pub path: String,
}

#[derive(Clone, Copy, uniffi::Enum)]
pub enum ListDirection {
    TopDown,
    BottomUp,
}

pub struct RowBuilder<'a> {
    tree: &'a Tree,
    expanded_folder_ids: &'a [String],
    direction: ListDirection,
}

impl<'a> RowBuilder<'a> {
    pub const fn new(
        tree: &'a Tree,
        expanded_folder_ids: &'a [String],
        direction: ListDirection,
    ) -> Self {
        Self {
            tree,
            expanded_folder_ids,
            direction,
        }
    }

    pub fn rows<'b>(&self, entries: impl Iterator<Item = &'b Entry>, depth: u32) -> Vec<Row> {
        let mut rows = Vec::new();
        for entry in entries {
            let contents = if self.expanded_folder_ids.contains(&entry.id) {
                self.rows(self.tree.contents(Some(entry)), depth + 1)
            } else {
                Vec::new()
            };
            let row = row(self.tree, entry, depth);
            match self.direction {
                ListDirection::TopDown => {
                    rows.push(row);
                    rows.extend(contents);
                }
                ListDirection::BottomUp => {
                    rows.extend(contents);
                    rows.push(row);
                }
            }
        }
        rows
    }
}

fn row(tree: &Tree, entry: &Entry, depth: u32) -> Row {
    let item = Item::new(tree, entry);
    let page_count = (entry.kind == ItemKind::Folder).then(|| {
        let contents = tree.with_all_contents(entry).into_iter();
        let pages = contents.filter(|entry| entry.kind != ItemKind::Folder);
        u32::try_from(pages.count()).unwrap_or(u32::MAX)
    });
    Row {
        deletion_question: deletion_question(&item, page_count.unwrap_or(0)),
        drop_folder_id: match entry.kind {
            ItemKind::Folder => Some(entry.id.clone()),
            ItemKind::Note | ItemKind::Whiteboard => {
                tree.folder(entry).map(|folder| folder.id.clone())
            }
        },
        item,
        depth,
        page_count,
    }
}

fn deletion_question(item: &Item, page_count: u32) -> Option<String> {
    let pages = match page_count {
        0 => String::new(),
        1 => " and its page".to_owned(),
        count => format!(" and its {count} pages"),
    };
    let forever = if item.is_deleted { " forever" } else { "" };
    (item.is_deleted || page_count > 0).then(|| format!("Delete “{}”{pages}{forever}?", item.name))
}

pub fn destinations(tree: &Tree, moved: &Entry) -> Vec<Destination> {
    let current = tree.folder(moved);
    let main_list = current.map(|_| Destination {
        folder_id: None,
        path: "Main list".to_owned(),
    });
    let mut folders: Vec<Destination> = tree
        .entries()
        .filter(|entry| {
            entry.kind == ItemKind::Folder
                && Some(*entry) != current
                && !tree.is_deleted(entry)
                && !tree.is_inside_or_same(entry, &moved.id)
        })
        .map(|folder| Destination {
            folder_id: Some(folder.id.clone()),
            path: tree.path(folder),
        })
        .collect();
    folders.sort_unstable_by_key(|folder| folder.path.to_lowercase());
    main_list.into_iter().chain(folders).collect()
}
