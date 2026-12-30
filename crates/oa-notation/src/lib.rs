//! Metamodel registry of Open Architect.
//!
//! Decision D-07: notation is data, not code. This crate holds:
//!
//! - the metamodel ([`Metamodel`]): element, connector and diagram types by
//!   their stored names, with categories, default sizes, nesting and
//!   connection rules, read by validation in `oa-app`, the renderer and
//!   later the toolbox and MCP `metamodel_describe` (docs/decisions/0003);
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

mod aliases;
mod color;
mod connectors;
mod content;
mod kinds;
mod metamodel;
mod paint;
mod profile;
mod registry;
mod rich;
mod shapes;
mod toolbox;
mod uml_shapes;

pub use aliases::{
    ELEMENT_ALIASES, ElementAlias, FRAGMENT_OPERATORS, aliases_for, diagram_guide, element_alias,
    fragment_operator,
};
pub use color::{Color, ParseColorError};
pub use connectors::{
    ConnectorOptions, ConnectorTypeDef, Direction, EndMarker, LinePattern, Navigability, marker_ops,
};
pub use content::{
    Compartment, CompartmentKind, ElementContent, Feature, NoteStyle, Region, ShapeOptions, Side,
    TimeAxis, Timeline, TimelineTransition, Visibility,
};
pub use kinds::{ConnectorKind, ElementFamily, ElementKind};
pub use metamodel::{
    ConnectionRule, ElementCategory, EndRule, MetaConnectorType, MetaDiagramType, MetaElementType,
    Metamodel, Nesting, Toolbox, TypeSet,
};
pub use paint::{DrawOp, GradientStop, LineCap, LineJoin, Paint, Stroke};
pub use profile::{
    FamilyFill, FrameStyle, Gradient, GradientDirection, GradientEnd, PackageLook, ProfileId,
    Shadow, VisualProfile,
};
pub use registry::{
    ElementTypeDef, INTERFACE_CIRCLE_SHAPE, INTERFACE_CIRCLE_SIZE, NotationRegistry,
};
pub use rich::{RichParagraph, RichSpan, has_markup, parse_rich};
pub use shapes::{
    Appearance, ElementStyle, NativeShape, ShapeContext, stem_point, timeline_point,
    timeline_receive_time,
};
pub use toolbox::{EndAggregation, ToolKind, ToolboxItem, ToolboxPage, Toolboxes};
