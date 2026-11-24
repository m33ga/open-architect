//! Connector line styles (FR-VIS-220).

use serde::{Deserialize, Serialize};

/// The routing style of a connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineStyle {
    /// One straight segment between the attach points (FR-VIS-221). Default
    /// for new connectors (FR-VIS-233).
    #[default]
    Direct,
    /// Automatic orthogonal routing (FR-VIS-222, FR-VIS-223).
    AutoRouting,
    /// A polyline through user line points (FR-VIS-224).
    CustomLine,
    /// A smooth cubic curve (FR-VIS-226).
    Bezier,
    /// Vertical tree: vertical, shared horizontal bus, vertical (FR-VIS-227).
    TreeVertical,
    /// Horizontal tree, the transposed form of [`LineStyle::TreeVertical`].
    TreeHorizontal,
    /// One bend, leaving the source vertically (FR-VIS-230).
    LateralVertical,
    /// One bend, leaving the source horizontally (FR-VIS-230).
    LateralHorizontal,
    /// Orthogonal segments with square corners (FR-VIS-231).
    OrthogonalSquare,
    /// Orthogonal segments with rounded corners (FR-VIS-232).
    OrthogonalRounded,
}

impl LineStyle {
    /// Every style, in the order of the Line Style menu.
    pub const ALL: [Self; 10] = [
        Self::Direct,
        Self::AutoRouting,
        Self::CustomLine,
        Self::Bezier,
        Self::TreeVertical,
        Self::TreeHorizontal,
        Self::LateralVertical,
        Self::LateralHorizontal,
        Self::OrthogonalSquare,
        Self::OrthogonalRounded,
    ];

    /// The snake case name used in scene files.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::AutoRouting => "auto_routing",
            Self::CustomLine => "custom_line",
            Self::Bezier => "bezier",
            Self::TreeVertical => "tree_vertical",
            Self::TreeHorizontal => "tree_horizontal",
            Self::LateralVertical => "lateral_vertical",
            Self::LateralHorizontal => "lateral_horizontal",
            Self::OrthogonalSquare => "orthogonal_square",
            Self::OrthogonalRounded => "orthogonal_rounded",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LineStyle;

    #[test]
    fn fr_vis_220_lists_ten_styles() {
        assert_eq!(LineStyle::ALL.len(), 10);
        assert_eq!(LineStyle::default(), LineStyle::Direct);
        for style in LineStyle::ALL {
            let json = serde_json::to_string(&style).unwrap();
            assert_eq!(json, format!("\"{}\"", style.name()));
        }
    }
}
