use loro::LoroDoc;
use loro::cursor::{Cursor, Side};

use crate::geometry::Position;
use crate::note::text;
use crate::pen::MAX_RADIUS;
use crate::stroke::Bounds;
use crate::text_position::utf16_length;

#[derive(Clone, Debug, Default, uniffi::Record)]
pub struct TextLayout {
    pub lines: Vec<LineExtent>,
    pub width_for_ink: f32,
    pub narrowest_width_for_ink: f32,
}

#[uniffi::export]
pub fn line_ranges_utf16(text: &str) -> Vec<LineRange> {
    let mut start_utf16 = 0;
    let mut ranges = Vec::new();
    for line in text.split('\n') {
        let end_utf16 = start_utf16 + utf16_length(line);
        ranges.push(LineRange {
            start_utf16,
            end_utf16,
        });
        start_utf16 = end_utf16 + 1;
    }
    ranges
}

#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct LineExtent {
    pub top: f32,
    pub bottom: f32,
}

#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct LineRange {
    pub start_utf16: u32,
    pub end_utf16: u32,
}

pub struct LaidOutText {
    document: LoroDoc,
    layout: TextLayout,
    line_starts: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Edge {
    Top,
    Bottom,
}

#[derive(Clone, Debug)]
pub struct Anchor {
    edge: Edge,
    y_when_anchored: f32,
    pub drawn_width: f32,
    character: Cursor,
}

#[derive(Clone, Copy)]
pub struct InkTransform {
    scale: f32,
    saved_y: f32,
    shown_y: f32,
}

impl InkTransform {
    pub fn shown(self, saved: Position) -> Position {
        Position {
            x: saved.x * self.scale,
            y: self.shown_y + (saved.y - self.saved_y) * self.scale,
        }
    }

    pub fn saved(self, shown: Position) -> Position {
        Position {
            x: shown.x / self.scale,
            y: self.saved_y + (shown.y - self.shown_y) / self.scale,
        }
    }
}

impl LaidOutText {
    pub fn new(document: LoroDoc) -> Self {
        Self {
            document,
            layout: TextLayout::default(),
            line_starts: Vec::new(),
        }
    }

    pub fn lay_out(&mut self, layout: TextLayout) {
        let text = text(&self.document).to_string();
        let after_breaks = text
            .chars()
            .enumerate()
            .filter(|(_, character)| *character == '\n')
            .map(|(index, _)| index + 1);
        self.line_starts = std::iter::once(0).chain(after_breaks).collect();
        self.layout = layout;
    }

    pub fn anchor(&self, ink: Bounds) -> Option<Anchor> {
        let y = ink.middle_y();
        let text = text(&self.document);
        let is_below_text = self.layout.lines.last().is_none_or(|last| y >= last.bottom);
        let (edge, character) = if is_below_text {
            (Edge::Bottom, text.len_unicode().checked_sub(1)?)
        } else {
            let lines_above = self.layout.lines.partition_point(|line| line.top <= y);
            let line = lines_above.saturating_sub(1);
            (Edge::Top, *self.line_starts.get(line)?)
        };
        let character = text.get_cursor(character, Side::Middle)?;
        let y_when_anchored = self.edge_y(edge, &character)?;
        Some(Anchor {
            edge,
            y_when_anchored,
            drawn_width: self
                .layout
                .narrowest_width_for_ink
                .max(ink.max.x + MAX_RADIUS),
            character,
        })
    }

    pub fn transform(&self, anchor: Option<&Anchor>) -> InkTransform {
        let Some(anchor) = anchor else {
            return InkTransform {
                scale: 1.0,
                saved_y: 0.0,
                shown_y: 0.0,
            };
        };
        InkTransform {
            scale: (self.layout.width_for_ink / anchor.drawn_width).min(1.0),
            saved_y: anchor.y_when_anchored,
            shown_y: self
                .edge_y(anchor.edge, &anchor.character)
                .unwrap_or(anchor.y_when_anchored),
        }
    }

    fn edge_y(&self, edge: Edge, character: &Cursor) -> Option<f32> {
        let index = self.document.get_cursor_pos(character).ok()?.current.pos;
        let lines_started = self.line_starts.partition_point(|start| *start <= index);
        let line = self.layout.lines.get(lines_started.checked_sub(1)?)?;
        Some(match edge {
            Edge::Top => line.top,
            Edge::Bottom => line.bottom,
        })
    }
}

impl Anchor {
    pub fn on_same_character(self, from: &LoroDoc, to: &LoroDoc) -> Option<Self> {
        let index = from.get_cursor_pos(&self.character).ok()?.current.pos;
        let character = text(to).get_cursor(index, Side::Middle)?;
        Some(Self { character, ..self })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let edge = u8::from(self.edge == Edge::Bottom);
        let mut bytes = vec![edge];
        bytes.extend(self.y_when_anchored.to_le_bytes());
        bytes.extend(self.drawn_width.to_le_bytes());
        bytes.extend(self.character.encode());
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (edge, rest) = bytes.split_first()?;
        let (y, rest) = rest.split_first_chunk::<4>()?;
        let (width, character) = rest.split_first_chunk::<4>()?;
        Some(Self {
            edge: if *edge == 0 { Edge::Top } else { Edge::Bottom },
            y_when_anchored: f32::from_le_bytes(*y),
            drawn_width: f32::from_le_bytes(*width),
            character: Cursor::decode(character).ok()?,
        })
    }
}
