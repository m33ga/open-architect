//! The drawing vocabulary that shapes produce and the display list carries:
//! paints, strokes and drawing operations (D-07: native shapes and Shape
//! Scripts draw through the same model).

use oa_geom::{Path, Point};
use oa_text::TextStyle;
use serde::{Deserialize, Serialize};

use crate::Color;

/// A colour stop of a gradient.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GradientStop {
    /// Position along the gradient axis, 0 to 1.
    pub offset: f64,
    /// Colour at the position.
    pub color: Color,
}

/// How an area is filled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paint {
    /// One colour.
    Solid(Color),
    /// A linear gradient from `start` to `end`, padded beyond the ends.
    LinearGradient {
        /// Start of the axis (offset 0).
        start: Point,
        /// End of the axis (offset 1).
        end: Point,
        /// Colour stops in increasing offset order.
        stops: Vec<GradientStop>,
    },
}

impl Paint {
    /// A representative single colour (the first stop of a gradient).
    pub fn base_color(&self) -> Color {
        match self {
            Self::Solid(c) => *c,
            Self::LinearGradient { stops, .. } => {
                stops.first().map_or(Color::TRANSPARENT, |s| s.color)
            }
        }
    }
}

/// End style of open stroke ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineCap {
    /// Ends exactly at the end point.
    #[default]
    Butt,
    /// Rounded end.
    Round,
    /// Squared end extending half the width.
    Square,
}

/// Corner style of strokes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineJoin {
    /// Sharp corner.
    #[default]
    Miter,
    /// Rounded corner.
    Round,
    /// Cut corner.
    Bevel,
}

/// How a path outline is drawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    /// Line colour.
    pub color: Color,
    /// Line width in pixels.
    pub width: f64,
    /// Dash pattern (on, off, ...) in pixels; empty for a solid line.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dash: Vec<f64>,
    /// End style.
    #[serde(default)]
    pub cap: LineCap,
    /// Corner style.
    #[serde(default)]
    pub join: LineJoin,
}

impl Stroke {
    /// A solid stroke.
    pub fn solid(color: Color, width: f64) -> Self {
        Self {
            color,
            width,
            dash: Vec::new(),
            cap: LineCap::Butt,
            join: LineJoin::Miter,
        }
    }

    /// This stroke with a dash pattern.
    #[must_use]
    pub fn dashed(mut self, dash: &[f64]) -> Self {
        self.dash = dash.to_vec();
        self
    }
}

/// One drawing operation of a shape, in diagram coordinates.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawOp {
    /// Fill a closed path.
    Fill {
        /// The area.
        path: Path,
        /// The paint.
        paint: Paint,
    },
    /// Stroke a path.
    Stroke {
        /// The outline.
        path: Path,
        /// The stroke.
        stroke: Stroke,
    },
    /// Restrict the following operations to the inside of `path` until the
    /// matching [`DrawOp::PopClip`] (FR-VIS-140).
    PushClip(Path),
    /// End the innermost clip.
    PopClip,
    /// Draw one line of text with its baseline starting at `origin`.
    Text {
        /// Left end of the baseline.
        origin: Point,
        /// The text.
        text: String,
        /// Font request.
        style: TextStyle,
        /// Text colour.
        color: Color,
    },
}
