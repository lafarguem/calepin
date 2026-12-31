mod board;
mod geometry;
mod index;
mod item_list;
mod line_drawing;
mod links;
mod markdown;
mod note;
mod notebook;
mod palette;
mod pen;
mod search;
mod sketch;
mod storage;
mod stroke;
mod stroke_storage;
mod text_position;
mod viewport;

pub use board::{Board, Tool};
pub use geometry::{Outline, Position};
pub use index::ItemKind;
pub use item_list::{Destination, Item, ListDirection, Row, RowLists};
pub use line_drawing::{ControlIcon, Polyline, icon_lines_on_24_unit_grid};
pub use links::{LinkDraft, link_draft, link_to_page_named};
pub use markdown::{LinkedPage, MarkdownSpan, MarkdownStyle};
pub use note::Note;
pub use notebook::Notebook;
pub use palette::{Palette, palette_rgb};
pub use pen::Sample;
pub use search::{Search, SearchResult};
pub use sketch::{
    SketchInsertion, SketchLine, caret_beside_sketch, new_sketch_insertion,
    sketch_chosen_by_deletion, sketch_line,
};
pub use storage::StorageError;
pub use viewport::{Viewport, viewport_identity, viewport_to_board, viewport_transformed};

uniffi::setup_scaffolding!();
