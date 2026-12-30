use std::mem;
use std::sync::Arc;

use parking_lot::Mutex;

use crate::geometry::{Outline, Position, Segment};
use crate::pen::{MAX_RADIUS, Pen, Sample};

const ERASER_RADIUS: f32 = 10.0;

type Strokes = Vec<Arc<Stroke>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Tool {
    Pen,
    Eraser,
}

#[derive(Default, uniffi::Object)]
pub struct Board {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    strokes: Strokes,
    undo_stack: Vec<Strokes>,
    redo_stack: Vec<Strokes>,
    gesture: Option<Gesture>,
    next_stroke_id: u64,
}

struct Stroke {
    id: u64,
    first_sample: Sample,
    next_samples: Vec<Sample>,
}

enum Gesture {
    Drawing {
        pen: Pen,
        stroke: Stroke,
    },
    Erasing {
        strokes_before: Strokes,
        position: Position,
    },
}

#[uniffi::export]
impl Board {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn touch_down(&self, tool: Tool, sample: Sample) -> Vec<Outline> {
        self.state.lock().touch_down(tool, sample)
    }

    pub fn touch_move(&self, sample: Sample) -> Vec<Outline> {
        self.state.lock().touch_move(sample)
    }

    pub fn touch_up(&self) {
        self.state.lock().touch_up();
    }

    pub fn touch_cancel(&self) {
        self.state.lock().touch_cancel();
    }

    pub fn undo(&self) {
        let state = &mut *self.state.lock();
        travel(
            &mut state.strokes,
            &mut state.undo_stack,
            &mut state.redo_stack,
        );
    }

    pub fn redo(&self) {
        let state = &mut *self.state.lock();
        travel(
            &mut state.strokes,
            &mut state.redo_stack,
            &mut state.undo_stack,
        );
    }

    pub fn stroke_ids(&self) -> Vec<u64> {
        let state = self.state.lock();
        state.strokes.iter().map(|stroke| stroke.id).collect()
    }

    pub fn stroke_outlines(&self, id: u64) -> Vec<Outline> {
        let state = self.state.lock();
        let stroke = state.strokes.iter().find(|stroke| stroke.id == id);
        stroke.map_or_else(Vec::new, |stroke| stroke.outlines())
    }
}

impl State {
    fn touch_down(&mut self, tool: Tool, sample: Sample) -> Vec<Outline> {
        self.touch_cancel();
        match tool {
            Tool::Pen => {
                let (pen, outline) = Pen::press(sample);
                let stroke = Stroke {
                    id: self.next_stroke_id,
                    first_sample: sample,
                    next_samples: Vec::new(),
                };
                self.next_stroke_id += 1;
                self.gesture = Some(Gesture::Drawing { pen, stroke });
                vec![outline]
            }
            Tool::Eraser => {
                self.gesture = Some(Gesture::Erasing {
                    strokes_before: self.strokes.clone(),
                    position: sample.position,
                });
                self.touch_move(sample)
            }
        }
    }

    fn touch_move(&mut self, sample: Sample) -> Vec<Outline> {
        match &mut self.gesture {
            Some(Gesture::Drawing { pen, stroke }) => {
                stroke.next_samples.push(sample);
                pen.advance(sample)
            }
            Some(Gesture::Erasing { position, .. }) => {
                let start = mem::replace(position, sample.position);
                let eraser = Segment {
                    start,
                    end: sample.position,
                };
                self.strokes.retain(|stroke| !stroke.touches(eraser));
                Vec::new()
            }
            None => Vec::new(),
        }
    }

    fn touch_up(&mut self) {
        match self.gesture.take() {
            Some(Gesture::Drawing { stroke, .. }) => {
                let strokes_before = self.strokes.clone();
                self.strokes.push(Arc::new(stroke));
                self.record(strokes_before);
            }
            Some(Gesture::Erasing { strokes_before, .. })
                if strokes_before.len() != self.strokes.len() =>
            {
                self.record(strokes_before);
            }
            Some(Gesture::Erasing { .. }) | None => {}
        }
    }

    fn touch_cancel(&mut self) {
        if let Some(Gesture::Erasing { strokes_before, .. }) = self.gesture.take() {
            self.strokes = strokes_before;
        }
    }

    fn record(&mut self, strokes_before: Strokes) {
        self.undo_stack.push(strokes_before);
        self.redo_stack.clear();
    }
}

impl Stroke {
    fn outlines(&self) -> Vec<Outline> {
        let (mut pen, first_outline) = Pen::press(self.first_sample);
        let mut outlines = vec![first_outline];
        for sample in &self.next_samples {
            outlines.extend(pen.advance(*sample));
        }
        outlines.push(pen.lift());
        outlines
    }

    fn touches(&self, eraser: Segment) -> bool {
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
}

fn travel(current: &mut Strokes, from: &mut Vec<Strokes>, to: &mut Vec<Strokes>) {
    if let Some(target) = from.pop() {
        to.push(mem::replace(current, target));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn sample(x: f32, y: f32) -> Sample {
        Sample {
            position: Position { x, y },
            time: Duration::ZERO,
        }
    }

    fn drag(board: &Board, tool: Tool, from: Sample, to: Sample) -> Vec<Outline> {
        let mut outlines = board.touch_down(tool, from);
        outlines.extend(board.touch_move(to));
        board.touch_up();
        outlines
    }

    fn board_with_two_vertical_strokes() -> Board {
        let board = Board::new();
        drag(&board, Tool::Pen, sample(100.0, 0.0), sample(100.0, 100.0));
        drag(&board, Tool::Pen, sample(200.0, 0.0), sample(200.0, 100.0));
        board
    }

    #[test]
    fn saved_stroke_matches_what_was_shown_while_drawing() {
        let board = Board::new();
        let live = drag(&board, Tool::Pen, sample(0.0, 0.0), sample(50.0, 80.0));
        assert!(board.stroke_outlines(0).starts_with(&live));
    }

    #[test]
    fn fast_eraser_drag_removes_strokes_between_samples_in_one_undo_step() {
        let board = board_with_two_vertical_strokes();
        drag(&board, Tool::Eraser, sample(0.0, 50.0), sample(300.0, 50.0));
        assert_eq!(board.stroke_ids().len(), 0);
        board.undo();
        assert_eq!(board.stroke_ids(), [0, 1]);
        board.redo();
        assert_eq!(board.stroke_ids().len(), 0);
    }

    #[test]
    fn cancelled_gestures_change_nothing() {
        let board = board_with_two_vertical_strokes();
        for tool in [Tool::Pen, Tool::Eraser] {
            board.touch_down(tool, sample(100.0, 50.0));
            board.touch_cancel();
            assert_eq!(board.stroke_ids(), [0, 1]);
        }
        board.undo();
        assert_eq!(board.stroke_ids(), [0]);
    }

    #[test]
    fn erasing_nothing_keeps_redo_available() {
        let board = board_with_two_vertical_strokes();
        board.undo();
        drag(
            &board,
            Tool::Eraser,
            sample(500.0, 0.0),
            sample(500.0, 10.0),
        );
        board.redo();
        assert_eq!(board.stroke_ids(), [0, 1]);
    }

    #[test]
    fn drawing_after_undo_discards_redo() {
        let board = board_with_two_vertical_strokes();
        board.undo();
        drag(&board, Tool::Pen, sample(0.0, 0.0), sample(10.0, 0.0));
        board.redo();
        assert_eq!(board.stroke_ids(), [0, 2]);
    }
}
