use std::f32::consts::{PI, TAU};

const ARC_STEPS: u8 = 12;

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Outline {
    pub vertices: Vec<Position>,
}

#[derive(Clone, Copy, Debug)]
pub struct Disc {
    pub center: Position,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub start: Position,
    pub end: Position,
}

impl Position {
    pub fn distance(self, other: Self) -> f32 {
        (other.x - self.x).hypot(other.y - self.y)
    }

    pub fn moved(self, by: Self) -> Self {
        Self {
            x: self.x + by.x,
            y: self.y + by.y,
        }
    }

    pub fn offset_from(self, start: Self) -> Self {
        Self {
            x: self.x - start.x,
            y: self.y - start.y,
        }
    }

    pub fn is_inside(self, polygon: &[Self]) -> bool {
        let previous = polygon.iter().cycle().skip(polygon.len().saturating_sub(1));
        polygon
            .iter()
            .zip(previous)
            .filter(|(a, b)| {
                (a.y > self.y) != (b.y > self.y)
                    && self.x < lerp(a.x, b.x, (self.y - a.y) / (b.y - a.y))
            })
            .count()
            % 2
            == 1
    }

    pub fn lerp(self, other: Self, ratio: f32) -> Self {
        Self {
            x: lerp(self.x, other.x, ratio),
            y: lerp(self.y, other.y, ratio),
        }
    }
}

impl Segment {
    pub fn distance(self, other: Self) -> f32 {
        if self.crosses(other) {
            return 0.0;
        }
        self.distance_to_position(other.start)
            .min(self.distance_to_position(other.end))
            .min(other.distance_to_position(self.start))
            .min(other.distance_to_position(self.end))
    }

    fn distance_to_position(self, position: Position) -> f32 {
        let (dx, dy) = (self.end.x - self.start.x, self.end.y - self.start.y);
        let squared_length = dx * dx + dy * dy;
        if squared_length == 0.0 {
            return self.start.distance(position);
        }
        let projection = (position.x - self.start.x) * dx + (position.y - self.start.y) * dy;
        let ratio = (projection / squared_length).clamp(0.0, 1.0);
        self.start.lerp(self.end, ratio).distance(position)
    }

    fn crosses(self, other: Self) -> bool {
        self.side(other.start) * self.side(other.end) < 0.0
            && other.side(self.start) * other.side(self.end) < 0.0
    }

    fn side(self, position: Position) -> f32 {
        (self.end.x - self.start.x) * (position.y - self.start.y)
            - (self.end.y - self.start.y) * (position.x - self.start.x)
    }
}

impl Disc {
    pub fn hull(self, other: Self) -> Outline {
        let distance = self.center.distance(other.center);
        let radius_difference = self.radius - other.radius;
        if distance <= radius_difference.abs() {
            let larger = if radius_difference > 0.0 { self } else { other };
            return Outline {
                vertices: larger.arc(0.0, TAU).collect(),
            };
        }
        let heading = (other.center.y - self.center.y).atan2(other.center.x - self.center.x);
        let tangent = (radius_difference / distance).acos();
        Outline {
            vertices: self
                .arc(heading + tangent, 2.0 * (PI - tangent))
                .chain(other.arc(heading - tangent, 2.0 * tangent))
                .collect(),
        }
    }

    fn arc(self, from: f32, sweep: f32) -> impl Iterator<Item = Position> {
        (0..=ARC_STEPS).map(move |step| {
            let angle = from + sweep * f32::from(step) / f32::from(ARC_STEPS);
            Position {
                x: self.center.x + self.radius * angle.cos(),
                y: self.center.y + self.radius * angle.sin(),
            }
        })
    }
}

pub fn lerp(from: f32, to: f32, ratio: f32) -> f32 {
    from + (to - from) * ratio
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(x: f32, y: f32) -> Position {
        Position { x, y }
    }

    fn signed_area(outline: &Outline) -> f32 {
        let vertices = &outline.vertices;
        vertices
            .iter()
            .zip(vertices.iter().cycle().skip(1))
            .map(|(a, b)| (a.x * b.y - b.x * a.y) / 2.0)
            .sum()
    }

    #[test]
    fn hulls_wind_the_same_way_in_every_direction() {
        let start = Disc {
            center: position(0.0, 0.0),
            radius: 1.0,
        };
        for (x, y) in [(5.0, 0.0), (0.0, 5.0), (-5.0, 0.0), (0.0, -5.0), (0.1, 0.0)] {
            let end = Disc {
                center: position(x, y),
                radius: 2.0,
            };
            assert!(signed_area(&start.hull(end)) > 0.0);
            assert!(signed_area(&end.hull(start)) > 0.0);
        }
    }

    #[test]
    fn segment_distance_covers_crossing_and_separate_segments() {
        let horizontal = Segment {
            start: position(0.0, 0.0),
            end: position(10.0, 0.0),
        };
        let crossing = Segment {
            start: position(5.0, -5.0),
            end: position(5.0, 5.0),
        };
        let above = Segment {
            start: position(5.0, 3.0),
            end: position(5.0, 9.0),
        };
        assert_eq!(horizontal.distance(crossing), 0.0);
        assert_eq!(horizontal.distance(above), 3.0);
    }
}
