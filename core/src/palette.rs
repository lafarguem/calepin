#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct Palette {
    pub page: u32,
    pub side: u32,
    pub ink: u32,
    pub faint: u32,
    pub symbol: u32,
    pub line: u32,
    pub selected: u32,
    pub note_link: u32,
    pub web_link: u32,
}

const LIGHT: Palette = Palette {
    page: grey(0xff),
    side: grey(0xf6),
    ink: grey(0x1b),
    faint: grey(0x6c),
    symbol: grey(0x9a),
    line: grey(0xe7),
    selected: grey(0xe9),
    note_link: grey(0xd6),
    web_link: rgb(0x24, 0x53, 0xf0),
};

const DARK: Palette = Palette {
    page: grey(0x16),
    side: grey(0x1d),
    ink: grey(0xec),
    faint: grey(0x9c),
    symbol: grey(0x72),
    line: grey(0x2c),
    selected: grey(0x2d),
    note_link: grey(0x4a),
    web_link: rgb(0x8f, 0xa9, 0xff),
};

#[uniffi::export]
pub fn palette_rgb(dark: bool) -> Palette {
    if dark { DARK } else { LIGHT }
}

const fn grey(level: u8) -> u32 {
    rgb(level, level, level)
}

const fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    u32::from_be_bytes([0, red, green, blue])
}
