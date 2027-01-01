use std::collections::BTreeSet;

use unicode_normalization::UnicodeNormalization;

use crate::board::Board;
use crate::geometry::Position;
use crate::index::{Entry, ItemKind, Tree};
use crate::links::with_renamed_links;
use crate::note::Note;
use crate::pen::Curve;
use crate::storage::{Database, StorageError};
use crate::stroke::{Bounds, Stroke};

const PICTURE_MARGIN: f32 = 12.0;
const MAX_NAME_CHARACTERS: usize = 60;
const NOT_IN_FILE_NAMES_OR_LINKS: &[char] = &[
    '/', '\\', ':', '*', '?', '"', '<', '>', '|', '#', '^', '[', ']',
];

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ExportedFile {
    pub path: String,
    pub contents: String,
}

pub fn exported_files(database: &Database, tree: &Tree) -> Result<Vec<ExportedFile>, StorageError> {
    let pages = pages_with_file_names(tree);
    let mut files = Vec::new();
    for (page, _) in &pages {
        let folder = folder_path(tree, page);
        for file in files_of_page(database, tree, &pages, &page.id)? {
            files.push(ExportedFile {
                path: folder.clone() + &file.path,
                ..file
            });
        }
    }
    Ok(files)
}

pub fn shared_files(
    database: &Database,
    tree: &Tree,
    page_id: &str,
) -> Result<Vec<ExportedFile>, StorageError> {
    files_of_page(database, tree, &pages_with_file_names(tree), page_id)
}

fn files_of_page(
    database: &Database,
    tree: &Tree,
    pages: &[(&Entry, String)],
    page_id: &str,
) -> Result<Vec<ExportedFile>, StorageError> {
    let found = pages.iter().find(|(page, _)| page.id == page_id);
    let (page, name) = found.ok_or(StorageError::Page)?;
    let (text, strokes) = contents(database, page)?;
    let mut text = with_links_to_files(text, tree, pages);
    let picture = svg(&strokes).map(|contents| ExportedFile {
        path: format!("{name}.svg"),
        contents,
    });
    if picture.is_some() {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(&["![Drawing](<", name, ".svg>)\n"].concat());
    }
    let page = ExportedFile {
        path: format!("{name}.md"),
        contents: text,
    };
    Ok(std::iter::once(page).chain(picture).collect())
}

fn contents(database: &Database, page: &Entry) -> Result<(String, Vec<Stroke>), StorageError> {
    if page.kind == ItemKind::Note {
        Note::open(database.clone(), &page.id)?.text_and_drawings()
    } else {
        let board = Board::open(database.clone(), &page.id)?;
        Ok((String::new(), board.saved_strokes()?))
    }
}

fn with_links_to_files(mut text: String, tree: &Tree, pages: &[(&Entry, String)]) -> String {
    for (page, file_name) in pages.iter().filter(|(page, name)| page.name != *name) {
        let is_page = |linked: &str| tree.page_named(linked) == Some(*page);
        if let Some(renamed) = with_renamed_links(&text, is_page, file_name) {
            text = renamed;
        }
    }
    text
}

fn pages_with_file_names(tree: &Tree) -> Vec<(&Entry, String)> {
    let mut used = BTreeSet::new();
    tree.live_pages()
        .rev()
        .map(|page| {
            let name = file_name(&page.name);
            let mut candidate = name.clone();
            let mut number = 2;
            while !used.insert(candidate.nfc().collect::<String>().to_lowercase()) {
                candidate = format!("{name} {number}");
                number += 1;
            }
            (page, candidate)
        })
        .collect()
}

fn folder_path(tree: &Tree, page: &Entry) -> String {
    let inner_first: Vec<String> = tree
        .with_enclosing_folders(page)
        .skip(1)
        .map(|folder| file_name(&folder.name) + "/")
        .collect();
    inner_first.into_iter().rev().collect()
}

fn file_name(name: &str) -> String {
    let allowed: String = name
        .chars()
        .map(|character| {
            let is_allowed =
                !character.is_control() && !NOT_IN_FILE_NAMES_OR_LINKS.contains(&character);
            if is_allowed { character } else { '-' }
        })
        .take(MAX_NAME_CHARACTERS)
        .collect();
    let trimmed = allowed.trim_matches([' ', '.']);
    if trimmed.is_empty() {
        "Untitled".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn svg(strokes: &[Stroke]) -> Option<String> {
    let Bounds { min, max } = Bounds::around(strokes.iter())?.expanded(PICTURE_MARGIN);
    let Position {
        x: width,
        y: height,
    } = max.offset_from(min);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.1}\" height=\"{height:.1}\" \
         viewBox=\"0 0 {width:.1} {height:.1}\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n\
         <g fill=\"none\" stroke=\"black\" stroke-linecap=\"round\">\n"
    );
    for stroke in strokes {
        let curves = stroke.curves();
        for line in curves.chunk_by(|a, b| pen_width(a) == pen_width(b)) {
            svg.extend(svg_path(line, min));
        }
    }
    svg.push_str("</g>\n</svg>\n");
    Some(svg)
}

fn svg_path(line: &[Curve], origin: Position) -> Option<String> {
    let first = line.first()?;
    let point = |position: Position| {
        let Position { x, y } = position.offset_from(origin);
        format!("{x:.1} {y:.1}")
    };
    let curves: String = line
        .iter()
        .flat_map(|curve| {
            [
                "Q".into(),
                point(curve.control),
                " ".into(),
                point(curve.end.center),
            ]
        })
        .collect();
    let (width, start) = (pen_width(first), point(first.start.center));
    Some(format!(
        "<path stroke-width=\"{width}\" d=\"M{start}{curves}\"/>\n"
    ))
}

fn pen_width(curve: &Curve) -> String {
    format!("{:.1}", curve.start.radius + curve.end.radius)
}
