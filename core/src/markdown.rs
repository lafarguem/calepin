use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};

use crate::index::ItemKind;
use crate::sketch::is_sketch;

pub const OPTIONS: Options = Options::ENABLE_STRIKETHROUGH
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_WIKILINKS);

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LinkedPage {
    pub id: String,
    pub kind: ItemKind,
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum MarkdownStyle {
    Heading { font_scale: f32 },
    Bold,
    Italic,
    Strikethrough,
    Code,
    Quote,
    WebLink { url: String },
    PageLink { page: LinkedPage },
    PageLinkSymbol { page: LinkedPage },
    Sketch { sketch: String },
    Symbol,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MarkdownSpan {
    pub start_utf16: u32,
    pub end_utf16: u32,
    pub style: MarkdownStyle,
}

pub fn markdown_spans(
    text: &str,
    page_named: impl Fn(&str) -> Option<LinkedPage>,
) -> Vec<MarkdownSpan> {
    let mut styler = Styler {
        text,
        page_named,
        styled: Vec::new(),
        symbols_from: 0,
        symbol_style: MarkdownStyle::Symbol,
    };
    for (event, range) in Parser::new_ext(text, OPTIONS).into_offset_iter() {
        styler.add(&event, range);
    }
    styler.add_symbols_until(text.len());
    styler.styled.extend(sketches(text));
    to_utf16(text, styler.styled)
}

fn sketches(text: &str) -> impl Iterator<Item = (Range<usize>, MarkdownStyle)> {
    text.char_indices()
        .filter(|(_, character)| is_sketch(*character))
        .map(|(start, character)| {
            let sketch = character.to_string();
            (
                start..start + character.len_utf8(),
                MarkdownStyle::Sketch { sketch },
            )
        })
}

struct Styler<'a, F> {
    text: &'a str,
    page_named: F,
    styled: Vec<(Range<usize>, MarkdownStyle)>,
    symbols_from: usize,
    symbol_style: MarkdownStyle,
}

impl<F: Fn(&str) -> Option<LinkedPage>> Styler<'_, F> {
    fn add(&mut self, event: &Event, range: Range<usize>) {
        match event {
            // WHY: CommonMark makes a heading of any line above "-", which starts a list here
            Event::Start(Tag::Heading { .. }) if !starts_with_hash(self.text, &range) => {}
            Event::Start(Tag::Link {
                link_type: LinkType::WikiLink { .. },
                dest_url,
                ..
            }) => self.start_page_link(dest_url, range),
            Event::End(TagEnd::Link) => {
                self.add_symbols_until(range.end);
                self.symbol_style = MarkdownStyle::Symbol;
            }
            Event::Start(tag) => {
                self.styled
                    .extend(tag_style(tag).map(|style| (range, style)));
            }
            Event::Code(_) => {
                self.styled.push((range.clone(), MarkdownStyle::Code));
                self.add_content(without_backticks(self.text, range));
            }
            Event::Text(_) | Event::Html(_) | Event::InlineHtml(_) => self.add_content(range),
            _ => {}
        }
    }

    fn start_page_link(&mut self, name: &str, range: Range<usize>) {
        self.add_symbols_until(range.start);
        if let Some(page) = (self.page_named)(name) {
            self.symbol_style = MarkdownStyle::PageLinkSymbol { page: page.clone() };
            self.styled.push((range, MarkdownStyle::PageLink { page }));
        }
    }

    fn add_content(&mut self, content: Range<usize>) {
        self.add_symbols_until(content.start);
        self.symbols_from = content.end;
    }

    fn add_symbols_until(&mut self, end: usize) {
        let symbols = self.symbols_from..end;
        self.styled.push((symbols, self.symbol_style.clone()));
        self.symbols_from = end;
    }
}

pub fn first_line_without_symbols(text: &str) -> String {
    let mut line = String::new();
    for event in Parser::new_ext(text, OPTIONS) {
        match event {
            Event::Text(text) | Event::Code(text) => {
                line.extend(text.chars().filter(|character| !is_sketch(*character)));
            }
            Event::SoftBreak | Event::HardBreak if !line.is_empty() => break,
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock,
            ) if !line.is_empty() => {
                break;
            }
            _ => {}
        }
    }
    line.lines().next().unwrap_or_default().to_owned()
}

fn tag_style(tag: &Tag) -> Option<MarkdownStyle> {
    match tag {
        Tag::Heading { level, .. } => Some(MarkdownStyle::Heading {
            font_scale: match level {
                HeadingLevel::H1 => 1.4,
                HeadingLevel::H2 => 1.2,
                _ => 1.0,
            },
        }),
        Tag::Strong => Some(MarkdownStyle::Bold),
        Tag::Emphasis => Some(MarkdownStyle::Italic),
        Tag::Strikethrough => Some(MarkdownStyle::Strikethrough),
        Tag::CodeBlock(_) => Some(MarkdownStyle::Code),
        Tag::BlockQuote(_) => Some(MarkdownStyle::Quote),
        Tag::Link { dest_url, .. } => Some(MarkdownStyle::WebLink {
            url: dest_url.to_string(),
        }),
        _ => None,
    }
}

fn starts_with_hash(text: &str, range: &Range<usize>) -> bool {
    text.get(range.clone())
        .is_some_and(|heading| heading.starts_with('#'))
}

fn without_backticks(text: &str, range: Range<usize>) -> Range<usize> {
    let code = text.get(range.clone()).unwrap_or_default();
    let backticks = code.len() - code.trim_start_matches('`').len();
    range.start + backticks..range.end - backticks
}

fn to_utf16(text: &str, styled: Vec<(Range<usize>, MarkdownStyle)>) -> Vec<MarkdownSpan> {
    let mut offsets = vec![0; text.len() + 1];
    let mut utf16 = 0;
    for (index, character) in text.char_indices() {
        if let Some(offset) = offsets.get_mut(index) {
            *offset = utf16;
        }
        utf16 += u32::from(character.len_utf16() == 2) + 1;
    }
    if let Some(end) = offsets.last_mut() {
        *end = utf16;
    }
    styled
        .into_iter()
        .filter(|(range, _)| {
            let covered = text.get(range.clone());
            covered.is_some_and(|covered| !covered.trim().is_empty())
        })
        .filter_map(|(range, style)| {
            Some(MarkdownSpan {
                start_utf16: *offsets.get(range.start)?,
                end_utf16: *offsets.get(range.end)?,
                style,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_named(name: &str) -> Option<LinkedPage> {
        (name == "Plan").then(plan)
    }

    fn plan() -> LinkedPage {
        LinkedPage {
            id: "1".to_owned(),
            kind: ItemKind::Whiteboard,
        }
    }

    fn styled(text: &str) -> Vec<(String, MarkdownStyle)> {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        markdown_spans(text, page_named)
            .into_iter()
            .map(|span| {
                let range = span.start_utf16 as usize..span.end_utf16 as usize;
                let covered = String::from_utf16(&utf16[range]).unwrap();
                (covered.trim().to_owned(), span.style)
            })
            .collect()
    }

    fn assert_styles(text: &str, expected: &[(&str, MarkdownStyle)]) {
        let mut actual = styled(text);
        for (covered, style) in expected {
            let found = actual
                .iter()
                .position(|(text, found)| text == covered && found == style);
            assert!(
                found.is_some(),
                "{covered:?} {style:?} missing in {actual:?}"
            );
            actual.remove(found.unwrap());
        }
        assert_eq!(actual, []);
    }

    #[test]
    fn links_to_known_pages_stand_out_and_others_stay_plain() {
        use MarkdownStyle::{Bold, PageLink, PageLinkSymbol, Symbol};
        assert_styles(
            "**[[Plan]]** or [[Lost]]",
            &[
                ("**[[Plan]]**", Bold),
                ("**", Symbol),
                ("[[Plan]]", PageLink { page: plan() }),
                ("[[", PageLinkSymbol { page: plan() }),
                ("]]", PageLinkSymbol { page: plan() }),
                ("**", Symbol),
                ("[[", Symbol),
                ("]]", Symbol),
            ],
        );
    }

    #[test]
    fn styles_cover_the_text_and_symbols_the_user_typed() {
        use MarkdownStyle::{Bold, Code, Heading, Italic, Strikethrough, Symbol};
        assert_styles(
            "## Été 🥚\n\nplain",
            &[("## Été 🥚", Heading { font_scale: 1.2 }), ("##", Symbol)],
        );
        assert_styles(
            "🥚 **bold** and *it*",
            &[
                ("**bold**", Bold),
                ("**", Symbol),
                ("**", Symbol),
                ("*it*", Italic),
                ("*", Symbol),
                ("*", Symbol),
            ],
        );
        assert_styles(
            "~~old~~ `x`",
            &[
                ("~~old~~", Strikethrough),
                ("~~", Symbol),
                ("~~", Symbol),
                ("`x`", Code),
                ("`", Symbol),
                ("`", Symbol),
            ],
        );
    }

    #[test]
    fn styles_cover_quotes_tasks_and_web_links() {
        use MarkdownStyle::{Quote, Symbol, WebLink};
        assert_styles("> said", &[("> said", Quote), (">", Symbol)]);
        assert_styles(
            "- [ ] see [site](https://a.b)",
            &[
                ("- [ ]", Symbol),
                (
                    "[site](https://a.b)",
                    WebLink {
                        url: "https://a.b".to_owned(),
                    },
                ),
                ("[", Symbol),
                ("](https://a.b)", Symbol),
            ],
        );
    }

    #[test]
    fn first_line_reads_without_symbols() {
        for (text, expected) in [
            (
                "One **oak** plank, `x` and [a link](https://a.b)\nsecond",
                "One oak plank, x and a link",
            ),
            ("\n\n# Title\n\ntext", "Title"),
            ("- [ ] milk\n- eggs", "milk"),
            ("```\ncode\nmore\n```", "code"),
            ("", ""),
        ] {
            assert_eq!(first_line_without_symbols(text), expected);
        }
    }

    #[test]
    fn starting_a_list_does_not_turn_the_line_above_into_a_heading() {
        assert_styles("Groceries:\n-", &[("-", MarkdownStyle::Symbol)]);
    }

    #[test]
    fn unfinished_markdown_is_left_plain() {
        for text in ["", "**bold", "#hashtag", "2 * 3 * 4", "`code"] {
            assert_styles(text, &[]);
        }
    }

    #[test]
    fn text_inside_code_blocks_is_not_styled_as_markdown() {
        assert_styles(
            "```\n# not a title\n```",
            &[
                ("```\n# not a title\n```", MarkdownStyle::Code),
                ("```", MarkdownStyle::Symbol),
                ("```", MarkdownStyle::Symbol),
            ],
        );
    }
}
