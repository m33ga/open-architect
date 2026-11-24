//! Typed parsers and writers for the encoded strings EA stores in columns.
//!
//! Every codec reproduces its input byte for byte when the value is not
//! changed, and keeps unknown keys in their original order (FR-REPO-144).

mod blocks;
mod color;
mod diagram;
mod kv;

pub use blocks::{
    CustomProperties, CustomProperty, RunState, RunStateVar, Stereotype, StereotypeList,
};
pub use color::Colorref;
pub use diagram::{
    Appearance, DiagramPoint, DiagramRect, Edge, LabelBox, LabelSlot, LineStyle, LinkGeometry,
    LinkPath, LinkStyle, ObjectStyle,
};
pub use kv::KvList;
