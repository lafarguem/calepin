use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

const OPTIONS: Options = Options::ENABLE_STRIKETHROUGH.union(Options::ENABLE_TASKLISTS);

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum MarkdownStyle {
    Heading { font_scale: f32 },
    Bold,
    Italic,
    Strikethrough,
    Code,
    Quote,
    Link,
    Symbol,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MarkdownSpan {
    pub start_utf16: u32,
    pub end_utf16: u32,
    pub style: MarkdownStyle,
}

#[uniffi::export]
pub fn markdown_spans(text: &str) -> Vec<MarkdownSpan> {
    let mut styled = Vec::new();
    let mut symbols_from = 0;
    for (event, range) in Parser::new_ext(text, OPTIONS).into_offset_iter() {
        let content = match event {
            // WHY: CommonMark makes a heading of any line above "-", which starts a list here
            Event::Start(Tag::Heading { .. }) if !starts_with_hash(text, &range) => continue,
            Event::Start(tag) => {
                styled.extend(tag_style(&tag).map(|style| (range, style)));
                continue;
            }
            Event::Code(_) => {
                let content = without_backticks(text, range.clone());
                styled.push((range, MarkdownStyle::Code));
                content
            }
            Event::Text(_) | Event::Html(_) | Event::InlineHtml(_) => range,
            _ => continue,
        };
        styled.push((symbols_from..content.start, MarkdownStyle::Symbol));
        symbols_from = content.end;
    }
    styled.push((symbols_from..text.len(), MarkdownStyle::Symbol));
    to_utf16(text, styled)
}

pub fn first_line_without_symbols(text: &str) -> String {
    let mut line = String::new();
    for event in Parser::new_ext(text, OPTIONS) {
        match event {
            Event::Text(text) | Event::Code(text) => line.push_str(&text),
            Event::SoftBreak | Event::HardBreak => break,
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
        Tag::Link { .. } => Some(MarkdownStyle::Link),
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

    fn styled(text: &str) -> Vec<(String, MarkdownStyle)> {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        markdown_spans(text)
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
    fn styles_cover_the_text_and_symbols_the_user_typed() {
        use MarkdownStyle::{Bold, Code, Heading, Italic, Link, Quote, Strikethrough, Symbol};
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
        assert_styles("> said", &[("> said", Quote), (">", Symbol)]);
        assert_styles(
            "- [ ] see [site](https://a.b)",
            &[
                ("- [ ]", Symbol),
                ("[site](https://a.b)", Link),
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
