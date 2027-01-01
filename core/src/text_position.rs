pub fn byte_index(text: &str, utf16: u32) -> usize {
    let mut passed = 0;
    text.char_indices()
        .find(|(_, character)| {
            let is_reached = passed >= utf16;
            passed += u32::from(character.len_utf16() == 2) + 1;
            is_reached
        })
        .map_or(text.len(), |(index, _)| index)
}

#[derive(Debug, PartialEq, uniffi::Record)]
pub struct TextEdit {
    pub start_utf16: u32,
    pub end_utf16: u32,
    pub replacement: String,
}

#[uniffi::export]
pub fn text_edit(old: &str, new: &str) -> TextEdit {
    let start = common_length(old.chars(), new.chars());
    let (old_rest, new_rest) = (
        old.get(start..).unwrap_or_default(),
        new.get(start..).unwrap_or_default(),
    );
    let end = common_length(old_rest.chars().rev(), new_rest.chars().rev());
    let removed = old_rest.get(..old_rest.len() - end).unwrap_or_default();
    let replacement = new_rest.get(..new_rest.len() - end).unwrap_or_default();
    let start_utf16 = utf16_length(old.get(..start).unwrap_or_default());
    TextEdit {
        start_utf16,
        end_utf16: start_utf16 + utf16_length(removed),
        replacement: replacement.to_owned(),
    }
}

fn common_length(a: impl Iterator<Item = char>, b: impl Iterator<Item = char>) -> usize {
    a.zip(b)
        .take_while(|(a, b)| a == b)
        .map(|(character, _)| character.len_utf8())
        .sum()
}

pub fn utf16_length(text: &str) -> u32 {
    text.chars()
        .map(|character| u32::from(character.len_utf16() == 2) + 1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_received_edit_only_touches_what_differs() {
        for (old, new, start_utf16, end_utf16, replacement) in [
            ("🥚 oak\nglue", "🥚 dark oak\nglue", 3, 3, "dark "),
            ("aaa", "aa", 2, 3, ""),
            ("same", "same", 4, 4, ""),
            ("é🥚", "é🥛", 1, 3, "🥛"),
        ] {
            let edit = TextEdit {
                start_utf16,
                end_utf16,
                replacement: replacement.to_owned(),
            };
            assert_eq!(text_edit(old, new), edit);
        }
    }
}
