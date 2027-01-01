const FIRST_SKETCH: u32 = 0xF_0000;
const SKETCH_COUNT: u32 = 0xFFFE;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FormerSketch {
    pub id: String,
    pub start_utf16: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TextWithFormerSketches {
    pub text: String,
    pub sketches: Vec<FormerSketch>,
}

pub fn is_sketch(character: char) -> bool {
    (FIRST_SKETCH..FIRST_SKETCH + SKETCH_COUNT).contains(&u32::from(character))
}
