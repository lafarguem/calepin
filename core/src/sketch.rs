use uuid::Uuid;

use crate::text_position::{byte_index, utf16_length};

const FIRST_SKETCH: u32 = 0xF_0000;
const SKETCH_COUNT: u32 = 0xFFFE;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SketchInsertion {
    pub sketch: String,
    pub text: String,
    pub start_utf16: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SketchLine {
    pub start_utf16: u32,
    pub end_utf16: u32,
}

pub fn is_sketch(character: char) -> bool {
    (FIRST_SKETCH..FIRST_SKETCH + SKETCH_COUNT).contains(&u32::from(character))
}

#[uniffi::export]
pub fn new_sketch_insertion(text: &str, cursor_utf16: u32) -> SketchInsertion {
    let (before, after) = text
        .split_at_checked(byte_index(text, cursor_utf16))
        .unwrap_or((text, ""));
    let rest_of_line = after.split('\n').next().unwrap_or_default();
    let is_on_empty_line = rest_of_line.is_empty() && (before.is_empty() || before.ends_with('\n'));
    let is_on_last_line = rest_of_line.len() == after.len();
    let sketch = new_sketch();
    let line_before = if is_on_empty_line { "" } else { "\n" };
    let line_after = if is_on_last_line { "\n" } else { "" };
    SketchInsertion {
        text: format!("{line_before}{sketch}{line_after}"),
        sketch: sketch.to_string(),
        start_utf16: utf16_length(before) + utf16_length(rest_of_line),
    }
}

#[uniffi::export]
pub fn sketch_line(text: &str, sketch: &str) -> Option<SketchLine> {
    let (before, after) = text.split_once(sketch)?;
    let start_utf16 = utf16_length(before);
    let line_break = u32::from(after.starts_with('\n'));
    Some(SketchLine {
        start_utf16,
        end_utf16: start_utf16 + utf16_length(sketch) + line_break,
    })
}

fn new_sketch() -> char {
    let [.., high, low] = Uuid::now_v7().into_bytes();
    let number = u32::from(u16::from_be_bytes([high, low])) % SKETCH_COUNT;
    char::from_u32(FIRST_SKETCH + number).unwrap_or('\u{F0000}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_sketch_at(text: &str, cursor_utf16: u32) -> String {
        let insertion = new_sketch_insertion(text, cursor_utf16);
        let mut utf16: Vec<u16> = text.encode_utf16().collect();
        let start = insertion.start_utf16 as usize;
        utf16.splice(start..start, insertion.text.encode_utf16());
        String::from_utf16(&utf16)
            .unwrap()
            .replace(is_sketch, "SKETCH")
    }

    #[test]
    fn a_sketch_gets_its_own_line_after_the_one_being_written() {
        assert_eq!(with_sketch_at("", 0), "SKETCH\n");
        assert_eq!(with_sketch_at("🥚 one", 3), "🥚 one\nSKETCH\n");
        assert_eq!(with_sketch_at("one\ntwo", 1), "one\nSKETCH\ntwo");
        assert_eq!(with_sketch_at("one\n\ntwo", 4), "one\nSKETCH\ntwo");
    }

    #[test]
    fn removing_a_blank_sketch_leaves_no_empty_line() {
        let text = "🥚\n\u{F0001}\ntwo";
        let line = sketch_line(text, "\u{F0001}").unwrap();
        assert_eq!((line.start_utf16, line.end_utf16), (3, 6));
        assert_eq!(
            sketch_line("🥚 \u{F0001}", "\u{F0001}").unwrap().end_utf16,
            5
        );
        assert_eq!(sketch_line(text, "\u{F0002}"), None);
    }
}
