//! Display list construction and rendering back ends.
//!
//! Decision D-05: Rust owns rendering. This crate turns a [`DiagramScene`]
//! (plain data, independent of the repository) into a flat, resolution
//! independent [`DisplayList`] and provides two back ends that consume it:
//!
//! - [`to_svg`]: deterministic, byte identical SVG (stable number
//!   formatting and ids);
//! - [`rasterize`] and [`to_png`]: a `tiny-skia` raster back end producing
//!   24-bit PNG at any scale.
//!
//! Elements are drawn by the native shapes of `oa-notation` with text
//! measured by `oa-text`; connectors are routed by `oa-layout`. The display
//! list serializes with serde for the canvas painter of the desktop
//! application, which replays it without measuring text.
//!
//! Layering: depends on `oa-notation`, `oa-layout`, `oa-text` and `oa-geom`,
//! never on `oa-model` or `oa-repo`. It must never depend on the web view or
//! a user interface toolkit (NFR-141).

#![allow(
    clippy::many_single_char_names,
    reason = "geometry code names edges and points l, t, r, b, x, y, p"
)]

mod build;
mod display_list;
mod extras;
mod hit;
mod layout;
mod lcd;
mod page;
mod raster;
mod scene;
mod sequence;
mod svg;

pub use build::{RenderError, Renderer};
pub use display_list::{
    DISPLAY_LIST_VERSION, DisplayList, GlyphDef, GlyphRun, Item, PlacedGlyph, base64_decode,
    base64_encode,
};
pub use hit::{
    HandlePosition, Hit, HitOptions, LineEnd, element_handles, point_handle, segment_distance,
};
pub use layout::{ConnectorPath, ElementBox, LabelBox, SceneLayout};
pub use page::content_scale;
pub use raster::{
    IMAGE_MEMORY_LIMIT, RasterOptions, RgbImage, TextSmoothing, rasterize, rasterize_hinted,
    rasterize_with, to_png, to_png_hinted, to_png_with,
};
pub use scene::{
    ConnectorAppearance, ConnectorEnd, DiagramOptions, DiagramScene, LabelAlign, Lifeline,
    LinkMessage, RenderMode, SceneConnector, SceneElement, SceneMessage, SequenceDiagramOptions,
};
pub use svg::{SvgOptions, SvgText, num, path_data, to_svg};
