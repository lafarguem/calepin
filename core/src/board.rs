use std::collections::BTreeSet;
use std::mem;

use loro::LoroDoc;
use parking_lot::Mutex;

use crate::geometry::{Outline, Position, Segment};
use crate::line_drawing::{Polyline, picture};
use crate::pen::{Pen, Sample};
use crate::storage::{Database, StorageError};
use crate::stroke::{Bounds, Stroke, Strokes};
use crate::stroke_storage::StrokeStorage;
use crate::text_layout::{Anchor, LaidOutText, TextLayout};

const SELECTION_MARGIN: f32 = 12.0;
const TAP_RADIUS: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Tool {
    Pen,
    Eraser,
    Select,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StrokePlacement {
    pub id: String,
    pub position: Position,
}

#[derive(uniffi::Object)]
pub struct Board {
    state: Mutex<State>,
}

struct State {
    storage: StrokeStorage,
    strokes: Strokes,
    gesture: Option<Gesture>,
    selected_ids: BTreeSet<String>,
    text: Option<LaidOutText>,
    layout_after_gesture: Option<TextLayout>,
    must_refresh_after_gesture: bool,
}

enum Gesture {
    Drawing { pen: Pen, stroke: Stroke },
    Erasing { erased: Strokes, position: Position },
    Looping { line: Vec<Position> },
    Moving { start: Position, position: Position },
}

impl Board {
    pub fn open(database: Database, id: &str) -> Result<Self, StorageError> {
        let storage = StrokeStorage::open(database, id)?;
        let state = State {
            strokes: storage.strokes()?,
            storage,
            gesture: None,
            selected_ids: BTreeSet::new(),
            text: None,
            layout_after_gesture: None,
            must_refresh_after_gesture: false,
        };
        Ok(Self {
            state: Mutex::new(state),
        })
    }

    pub fn open_over_text(
        database: Database,
        id: &str,
        text: LoroDoc,
    ) -> Result<Self, StorageError> {
        let board = Self::open(database, id)?;
        board.state.lock().text = Some(LaidOutText::new(text));
        Ok(board)
    }

    pub fn adopt_strokes(&self, other: &Self, by: Position) -> Result<(), StorageError> {
        let mut state = self.state.lock();
        for mut stroke in other.saved_strokes()? {
            stroke.move_by(by);
            let id = state.storage.add(&stroke)?;
            state.strokes.insert(id, stroke);
        }
        state.storage.save_outside_undo()
    }

    pub fn saved_strokes(&self) -> Result<Vec<Stroke>, StorageError> {
        Ok(self.state.lock().storage.strokes()?.into_values().collect())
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

    pub fn touch_cancel(&self) -> Result<(), StorageError> {
        let mut state = self.state.lock();
        state.touch_cancel();
        state.catch_up_after_gesture()
    }

    pub fn refresh(&self) -> Result<(), StorageError> {
        let mut state = self.state.lock();
        state.must_refresh_after_gesture = true;
        state.catch_up_after_gesture()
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

    pub fn bottom(&self) -> f32 {
        Bounds::around(self.state.lock().strokes.values()).map_or(0.0, |drawn| drawn.max.y)
    }

    pub fn lay_out_text(&self, layout: TextLayout) -> Result<(), StorageError> {
        self.state.lock().lay_out_text(layout)
    }

    pub fn clear_selection(&self) {
        self.state.lock().selected_ids.clear();
    }

    pub fn can_grab_selection(&self, position: Position) -> bool {
        self.state.lock().can_grab_selection(position)
    }

    pub fn selection_line(&self) -> Vec<Position> {
        let state = self.state.lock();
        match &state.gesture {
            Some(Gesture::Looping { line }) => line.clone(),
            _ => state
                .selection_bounds()
                .map_or_else(Vec::new, Bounds::closed_line),
        }
    }

    pub fn stroke_placements(&self) -> Vec<StrokePlacement> {
        let state = self.state.lock();
        let placed = state.strokes.iter().map(|(id, stroke)| StrokePlacement {
            id: id.clone(),
            position: stroke.first_sample.position,
        });
        placed.collect()
    }

    pub fn stroke_outlines_from_its_start(&self, id: &str) -> Vec<Outline> {
        let state = self.state.lock();
        let Some(stroke) = state.strokes.get(id) else {
            return Vec::new();
        };
        let start = stroke.first_sample.position;
        let mut outlines = stroke.outlines();
        for vertex in outlines.iter_mut().flat_map(|o| &mut o.vertices) {
            *vertex = vertex.offset_from(start);
        }
        outlines
    }
}

impl State {
    fn touch_down(&mut self, tool: Tool, sample: Sample) -> Vec<Outline> {
        self.touch_cancel();
        let position = sample.position;
        let is_grabbing = tool == Tool::Select && self.can_grab_selection(position);
        if !is_grabbing {
            self.selected_ids.clear();
        }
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
                    position,
                });
                self.touch_move(sample)
            }
            Tool::Select => {
                self.gesture = Some(if is_grabbing {
                    Gesture::Moving {
                        start: position,
                        position,
                    }
                } else {
                    Gesture::Looping {
                        line: vec![position],
                    }
                });
                Vec::new()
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
            Some(Gesture::Looping { line }) => {
                line.push(sample.position);
                Vec::new()
            }
            Some(Gesture::Moving { position, .. }) => {
                let by = sample.position.offset_from(*position);
                *position = sample.position;
                self.move_selected(by);
                Vec::new()
            }
            None => Vec::new(),
        }
    }

    fn touch_up(&mut self) -> Result<(), StorageError> {
        match self.gesture.take() {
            Some(Gesture::Drawing { stroke, .. }) => {
                self.add(stroke)?;
            }
            Some(Gesture::Erasing { erased, .. }) => self.storage.remove(erased.keys())?,
            Some(Gesture::Looping { line }) => self.select(&line),
            Some(Gesture::Moving { start, position }) if position != start => {
                self.save_moved_selection(position.offset_from(start))?;
            }
            Some(Gesture::Moving { .. }) | None => {}
        }
        self.storage.save()?;
        self.catch_up_after_gesture()
    }

    fn add(&mut self, mut stroke: Stroke) -> Result<(), StorageError> {
        let shown = stroke.clone();
        let anchor = self.anchor_for(&stroke);
        if let Some(text) = &self.text {
            let transform = text.transform(anchor.as_ref());
            stroke.transform(|position| transform.saved(position));
        }
        let id = self.storage.add(&stroke)?;
        if let Some(anchor) = anchor {
            self.storage.set_anchor(&id, &anchor)?;
        }
        self.strokes.insert(id, shown);
        Ok(())
    }

    fn anchor_for(&self, stroke: &Stroke) -> Option<Anchor> {
        let bounds = Bounds::around(std::iter::once(stroke))?;
        let drawn_over = self.strokes.iter().rev().find(|(_, other)| {
            Bounds::around(std::iter::once(*other)).is_some_and(|other| other.touches(bounds))
        });
        let shared = drawn_over.and_then(|(id, _)| self.storage.anchor(id));
        shared.or_else(|| self.text.as_ref()?.anchor(bounds))
    }

    fn save_moved_selection(&mut self, by: Position) -> Result<(), StorageError> {
        let Some(text) = &self.text else {
            for id in &self.selected_ids {
                self.storage.move_by(id, by)?;
            }
            return Ok(());
        };
        let selected = self
            .selected_ids
            .iter()
            .filter_map(|id| Some((id, self.strokes.get(id)?)));
        let bounds = Bounds::around(selected.clone().map(|(_, stroke)| stroke));
        let anchor = bounds.and_then(|bounds| text.anchor(bounds));
        for (id, stroke) in selected {
            let end = stroke.first_sample.position;
            let before = self.storage.anchor(id);
            let mut after = anchor.clone();
            if let (Some(after), Some(before)) = (&mut after, &before) {
                after.drawn_width = before.drawn_width;
            }
            let saved_start = text.transform(before.as_ref()).saved(end.offset_from(by));
            let saved_end = text.transform(after.as_ref()).saved(end);
            self.storage
                .move_by(id, saved_end.offset_from(saved_start))?;
            if let Some(after) = after {
                self.storage.set_anchor(id, &after)?;
            }
        }
        Ok(())
    }

    fn lay_out_text(&mut self, layout: TextLayout) -> Result<(), StorageError> {
        self.layout_after_gesture = Some(layout);
        self.catch_up_after_gesture()
    }

    fn catch_up_after_gesture(&mut self) -> Result<(), StorageError> {
        if self.gesture.is_some() {
            return Ok(());
        }
        let layout = self.layout_after_gesture.take();
        if !self.must_refresh_after_gesture && layout.is_none() {
            return Ok(());
        }
        if mem::take(&mut self.must_refresh_after_gesture) {
            self.storage.refresh()?;
        }
        if let (Some(text), Some(layout)) = (&mut self.text, layout) {
            text.lay_out(layout);
            self.anchor_loose_ink()?;
        }
        self.show_saved_strokes()
    }

    fn anchor_loose_ink(&mut self) -> Result<(), StorageError> {
        let mut loose = self.storage.strokes()?;
        loose.retain(|id, _| self.storage.anchor(id).is_none());
        for (bounds, ids) in drawings(&loose) {
            let anchor = self.text.as_ref().and_then(|text| text.anchor(bounds));
            if let Some(anchor) = anchor {
                for id in ids {
                    self.storage.set_anchor(&id, &anchor)?;
                }
            }
        }
        self.storage.save_outside_undo()
    }

    fn show_saved_strokes(&mut self) -> Result<(), StorageError> {
        self.strokes = self.storage.strokes()?;
        if let Some(text) = &self.text {
            for (id, stroke) in &mut self.strokes {
                let anchor = self.storage.anchor(id);
                let transform = text.transform(anchor.as_ref());
                stroke.transform(|position| transform.shown(position));
            }
        }
        Ok(())
    }

    fn touch_cancel(&mut self) {
        match self.gesture.take() {
            Some(Gesture::Erasing { mut erased, .. }) => self.strokes.append(&mut erased),
            Some(Gesture::Moving { start, position }) => {
                self.move_selected(start.offset_from(position));
            }
            Some(Gesture::Drawing { .. } | Gesture::Looping { .. }) | None => {}
        }
    }

    fn select(&mut self, line: &[Position]) {
        let Some(&start) = line.first() else {
            return;
        };
        let is_tap = line
            .iter()
            .all(|position| position.distance(start) < TAP_RADIUS);
        self.selected_ids = if is_tap {
            let dot = Segment { start, end: start };
            let mut newest_first = self.strokes.iter().rev();
            let found = newest_first.find(|(_, stroke)| stroke.touches(dot));
            found.map(|(id, _)| id.clone()).into_iter().collect()
        } else {
            let strokes = self.strokes.iter();
            let inside = strokes.filter(|(_, stroke)| stroke.is_mostly_inside(line));
            inside.map(|(id, _)| id.clone()).collect()
        };
    }

    fn selection_bounds(&self) -> Option<Bounds> {
        let selected = self
            .selected_ids
            .iter()
            .filter_map(|id| self.strokes.get(id));
        Bounds::around(selected).map(|bounds| bounds.expanded(SELECTION_MARGIN))
    }

    fn can_grab_selection(&self, position: Position) -> bool {
        self.selection_bounds()
            .is_some_and(|bounds| bounds.expanded(SELECTION_MARGIN).contains(position))
    }

    fn move_selected(&mut self, by: Position) {
        for id in &self.selected_ids {
            if let Some(stroke) = self.strokes.get_mut(id) {
                stroke.move_by(by);
            }
        }
    }

    fn travel(
        &mut self,
        step: fn(&mut StrokeStorage) -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        self.touch_cancel();
        step(&mut self.storage)?;
        self.show_saved_strokes()?;
        self.storage.save()
    }
}

fn drawings(strokes: &Strokes) -> Vec<(Bounds, Vec<String>)> {
    let mut drawings: Vec<(Bounds, Vec<String>)> = Vec::new();
    for (id, stroke) in strokes {
        let Some(mut bounds) = Bounds::around(std::iter::once(stroke)) else {
            continue;
        };
        let mut ids = vec![id.clone()];
        while let Some(index) = drawings.iter().position(|(other, _)| other.touches(bounds)) {
            let (other, other_ids) = drawings.swap_remove(index);
            bounds = bounds.union(other);
            ids.extend(other_ids);
        }
        drawings.push((bounds, ids));
    }
    drawings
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
            let strokes = self.board.stroke_placements().into_iter();
            strokes
                .map(|stroke| {
                    let mut outlines = self.board.stroke_outlines_from_its_start(&stroke.id);
                    for vertex in outlines.iter_mut().flat_map(|o| &mut o.vertices) {
                        *vertex = vertex.moved(stroke.position);
                    }
                    outlines
                })
                .collect()
        }

        fn ids(&self) -> Vec<String> {
            let strokes = self.board.stroke_placements().into_iter();
            strokes.map(|stroke| stroke.id).collect()
        }

        fn starts(&self) -> Vec<(f32, f32)> {
            let strokes = self.board.stroke_placements().into_iter();
            strokes
                .map(|stroke| (stroke.position.x, stroke.position.y))
                .collect()
        }

        fn select_around(&self, left: f32, right: f32) {
            self.board.touch_down(Tool::Select, sample(left, -20.0));
            for (x, y) in [(right, -20.0), (right, 120.0), (left, 120.0)] {
                self.board.touch_move(sample(x, y));
            }
            self.board.touch_up().unwrap();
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
        let ids = whiteboard.ids();
        whiteboard.board.undo().unwrap();
        let whiteboard = whiteboard.reopened();
        assert_eq!(whiteboard.ids(), ids[..1]);
        whiteboard.drag(Tool::Eraser, sample(90.0, 50.0), sample(110.0, 50.0));
        whiteboard.board.undo().unwrap();
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.reopened().ids().len(), 0);
    }

    #[test]
    fn fast_eraser_drag_removes_strokes_between_samples_in_one_undo_step() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let ids = whiteboard.ids();
        whiteboard.drag(Tool::Eraser, sample(0.0, 50.0), sample(300.0, 50.0));
        assert_eq!(whiteboard.ids().len(), 0);
        whiteboard.board.undo().unwrap();
        assert_eq!(whiteboard.ids(), ids);
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.ids().len(), 0);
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
        let ids = whiteboard.ids();
        let starts = whiteboard.starts();
        whiteboard.select_around(50.0, 250.0);
        for tool in [Tool::Select, Tool::Pen, Tool::Eraser] {
            whiteboard.board.touch_down(tool, sample(100.0, 50.0));
            whiteboard.board.touch_move(sample(100.0, 90.0));
            whiteboard.board.touch_cancel().unwrap();
            assert_eq!(whiteboard.ids(), ids);
            assert_eq!(whiteboard.starts(), starts);
        }
        whiteboard.board.undo().unwrap();
        assert_eq!(whiteboard.ids(), ids[..1]);
    }

    #[test]
    fn erasing_nothing_keeps_redo_available() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let ids = whiteboard.ids();
        whiteboard.board.undo().unwrap();
        whiteboard.drag(Tool::Eraser, sample(500.0, 0.0), sample(500.0, 10.0));
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.ids(), ids);
    }

    #[test]
    fn drawing_after_undo_discards_redo() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        whiteboard.board.undo().unwrap();
        whiteboard.drag(Tool::Pen, sample(0.0, 0.0), sample(10.0, 0.0));
        let ids = whiteboard.ids();
        whiteboard.board.redo().unwrap();
        assert_eq!(whiteboard.ids(), ids);
    }

    #[test]
    fn selected_ink_moves_as_one_undo_step_and_stays_there() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        whiteboard.select_around(50.0, 150.0);
        whiteboard.drag(Tool::Select, sample(100.0, 50.0), sample(130.0, 90.0));
        assert_eq!(whiteboard.starts(), [(130.0, 40.0), (200.0, 0.0)]);
        whiteboard.drag(Tool::Select, sample(130.0, 90.0), sample(135.0, 90.0));
        whiteboard.board.undo().unwrap();
        assert_eq!(whiteboard.starts(), [(130.0, 40.0), (200.0, 0.0)]);
        whiteboard.board.undo().unwrap();
        assert_eq!(whiteboard.starts(), [(100.0, 0.0), (200.0, 0.0)]);
        whiteboard.board.redo().unwrap();
        assert_eq!(
            whiteboard.reopened().starts(),
            [(130.0, 40.0), (200.0, 0.0)]
        );
    }

    #[test]
    fn tapping_selects_one_stroke_and_tapping_elsewhere_lets_go() {
        let whiteboard = Whiteboard::with_two_vertical_strokes();
        let tap = |x| whiteboard.drag(Tool::Select, sample(x, 50.0), sample(x + 1.0, 50.0));
        tap(203.0);
        let corner = Position { x: 188.0, y: -12.0 };
        assert_eq!(whiteboard.board.selection_line()[0], corner);
        assert!(whiteboard.board.can_grab_selection(corner));
        tap(400.0);
        assert_eq!(whiteboard.board.selection_line(), []);
        assert!(!whiteboard.board.can_grab_selection(corner));
        whiteboard.drag(Tool::Select, sample(200.0, 50.0), sample(250.0, 50.0));
        assert_eq!(whiteboard.starts(), [(100.0, 0.0), (200.0, 0.0)]);
    }
}
