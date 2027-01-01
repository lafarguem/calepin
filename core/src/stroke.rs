use std::collections::BTreeMap;
use std::mem;
use std::time::Duration;

use crate::geometry::{Outline, Position, Segment};
use crate::pen::{Curve, MAX_RADIUS, Pen, Sample};

const ERASER_RADIUS: f32 = 10.0;

#[uniffi::export]
pub fn eraser_radius() -> f32 {
    ERASER_RADIUS
}

pub type Strokes = BTreeMap<String, Stroke>;

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min: Position,
    pub max: Position,
}

impl Bounds {
    pub fn around<'a>(strokes: impl Iterator<Item = &'a Stroke>) -> Option<Self> {
        strokes
            .flat_map(Stroke::positions)
            .map(|position| Self {
                min: position,
                max: position,
            })
            .reduce(Self::union)
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: Position {
                x: self.min.x.min(other.min.x),
                y: self.min.y.min(other.min.y),
            },
            max: Position {
                x: self.max.x.max(other.max.x),
                y: self.max.y.max(other.max.y),
            },
        }
    }

    pub fn expanded(self, margin: f32) -> Self {
        Self {
            min: self.min.moved(Position {
                x: -margin,
                y: -margin,
            }),
            max: self.max.moved(Position {
                x: margin,
                y: margin,
            }),
        }
    }

    pub fn contains(self, position: Position) -> bool {
        (self.min.x..=self.max.x).contains(&position.x)
            && (self.min.y..=self.max.y).contains(&position.y)
    }

    pub fn middle_y(self) -> f32 {
        f32::midpoint(self.min.y, self.max.y)
    }

    pub fn touches(self, other: Self) -> bool {
        self.expanded(MAX_RADIUS * 2.0).overlaps(other)
    }

    fn overlaps(self, other: Self) -> bool {
        self.min.x <= other.max.x
            && other.min.x <= self.max.x
            && self.min.y <= other.max.y
            && other.min.y <= self.max.y
    }

    pub fn closed_line(self) -> Vec<Position> {
        let Self { min, max } = self;
        let top_right = Position { x: max.x, y: min.y };
        let bottom_left = Position { x: min.x, y: max.y };
        vec![min, top_right, max, bottom_left, min]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub first_sample: Sample,
    pub next_samples: Vec<Sample>,
}

impl Stroke {
    pub fn outlines(&self) -> Vec<Outline> {
        let (mut pen, first_outline) = Pen::press(self.first_sample);
        let mut outlines = vec![first_outline];
        for sample in &self.next_samples {
            outlines.extend(pen.advance(*sample));
        }
        outlines.push(pen.lift());
        outlines
    }

    pub fn curves(&self) -> Vec<Curve> {
        Pen::curves(self.first_sample, &self.next_samples)
    }

    pub fn move_by(&mut self, by: Position) {
        self.transform(|position| position.moved(by));
    }

    pub fn transform(&mut self, transformed: impl Fn(Position) -> Position) {
        for sample in std::iter::once(&mut self.first_sample).chain(&mut self.next_samples) {
            sample.position = transformed(sample.position);
        }
    }

    pub fn is_mostly_inside(&self, polygon: &[Position]) -> bool {
        let inside = self.positions().filter(|p| p.is_inside(polygon)).count();
        inside * 2 > self.next_samples.len()
    }

    pub fn touches(&self, eraser: Segment) -> bool {
        let mut start = self.first_sample.position;
        let dot = Segment { start, end: start };
        let lines = self.next_samples.iter().map(|sample| Segment {
            start: mem::replace(&mut start, sample.position),
            end: sample.position,
        });
        std::iter::once(dot)
            .chain(lines)
            .any(|line| line.distance(eraser) <= ERASER_RADIUS + MAX_RADIUS)
    }

    pub fn positions(&self) -> impl Iterator<Item = Position> {
        std::iter::once(&self.first_sample)
            .chain(&self.next_samples)
            .map(|sample| sample.position)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let start = self.first_sample.time;
        std::iter::once(&self.first_sample)
            .chain(&self.next_samples)
            .flat_map(|sample| {
                let elapsed = sample.time.saturating_sub(start).as_micros();
                let microseconds = u32::try_from(elapsed).unwrap_or(u32::MAX);
                [
                    sample.position.x.to_le_bytes(),
                    sample.position.y.to_le_bytes(),
                    microseconds.to_le_bytes(),
                ]
            })
            .flatten()
            .collect()
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (fields, []) = bytes.as_chunks::<4>() else {
            return None;
        };
        let (samples, []) = fields.as_chunks::<3>() else {
            return None;
        };
        let mut samples = samples.iter().map(|&[x, y, microseconds]| Sample {
            position: Position {
                x: f32::from_le_bytes(x),
                y: f32::from_le_bytes(y),
            },
            time: Duration::from_micros(u32::from_le_bytes(microseconds).into()),
        });
        Some(Self {
            first_sample: samples.next()?,
            next_samples: samples.collect(),
        })
    }
}
