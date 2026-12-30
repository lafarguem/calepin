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
        let distance = self.last_sample.position.distance(sample.position);
        if distance < MIN_SAMPLE_DISTANCE {
            return Vec::new();
        }
        let elapsed = sample.time.saturating_sub(self.last_sample.time);
        let start = self.nib;
        let control = self.last_sample.position;
        let end = Disc {
            center: control.lerp(sample.position, 0.5),
            radius: lerp(start.radius, radius_at(distance, elapsed), RADIUS_EASING),
        };
        self.last_sample = sample;
        (1..=CURVE_STEPS)
            .map(|step| {
                let ratio = f32::from(step) / f32::from(CURVE_STEPS);
                let center = start
                    .center
                    .lerp(control, ratio)
                    .lerp(control.lerp(end.center, ratio), ratio);
                let radius = lerp(start.radius, end.radius, ratio);
                self.move_nib(Disc { center, radius })
            })
            .collect()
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
