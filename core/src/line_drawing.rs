use crate::geometry::Position;
use crate::stroke::Stroke;

const MIN_PICTURE_STEP: f32 = 0.5;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Polyline {
    pub positions: Vec<Position>,
}

#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum ControlIcon {
    Plus,
    Pen,
    Eraser,
    Undo,
    Redo,
    Search,
}

type IconLines = &'static [&'static [(f32, f32)]];

const PLUS: IconLines = &[&[(12.0, 5.0), (12.0, 19.0)], &[(5.0, 12.0), (19.0, 12.0)]];
const PEN: IconLines = &[
    &[
        (4.0, 20.0),
        (6.0, 14.0),
        (16.0, 4.0),
        (20.0, 8.0),
        (10.0, 18.0),
        (4.0, 20.0),
    ],
    &[(13.0, 7.0), (17.0, 11.0)],
];
const ERASER: IconLines = &[
    &[
        (8.0, 19.0),
        (3.0, 14.0),
        (13.0, 4.0),
        (20.0, 11.0),
        (12.0, 19.0),
        (8.0, 19.0),
    ],
    &[(8.0, 9.0), (15.0, 16.0)],
    &[(12.0, 19.0), (21.0, 19.0)],
];
const UNDO: IconLines = &[
    &[(9.0, 5.0), (4.0, 10.0), (9.0, 15.0)],
    &[
        (4.0, 10.0),
        (14.0, 10.0),
        (19.0, 12.0),
        (19.0, 17.0),
        (15.0, 19.0),
        (11.0, 19.0),
    ],
];
const REDO: IconLines = &[
    &[(15.0, 5.0), (20.0, 10.0), (15.0, 15.0)],
    &[
        (20.0, 10.0),
        (10.0, 10.0),
        (5.0, 12.0),
        (5.0, 17.0),
        (9.0, 19.0),
        (13.0, 19.0),
    ],
];

const SEARCH: IconLines = &[
    &[
        (15.1, 15.1),
        (12.2, 16.8),
        (8.8, 16.8),
        (5.9, 15.1),
        (4.2, 12.2),
        (4.2, 8.8),
        (5.9, 5.9),
        (8.8, 4.2),
        (12.2, 4.2),
        (15.1, 5.9),
        (16.8, 8.8),
        (16.8, 12.2),
        (15.1, 15.1),
    ],
    &[(15.1, 15.1), (20.0, 20.0)],
];

#[uniffi::export]
pub fn icon_lines_on_24_unit_grid(icon: ControlIcon) -> Vec<Polyline> {
    let lines = match icon {
        ControlIcon::Plus => PLUS,
        ControlIcon::Pen => PEN,
        ControlIcon::Eraser => ERASER,
        ControlIcon::Undo => UNDO,
        ControlIcon::Redo => REDO,
        ControlIcon::Search => SEARCH,
    };
    lines
        .iter()
        .map(|line| Polyline {
            positions: line.iter().map(|&(x, y)| Position { x, y }).collect(),
        })
        .collect()
}

pub fn picture<'a>(
    strokes: impl Iterator<Item = &'a Stroke> + Clone,
    width: f32,
    height: f32,
) -> Vec<Polyline> {
    let (mut min, mut max) = (
        Position {
            x: f32::INFINITY,
            y: f32::INFINITY,
        },
        Position {
            x: f32::NEG_INFINITY,
            y: f32::NEG_INFINITY,
        },
    );
    for position in strokes.clone().flat_map(Stroke::positions) {
        min = Position {
            x: min.x.min(position.x),
            y: min.y.min(position.y),
        };
        max = Position {
            x: max.x.max(position.x),
            y: max.y.max(position.y),
        };
    }
    let scale = (width / (max.x - min.x))
        .min(height / (max.y - min.y))
        .min(1.0);
    let center = min.lerp(max, 0.5);
    let fitted = |position: Position| Position {
        x: width / 2.0 + (position.x - center.x) * scale,
        y: height / 2.0 + (position.y - center.y) * scale,
    };
    strokes
        .map(|stroke| thinned(stroke.positions().map(fitted)))
        .collect()
}

fn thinned(positions: impl Iterator<Item = Position>) -> Polyline {
    let mut kept: Vec<Position> = Vec::new();
    let mut end = None;
    for position in positions {
        let is_far = kept
            .last()
            .is_none_or(|last| last.distance(position) >= MIN_PICTURE_STEP);
        if is_far {
            kept.push(position);
        }
        end = Some(position);
    }
    kept.extend(end);
    Polyline { positions: kept }
}
