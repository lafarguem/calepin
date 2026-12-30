use crate::geometry::Position;

const MIN_SCALE: f32 = 0.1;
const MAX_SCALE: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Viewport {
    pub scale: f32,
    pub offset: Position,
}

#[uniffi::export]
pub fn viewport_identity() -> Viewport {
    Viewport {
        scale: 1.0,
        offset: Position { x: 0.0, y: 0.0 },
    }
}

#[uniffi::export]
pub fn viewport_to_board(viewport: Viewport, screen: Position) -> Position {
    Position {
        x: (screen.x - viewport.offset.x) / viewport.scale,
        y: (screen.y - viewport.offset.y) / viewport.scale,
    }
}

#[uniffi::export]
pub fn viewport_transformed(
    viewport: Viewport,
    focus_before: Position,
    focus_after: Position,
    zoom: f32,
) -> Viewport {
    let anchor = viewport_to_board(viewport, focus_before);
    let scale = (viewport.scale * zoom).clamp(MIN_SCALE, MAX_SCALE);
    Viewport {
        scale,
        offset: Position {
            x: focus_after.x - anchor.x * scale,
            y: focus_after.y - anchor.y * scale,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_stays_under_the_fingers_even_at_the_zoom_limit() {
        let before = Position { x: 40.0, y: 60.0 };
        let after = Position { x: 90.0, y: 20.0 };
        let start = Viewport {
            scale: 2.0,
            offset: Position { x: 7.0, y: -3.0 },
        };
        for zoom in [0.5, 1.5, 100.0] {
            let moved = viewport_transformed(start, before, after, zoom);
            let drift = viewport_to_board(start, before).distance(viewport_to_board(moved, after));
            assert!(drift < 0.001);
        }
    }
}
