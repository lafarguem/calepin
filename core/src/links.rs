use std::ops::Range;

use pulldown_cmark::{Event, LinkType, Parser, Tag};

use crate::markdown::OPTIONS;

const OPENING: &str = "[[";
const CLOSING: &str = "]]";

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LinkDraft {
    pub start_utf16: u32,
    pub query: String,
}

#[uniffi::export]
pub fn link_draft(text: &str, cursor_utf16: u32) -> Option<LinkDraft> {
    let (before, after) = text.split_at_checked(byte_index(text, cursor_utf16))?;
    let start = before.rfind(OPENING)?;
    let query = before.get(start + OPENING.len()..)?;
    let rest_of_line = after.lines().next().unwrap_or_default();
    let is_closed = rest_of_line
        .split(OPENING)
        .next()
        .is_some_and(|rest| rest.contains(CLOSING));
    if query.contains(['\n', ']']) || is_closed {
        return None;
    }
    let start_utf16 = before.get(..start)?.encode_utf16().count();
    Some(LinkDraft {
        start_utf16: u32::try_from(start_utf16).ok()?,
        query: query.to_owned(),
    })
}

#[uniffi::export]
pub fn link_to_page_named(name: &str) -> String {
    format!("{OPENING}{name}{CLOSING}")
}

pub fn with_renamed_links(
    text: &str,
    is_renamed: impl Fn(&str) -> bool,
    new_name: &str,
) -> Option<String> {
    let renamed: Vec<Range<usize>> = Parser::new_ext(text, OPTIONS)
        .into_offset_iter()
        .filter_map(|(event, range)| match event {
            Event::Start(Tag::Link {
                link_type: LinkType::WikiLink { .. },
                dest_url,
                ..
            }) if is_renamed(&dest_url) => {
                let name = range.start + OPENING.len();
                Some(name..name + dest_url.len())
            }
            _ => None,
        })
        .collect();
    let mut changed = text.to_owned();
    for range in renamed.iter().rev() {
        changed.replace_range(range.clone(), new_name);
    }
    (!renamed.is_empty()).then_some(changed)
}

fn byte_index(text: &str, utf16: u32) -> usize {
    let mut passed = 0;
    text.char_indices()
        .find(|(_, character)| {
            let is_reached = passed >= utf16;
            passed += u32::from(character.len_utf16() == 2) + 1;
            is_reached
        })
        .map_or(text.len(), |(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_are_offered_only_while_a_link_is_being_typed() {
        let query_at_end = |text: &str| {
            let cursor = u32::try_from(text.encode_utf16().count()).unwrap();
            link_draft(text, cursor).map(|draft| (draft.start_utf16, draft.query))
        };
        assert_eq!(query_at_end("🥚 [[Kit"), Some((3, "Kit".to_owned())));
        assert_eq!(
            query_at_end("[[Kitchen]] and [["),
            Some((16, String::new()))
        );
        assert_eq!(query_at_end("[[Kitchen]]"), None);
        assert_eq!(query_at_end("[[Kit\nnext"), None);
        assert_eq!(query_at_end("[Kit"), None);
        assert_eq!(link_draft("[[Kitchen]]", 5), None);
        assert!(link_draft("[[Kit and [[Plan]]", 5).is_some());
    }
}
