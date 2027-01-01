use std::time::Duration;

use crate::geometry::{Disc, Outline, Position, lerp};

pub const MAX_RADIUS: f32 = 2.0;
const MIN_RADIUS: f32 = 0.9;
const THINNEST_AT_UNITS_PER_SECOND: f32 = 2000.0;
const RADIUS_EASING: f32 = 0.25;
const MIN_SAMPLE_DISTANCE: f32 = 1.0;
const CURVE_STEPS: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Sample {
    pub position: Position,
    pub time: Duration,
}

pub struct Curve {
    pub start: Disc,
    pub control: Position,
    pub end: Disc,
}

impl Curve {
    fn nib_at(&self, ratio: f32) -> Disc {
        let Self {
            start,
            control,
            end,
        } = self;
        Disc {
            center: start
                .center
                .lerp(*control, ratio)
                .lerp(control.lerp(end.center, ratio), ratio),
            radius: lerp(start.radius, end.radius, ratio),
        }
    }
}

pub struct Pen {
    nib: Disc,
    last_sample: Sample,
}

impl Pen {
    pub fn press(sample: Sample) -> (Self, Outline) {
        let nib = Disc {
            center: sample.position,
            radius: lerp(MIN_RADIUS, MAX_RADIUS, 0.5),
        };
        let pen = Self {
            nib,
            last_sample: sample,
        };
        (pen, nib.hull(nib))
    }

    pub fn advance(&mut self, sample: Sample) -> Vec<Outline> {
        let Some(curve) = self.curve_to(sample) else {
            return Vec::new();
        };
        (1..=CURVE_STEPS)
            .map(|step| self.move_nib(curve.nib_at(f32::from(step) / f32::from(CURVE_STEPS))))
            .collect()
    }

    pub fn curves(first: Sample, next: &[Sample]) -> Vec<Curve> {
        let (mut pen, _) = Self::press(first);
        let mut curves = Vec::new();
        for sample in next {
            if let Some(curve) = pen.curve_to(*sample) {
                pen.nib = curve.end;
                curves.push(curve);
            }
        }
        let center = pen.last_sample.position;
        curves.push(Curve {
            start: pen.nib,
            control: center,
            end: Disc { center, ..pen.nib },
        });
        curves
    }

    fn curve_to(&mut self, sample: Sample) -> Option<Curve> {
        let distance = self.last_sample.position.distance(sample.position);
        if distance < MIN_SAMPLE_DISTANCE {
            return None;
        }
        let elapsed = sample.time.saturating_sub(self.last_sample.time);
        let start = self.nib;
        let control = self.last_sample.position;
        let end = Disc {
            center: control.lerp(sample.position, 0.5),
            radius: lerp(start.radius, radius_at(distance, elapsed), RADIUS_EASING),
        };
        self.last_sample = sample;
        Some(Curve {
            start,
            control,
            end,
        })
    }

    pub fn lift(mut self) -> Outline {
        let center = self.last_sample.position;
        self.move_nib(Disc { center, ..self.nib })
    }

    fn move_nib(&mut self, nib: Disc) -> Outline {
        let outline = self.nib.hull(nib);
        self.nib = nib;
        outline
    }
}

fn radius_at(distance: f32, elapsed: Duration) -> f32 {
    let speed = distance / elapsed.as_secs_f32().max(f32::EPSILON);
    let ratio = (speed / THINNEST_AT_UNITS_PER_SECOND).min(1.0);
    lerp(MAX_RADIUS, MIN_RADIUS, ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width_after_drawing(milliseconds_per_sample: u64) -> f32 {
        let sample = |index: u8| Sample {
            position: Position {
                x: f32::from(index) * 10.0,
                y: 0.0,
            },
            time: Duration::from_millis(u64::from(index) * milliseconds_per_sample),
        };
        let (mut pen, _) = Pen::press(sample(0));
        for index in 1..20 {
            pen.advance(sample(index));
        }
        pen.nib.radius
    }

    #[test]
    fn faster_strokes_are_thinner() {
        assert!(width_after_drawing(5) < width_after_drawing(100));
    }
}
