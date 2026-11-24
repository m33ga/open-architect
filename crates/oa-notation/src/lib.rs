//! Metamodel registry of Open Architect.
//!
//! Decision D-07: notation is data, not code. This crate holds:
//!
//! - the visual profiles VP-A to VP-D of SRS chapter 5 as data
//!   ([`VisualProfile`], [`ProfileId`]), with VP-D as the provisional
//!   default (FR-VIS-094);
//! - the registry of element and connector types with default and minimum
//!   sizes ([`NotationRegistry`], [`ElementTypeDef`], [`ConnectorTypeDef`]);
//! - native shapes registered under one interface ([`NativeShape`]) that
//!   draw an element's content ([`ElementContent`]) into drawing operations
//!   ([`DrawOp`]) and compute the size that fits the content (autosize);
//! - connector notation: line patterns and end markers ([`marker_ops`]).
//!
//! Shapes measure text with `oa-text`, so the sizes they compute are the
//! sizes the renderer draws.
//!
//! Layering: depends only on `oa-text` and `oa-geom`.

#![allow(
    clippy::many_single_char_names,
    reason = "geometry code names edges and points l, t, r, b, x, y, p"
)]

mod color;
mod connectors;
mod content;
mod kinds;
mod paint;
mod profile;
mod registry;
mod shapes;

pub use color::{Color, ParseColorError};
pub use connectors::{
    ConnectorOptions, ConnectorTypeDef, Direction, EndMarker, LinePattern, Navigability, marker_ops,
};
pub use content::{
    Compartment, CompartmentKind, ElementContent, Feature, ShapeOptions, Visibility,
};
pub use kinds::{ConnectorKind, ElementFamily, ElementKind};
pub use paint::{DrawOp, GradientStop, LineCap, LineJoin, Paint, Stroke};
pub use profile::{
    FamilyFill, FrameStyle, Gradient, GradientDirection, ProfileId, Shadow, VisualProfile,
};
pub use registry::{
    ElementTypeDef, INTERFACE_CIRCLE_SHAPE, INTERFACE_CIRCLE_SIZE, NotationRegistry,
};
pub use shapes::{Appearance, ElementStyle, NativeShape, ShapeContext};
