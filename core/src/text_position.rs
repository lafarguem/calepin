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
