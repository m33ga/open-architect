//! Where the renderer put things: the geometry of a rendered scene, for
//! hit testing and editing.
//!
//! The renderer decides every position (element bounds and outlines,
//! connector routes, label boxes) while it builds a display list. A
//! [`SceneLayout`] records exactly those positions, so an editor that hit
//! tests against it always agrees with what is drawn; no front end computes
//! diagram geometry of its own.
//!
//! Coordinates are diagram pixels (the scene's own coordinates, y-down),
//! not display list coordinates: the display list is shifted so its content
//! starts at the origin, and [`SceneLayout::origin`] is the diagram point
//! that display list position `(0, 0)` shows.

use oa_geom::{Outline, Point, Rect, Size};
use oa_layout::LabelSlot;
use serde::Serialize;

/// The geometry of one rendered scene.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct SceneLayout {
    /// The diagram point drawn at display list position `(0, 0)`.
    pub origin: Point,
    /// Placed elements in drawing order, back to front.
    pub elements: Vec<ElementBox>,
    /// Drawn connectors in drawing order. Connectors are drawn after, and
    /// therefore above, every element.
    pub connectors: Vec<ConnectorPath>,
}

/// A placed element.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ElementBox {
    /// The scene element id.
    pub id: String,
    /// The bounds the shape was drawn in.
    pub rect: Rect,
    /// The outline connectors attach to.
    pub outline: Outline,
    /// The smallest size the element may be resized to (FR-VIS-151).
    pub min_size: Size,
    /// A lifeline's stem, which picks the lifeline too: Messages are
    /// drawn from stem to stem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stem: Option<Rect>,
}

/// A drawn connector.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConnectorPath {
    /// The scene connector id (`connector-<index>` when the scene gives
    /// none).
    pub id: String,
    /// Scene id of the source element.
    pub source: String,
    /// Scene id of the target element.
    pub target: String,
    /// The routed line from the source attach point to the target attach
    /// point. For a curve these are its end points only.
    pub points: Vec<Point>,
    /// `true` when the line is a curve (Bezier) and `points` only holds
    /// its ends.
    pub curved: bool,
    /// The user line points of the scene connector (empty for routed
    /// styles), in the scene connector's own order.
    pub waypoints: Vec<Point>,
    /// The boxes of the drawn labels.
    pub labels: Vec<LabelBox>,
    /// A sequence diagram Message: picked and selected like a line, but
    /// left out of a saved image's extent, which Enterprise Architect
    /// measures from the lifelines.
    pub message: bool,
}

/// A drawn connector label.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LabelBox {
    /// Which label.
    pub slot: LabelSlot,
    /// Its box.
    pub rect: Rect,
}

impl SceneLayout {
    /// The placed element with a scene id.
    pub fn element(&self, id: &str) -> Option<&ElementBox> {
        self.elements.iter().find(|e| e.id == id)
    }

    /// The drawn connector with a scene id.
    pub fn connector(&self, id: &str) -> Option<&ConnectorPath> {
        self.connectors.iter().find(|c| c.id == id)
    }

    /// The bounds of every element and connector, or `None` for an empty
    /// scene.
    pub fn bounds(&self) -> Option<Rect> {
        let elements = self.elements.iter().map(|e| e.rect);
        let connectors = self
            .connectors
            .iter()
            .filter_map(|c| Rect::bounding(c.points.iter().copied()));
        elements.chain(connectors).reduce(|a, b| a.union(&b))
    }
}
