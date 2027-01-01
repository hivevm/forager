//! The text of labels (REN-label-glyphs-from-skrifa): a label's sizes, the fonts of its font list
//! in the order MapServer tries them, its glyphs read with skrifa, laid out and drawn as MapServer
//! lays out and draws Latin lines, where a label stands about its point, and which labels the label
//! cache draws. It does no I/O: the engine loads the font files and hands their bytes here. It is
//! the one crate that depends on skrifa.

// The crate's own clippy.toml adds bans to Q-2's; its header says which.
#![warn(clippy::disallowed_types, clippy::disallowed_methods)]
// C's `(int)` cast is `forager_style_ir::c::int_cast`, never `as` (IR-style-ir-holds-c-ports).
#![deny(clippy::cast_possible_truncation)]

mod cache;
mod font;
mod layout;
mod place;
mod size;

pub use crate::cache::{
    MAX_LABELS, MAX_PRIORITY, Member, Members, cached_marker_box, draw_label_cache, marker_offset,
    walk_label_cache,
};
pub use crate::font::{Attempt, Font, Unusable, attempts};
pub use crate::layout::{
    Align, Drawn, Glyphs, Layout, LineError, MarkerGlyph, TextPath, lines, marker_glyph,
};
pub use crate::place::{
    AUTO_POSITIONS, Anchor, Bounds, Offsets, Placement, PointLabel, Position, TextBox,
    label_poly_at, marker_bounds, member_box, metrics, place, placed_at,
};
pub use crate::size::{glyph_size, pixel_size};
