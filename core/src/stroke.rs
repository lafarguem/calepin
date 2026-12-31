use std::collections::BTreeMap;
use std::mem;
use std::time::Duration;

use crate::geometry::{Outline, Position, Segment};
use crate::pen::{MAX_RADIUS, Pen, Sample};

const ERASER_RADIUS: f32 = 10.0;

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
            .reduce(|a, b| Self {
                min: Position {
                    x: a.min.x.min(b.min.x),
                    y: a.min.y.min(b.min.y),
                },
                max: Position {
                    x: a.max.x.max(b.max.x),
                    y: a.max.y.max(b.max.y),
                },
            })
    }
}

#[derive(Debug, PartialEq)]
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
