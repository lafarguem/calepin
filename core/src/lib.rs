mod board;
mod geometry;
mod markdown;
mod note;
mod notebook;
mod pen;
mod storage;
mod stroke;
mod stroke_storage;
mod viewport;

pub use board::{Board, Tool};
pub use geometry::{Outline, Position};
pub use markdown::{MarkdownSpan, MarkdownStyle, markdown_spans};
pub use note::Note;
pub use notebook::{Notebook, Page, PageKind};
pub use pen::Sample;
pub use storage::StorageError;
pub use viewport::{Viewport, viewport_identity, viewport_to_board, viewport_transformed};

uniffi::setup_scaffolding!();
