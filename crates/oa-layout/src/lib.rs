//! Connector routing and label placement.
//!
//! Decision D-08: routing for every line style is implemented in Rust on
//! plain geometry, so it can be tested without a repository. A connector is
//! routed between two [`Outline`](oa_geom::Outline)s with one of the ten
//! [`LineStyle`]s of FR-VIS-220; the result is a [`Route`] whose ends lie on
//! the visible outlines (FR-VIS-268). [`place_label`] positions the eight
//! connector labels ([`LabelSlot`]) at their default offsets.
//!
//! Layering: depends only on `oa-geom` (layer 2, below the renderer).

mod labels;
mod route;
mod style;

pub use labels::{END_ALONG, END_GAP, LabelSlot, MIDDLE_GAP, place_label};
pub use route::{ROUNDED_RADIUS, Route, RouteRequest, route};
pub use style::LineStyle;
