use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::item_list::Item;
use crate::markdown::first_line_without_symbols;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchResult {
    pub page: Item,
    pub line: String,
}

struct SearchedText {
    shown: String,
    folded: String,
}

struct SearchedPage {
    page: Item,
    name: String,
    lines: Vec<SearchedText>,
}

#[derive(uniffi::Object)]
pub struct Search {
    pages: Vec<SearchedPage>,
}

impl Search {
    pub fn new(pages: impl IntoIterator<Item = (Item, String)>) -> Self {
        let pages = pages.into_iter().map(|(page, text)| SearchedPage {
            name: folded(&page.name),
            lines: text
                .lines()
                .map(first_line_without_symbols)
                .filter(|line| !line.trim().is_empty())
                .map(|shown| SearchedText {
                    folded: folded(&shown),
                    shown,
                })
                .collect(),
            page,
        });
        Self {
            pages: pages.collect(),
        }
    }
}

#[uniffi::export]
impl Search {
    pub fn results(&self, query: &str) -> Vec<SearchResult> {
        let query = folded(query);
        let words: Vec<&str> = query.split_whitespace().collect();
        let (named, mentioned): (Vec<_>, Vec<_>) = self
            .pages
            .iter()
            .filter(|page| page.contains_all(&words))
            .partition(|page| words.iter().all(|word| page.name.contains(word)));
        named
            .into_iter()
            .chain(mentioned)
            .map(|page| SearchResult {
                page: page.page.clone(),
                line: page.line_for(&words),
            })
            .collect()
    }
}

impl SearchedPage {
    fn contains_all(&self, words: &[&str]) -> bool {
        words.iter().all(|word| {
            self.name.contains(word) || self.lines.iter().any(|line| line.folded.contains(word))
        })
    }

    fn line_for(&self, words: &[&str]) -> String {
        self.lines
            .iter()
            .find(|line| words.iter().any(|word| line.folded.contains(word)))
            .or_else(|| self.lines.first())
            .map_or_else(String::new, |line| line.shown.clone())
    }
}

pub fn folded(text: &str) -> String {
    text.nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect::<String>()
        .to_lowercase()
        .replace('œ', "oe")
}
