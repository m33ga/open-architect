//! Connector routing and label placement.
//!
//! Decision D-08: routing for every line style is implemented in Rust on
//! plain geometry, so it can be tested without a repository. A connector is
//! routed between two [`Outline`](oa_geom::Outline)s with one of the ten
//! [`LineStyle`]s of FR-VIS-220; the result is a [`Route`] whose ends lie on
//! the visible outlines (FR-VIS-268). [`place_label`] positions the eight
//! connector labels ([`LabelSlot`]) at their default offsets.
//!
//! [`layered`] is the automatic layered layout of the classic Layout Diagram
//! and Digraph commands (FR-DGM-626, FR-DGM-637, FR-DGM-638): it places
//! nodes of given sizes in layers without overlaps and returns bend points
//! for edges that span several layers.
//!
//! Layering: depends only on `oa-geom` (layer 2, below the renderer).

mod decor;
mod labels;
mod layered;
mod route;
mod sequence;
mod style;

pub use decor::{JUMP_RADIUS, interrupt_zigzag, jump_path};
pub use labels::{
    END_ALONG, END_GAP, END_GAP_VERTICAL, LabelSlot, MIDDLE_GAP, middle_anchor, place_label,
    place_label_clear, place_lines,
};
pub use layered::{
    CycleRemoval, EdgeRank, LayeredOptions, Layering, LayoutDirection, LayoutEdge, LayoutNode,
    LayoutResult, layered,
};
pub use route::{EndSide, ROUNDED_RADIUS, Route, RouteRequest, route};
pub use sequence::{
    Activation, ActivationFlags, MessageEnd, MessageSort, SequenceLayout, SequenceLifeline,
    SequenceMessage, SequenceOptions, layout_sequence,
};
pub use style::LineStyle;
