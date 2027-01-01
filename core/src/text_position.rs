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

pub fn utf16_length(text: &str) -> u32 {
    text.chars()
        .map(|character| u32::from(character.len_utf16() == 2) + 1)
        .sum()
}

#[uniffi::export]
pub fn first_line_after_edit_utf16(old: &str, new: &str) -> Option<u32> {
    if old == new {
        return None;
    }
    let unchanged: usize = old
        .chars()
        .rev()
        .zip(new.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(character, _)| character.len_utf8())
        .sum();
    let old_start = old.get(..old.len() - unchanged)?;
    let (new_start, rest) = new.split_at_checked(new.len() - unchanged)?;
    let is_line_start = |before: &str| before.is_empty() || before.ends_with('\n');
    let (rest_of_line, lines_after) = if is_line_start(old_start) && is_line_start(new_start) {
        ("", rest)
    } else {
        rest.split_at_checked(rest.find('\n')? + 1)?
    };
    let has_text = !lines_after.trim().is_empty();
    has_text.then(|| utf16_length(new_start) + utf16_length(rest_of_line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_after_an_edit_are_found_unless_nothing_is_written_there() {
        let after = first_line_after_edit_utf16;
        assert_eq!(after("🥚\ntwo", "🥚\n\ntwo"), Some(4));
        assert_eq!(after("one\ntwo", "one\n\ntwo"), Some(5));
        assert_eq!(after("two", "\ntwo"), Some(1));
        assert_eq!(after("one\ntwo\nsix", "one\nsix"), Some(4));
        assert_eq!(after("one\ntwo", "one more\ntwo"), Some(9));
        assert_eq!(after("one\ntwo", "one\ntwo\n"), None);
        assert_eq!(after("one\ntwo", "one\ntwo"), None);
        assert_eq!(after("one\n\n\n", "one\n\n\n\n"), None);
    }
}
