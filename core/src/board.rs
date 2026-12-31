use std::mem;

use parking_lot::Mutex;

use crate::geometry::{Outline, Position, Segment};
use crate::line_drawing::{Polyline, picture};
use crate::pen::{MAX_RADIUS, Pen, Sample};
use crate::storage::{Database, StorageError};
use crate::stroke::{Bounds, Stroke, Strokes};
use crate::stroke_storage::StrokeStorage;
use crate::viewport::{Viewport, viewport_identity};

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Tool {
    Pen,
    Eraser,
}

const MIN_SKETCH_HEIGHT: f32 = 140.0;
const SPACE_BELOW_SKETCH: f32 = 50.0;

#[derive(uniffi::Object)]
pub struct Board {
    state: Mutex<State>,
}

struct State {
    storage: StrokeStorage,
    strokes: Strokes,
    gesture: Option<Gesture>,
}

enum Gesture {
    Drawing { pen: Pen, stroke: Stroke },
    Erasing { erased: Strokes, position: Position },
}

impl Board {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let storage = StrokeStorage::open(database, id)?;
        let state = State {
            strokes: storage.strokes()?,
            storage,
            gesture: None,
        };
        Ok(Self {
            state: Mutex::new(state),
        })
    }
}

#[uniffi::export]
impl Board {
    pub fn touch_down(&self, tool: Tool, sample: Sample) -> Vec<Outline> {
        self.state.lock().touch_down(tool, sample)
    }

    pub fn touch_move(&self, sample: Sample) -> Vec<Outline> {
        self.state.lock().touch_move(sample)
    }

    pub fn touch_up(&self) -> Result<(), StorageError> {
        self.state.lock().touch_up()
    }

    pub fn touch_cancel(&self) {
        self.state.lock().touch_cancel();
    }

    pub fn undo(&self) -> Result<(), StorageError> {
        self.state.lock().travel(StrokeStorage::undo)
    }

    pub fn redo(&self) -> Result<(), StorageError> {
        self.state.lock().travel(StrokeStorage::redo)
    }

    pub fn picture(&self, width: f32, height: f32) -> Vec<Polyline> {
        picture(self.state.lock().strokes.values(), width, height)
    }

    pub fn is_empty(&self) -> bool {
        self.state.lock().strokes.is_empty()
    }

    pub fn sketch_viewport(&self, width: f32) -> Viewport {
        let drawn = Bounds::around(self.state.lock().strokes.values());
        let mut viewport = viewport_identity();
        if let Some(Bounds { max, .. }) = drawn {
            viewport.scale = (width / (max.x + MAX_RADIUS)).min(1.0);
        }
        viewport
    }

    pub fn sketch_height(&self, viewport: Viewport, min_height: f32) -> f32 {
        let state = self.state.lock();
        let being_drawn = match &state.gesture {
            Some(Gesture::Drawing { stroke, .. }) => Some(stroke),
            Some(Gesture::Erasing { .. }) | None => None,
        };
        let drawn = Bounds::around(state.strokes.values().chain(being_drawn));
        let needed = drawn.map_or(0.0, |drawn| {
            drawn.max.y * viewport.scale + SPACE_BELOW_SKETCH
        });
        needed.max(MIN_SKETCH_HEIGHT).max(min_height)
    }

    pub fn stroke_ids(&self) -> Vec<String> {
        self.state.lock().strokes.keys().cloned().collect()
    }

    pub fn stroke_outlines(&self, id: &str) -> Vec<Outline> {
        let state = self.state.lock();
        state
            .strokes
            .get(id)
            .map_or_else(Vec::new, Stroke::outlines)
    }
}

impl State {
    fn touch_down(&mut self, tool: Tool, sample: Sample) -> Vec<Outline> {
        self.touch_cancel();
        match tool {
            Tool::Pen => {
                let (pen, outline) = Pen::press(sample);
                let stroke = Stroke {
                    first_sample: sample,
                    next_samples: Vec::new(),
                };
                self.gesture = Some(Gesture::Drawing { pen, stroke });
                vec![outline]
            }
            Tool::Eraser => {
                self.gesture = Some(Gesture::Erasing {
                    erased: Strokes::new(),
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
            Some(Gesture::Erasing { erased, position }) => {
                let start = mem::replace(position, sample.position);
                let eraser = Segment {
                    start,
                    end: sample.position,
                };
                erased.extend(
                    self.strokes
                        .extract_if(.., |_, stroke| stroke.touches(eraser)),
                );
                Vec::new()
            }
            None => Vec::new(),
        }
    }

    fn touch_up(&mut self) -> Result<(), StorageError> {
        match self.gesture.take() {
            Some(Gesture::Drawing { stroke, .. }) => {
                let id = self.storage.add(&stroke)?;
                self.strokes.insert(id, stroke);
            }
            Some(Gesture::Erasing { erased, .. }) => self.storage.remove(erased.keys())?,
            None => {}
        }
        self.storage.save()
    }

    fn touch_cancel(&mut self) {
        if let Some(Gesture::Erasing { mut erased, .. }) = self.gesture.take() {
            self.strokes.append(&mut erased);
        }
    }

    fn travel(
        &mut self,
        step: fn(&mut StrokeStorage) -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        self.touch_cancel();
        step(&mut self.storage)?;
        self.strokes = self.storage.strokes()?;
        self.storage.save()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tempfile::TempDir;

    use super::*;
    use crate::storage::open_database;

    struct Whiteboard {
        folder: TempDir,
        board: Board,
    }

    impl Whiteboard {
        fn new() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let board = open(&folder);
            Self { folder, board }
        }

        fn with_two_vertical_strokes() -> Self {
            let whiteboard = Self::new();
            whiteboard.drag(Tool::Pen, sample(100.0, 0.0), sample(100.0, 100.0));
            whiteboard.drag(Tool::Pen, sample(200.0, 0.0), sample(200.0, 100.0));
            whiteboard
        }

        fn drag(&self, tool: Tool, from: Sample, to: Sample) -> Vec<Outline> {
            let mut outlines = self.board.touch_down(tool, from);
            outlines.extend(self.board.touch_move(to));
            self.board.touch_up().unwrap();
            outlines
        }

        fn reopened(self) -> Self {
            let Self { folder, board } = self;
            drop(board);
            let board = open(&folder);
            Self { folder, board }
        }

        fn drawing(&self) -> Vec<Vec<Outline>> {
            let ids = self.board.stroke_ids();
            ids.iter()
                .map(|id| self.board.stroke_outlines(id))
                .collect()
        }
    }

    fn open(folder: &TempDir) -> Board {
        Board::open(open_database(folder.path()).unwrap(), "board").unwrap()
    }

    fn sample(x: f32, y: f32) -> Sample {
        Sample {
            position: Position { x, y },
            time: Duration::ZERO,
        }
    }

    #[test]
    fn finished_stroke_matches_what_was_shown_while_drawing() {
        let whiteboard = Whiteboard::new();
        let live = whiteboard.drag(Tool::Pen, sample(0.0, 0.0), sample(50.0, 80.0));
        assert!(whiteboard.drawing()[0].starts_with(&live));
    }

    #[test]
    fn reopening_shows_the_same_drawing() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let slow_end = Sample {
            time: Duration::from_millis(700),
            ..sample(80.0, 90.0)
        };
        whiteboard.drag(Tool::Pen, sample(0.0, 0.0), slow_end);
        whiteboard.drag(Tool::Eraser, sample(90.0, 50.0), sample(110.0, 50.0));
        let before = whiteboard.drawing();
        assert_eq!(before.len(), 2);
        assert_eq!(whiteboard.reopened().drawing(), before);
    }

    #[test]
    fn undo_and_redo_are_kept_after_reopening() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let ids = whiteboard.board.stroke_ids();
        whiteboard.board.undo().unwrap();
        let whiteboard = whiteboard.reopened();
        assert_eq!(whiteboard.board.stroke_ids(), ids[..1]);
        whiteboard.drag(Tool::Eraser, sample(90.0, 50.0), sample(110.0, 50.0));
        whiteboard.board.undo().unwrap();
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.reopened().board.stroke_ids().len(), 0);
    }

    #[test]
    fn fast_eraser_drag_removes_strokes_between_samples_in_one_undo_step() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let ids = whiteboard.board.stroke_ids();
        whiteboard.drag(Tool::Eraser, sample(0.0, 50.0), sample(300.0, 50.0));
        assert_eq!(whiteboard.board.stroke_ids().len(), 0);
        whiteboard.board.undo().unwrap();
        assert_eq!(whiteboard.board.stroke_ids(), ids);
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.board.stroke_ids().len(), 0);
    }

    #[test]
    fn picture_shows_the_whole_drawing_centred_and_never_enlarged() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let corners = |width, height| {
            let lines = whiteboard.board.picture(width, height);
            let positions = |line: &Polyline| {
                let first = line.positions[0];
                let last = line.positions[line.positions.len() - 1];
                [(first.x, first.y), (last.x, last.y)]
            };
            [positions(&lines[0]), positions(&lines[1])]
        };
        assert_eq!(
            corners(20.0, 10.0),
            [[(5.0, 0.0), (5.0, 10.0)], [(15.0, 0.0), (15.0, 10.0)]]
        );
        assert_eq!(
            corners(300.0, 300.0),
            [
                [(100.0, 100.0), (100.0, 200.0)],
                [(200.0, 100.0), (200.0, 200.0)]
            ]
        );
    }

    #[test]
    fn picture_of_a_single_dot_is_visible() {
        let whiteboard = Whiteboard::new();
        whiteboard.board.touch_down(Tool::Pen, sample(5.0, 5.0));
        whiteboard.board.touch_up().unwrap();
        let center = Position { x: 20.0, y: 10.0 };
        assert_eq!(
            whiteboard.board.picture(40.0, 20.0)[0].positions,
            [center, center]
        );
    }

    #[test]
    fn cancelled_gestures_change_nothing() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let ids = whiteboard.board.stroke_ids();
        for tool in [Tool::Pen, Tool::Eraser] {
            whiteboard.board.touch_down(tool, sample(100.0, 50.0));
            whiteboard.board.touch_cancel();
            assert_eq!(whiteboard.board.stroke_ids(), ids);
        }
        whiteboard.board.undo().unwrap();
        assert_eq!(whiteboard.board.stroke_ids(), ids[..1]);
    }

    #[test]
    fn erasing_nothing_keeps_redo_available() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let ids = whiteboard.board.stroke_ids();
        whiteboard.board.undo().unwrap();
        whiteboard.drag(Tool::Eraser, sample(500.0, 0.0), sample(500.0, 10.0));
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.board.stroke_ids(), ids);
    }

    #[test]
    fn drawing_after_undo_discards_redo() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        whiteboard.board.undo().unwrap();
        whiteboard.drag(Tool::Pen, sample(0.0, 0.0), sample(10.0, 0.0));
        let ids = whiteboard.board.stroke_ids();
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.board.stroke_ids(), ids);
    }
}
