//! Parameters of the diagram editing commands that arrange placed elements
//! and set diagram display options (SRS chapter 6, sections 8 to 11, 35 and
//! 37).

use serde::{Deserialize, Serialize};

use oa_model::codec::Colorref;

/// A z-order change (FR-DGM-382).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZOrder {
    /// One step toward the front, past the next overlapping element.
    BringForward,
    /// One step toward the back, behind the next overlapping element.
    SendBackward,
    /// In front of every other element.
    BringToTop,
    /// Behind every other element.
    SendToBottom,
}

impl ZOrder {
    /// The command name in the undo history.
    pub const fn label(self) -> &'static str {
        match self {
            Self::BringForward => "Bring forward",
            Self::SendBackward => "Send backward",
            Self::BringToTop => "Bring to top",
            Self::SendToBottom => "Send to bottom",
        }
    }
}

/// An alignment or size matching relative to a context element
/// (FR-DGM-363, FR-DGM-367, FR-DGM-368).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arrangement {
    /// Left edges on the context element's left edge.
    AlignLeft,
    /// Right edges on the context element's right edge.
    AlignRight,
    /// Top edges on the context element's top edge.
    AlignTop,
    /// Bottom edges on the context element's bottom edge.
    AlignBottom,
    /// Horizontal centres on the context element's (a vertical line).
    AlignCentersVertically,
    /// Vertical centres on the context element's (a horizontal line).
    AlignCentersHorizontally,
    /// The context element's width.
    SameWidth,
    /// The context element's height.
    SameHeight,
    /// The context element's width and height.
    SameSize,
}

impl Arrangement {
    /// The command name in the undo history.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AlignLeft => "Align left",
            Self::AlignRight => "Align right",
            Self::AlignTop => "Align top",
            Self::AlignBottom => "Align bottom",
            Self::AlignCentersVertically => "Align centers vertically",
            Self::AlignCentersHorizontally => "Align centers horizontally",
            Self::SameWidth => "Same width",
            Self::SameHeight => "Same height",
            Self::SameSize => "Same size",
        }
    }
}

/// How operation parameters are shown (FR-DGM-115).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterDisplay {
    /// No parameters.
    None,
    /// Parameter types only.
    TypeOnly,
    /// Names, types and defaults.
    FullDetails,
    /// Parameter names only.
    NameOnly,
}

impl ParameterDisplay {
    /// The stored `OpParams` code.
    pub const fn code(self) -> i64 {
        match self {
            Self::None => 0,
            Self::TypeOnly => 1,
            Self::FullDetails => 2,
            Self::NameOnly => 3,
        }
    }

    /// The display for a stored `OpParams` code; type only when unknown.
    pub const fn from_code(code: i64) -> Self {
        match code {
            0 => Self::None,
            2 => Self::FullDetails,
            3 => Self::NameOnly,
            _ => Self::TypeOnly,
        }
    }
}

/// Partial update of the display options of a diagram (FR-DGM-084 to
/// FR-DGM-122); absent fields keep their value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagramOptionsPatch {
    /// "Use Alias if Available" (FR-DGM-084, `UseAlias`).
    pub use_alias: Option<bool>,
    /// "Show Element Stereotypes" (FR-DGM-102, `HideEStereo` inverted).
    pub show_element_stereotypes: Option<bool>,
    /// The Attributes compartment (FR-DGM-106, `HideAtts` inverted).
    pub show_attributes: Option<bool>,
    /// The Operations compartment (FR-DGM-106, `HideOps` inverted).
    pub show_operations: Option<bool>,
    /// The Notes compartment (FR-DGM-106, `ShowNotes`).
    pub show_notes: Option<bool>,
    /// The Tags compartment (FR-DGM-106, `ShowTags`).
    pub show_tags: Option<bool>,
    /// The Constraints compartment (FR-DGM-106, `ShowCons`).
    pub show_constraints: Option<bool>,
    /// Package contents in Package elements (FR-DGM-289).
    pub show_package_contents: Option<bool>,
    /// "(from Package)" labels for elements of other packages.
    pub show_foreign: Option<bool>,
    /// "Show Qualifiers and Visibility Indicators" (FR-DGM-110,
    /// `HideQuals` inverted).
    pub show_qualifiers: Option<bool>,
    /// Feature stereotypes (FR-DGM-111, `HideStereo` inverted).
    pub show_feature_stereotypes: Option<bool>,
    /// "Show Operation Return Type" (FR-DGM-111, `ShowOpRetType`).
    pub show_return_type: Option<bool>,
    /// "Show Property String" (FR-DGM-111, `HideProps` inverted).
    pub show_property_string: Option<bool>,
    /// "Suppress Brackets for Operations Without Parameters" (FR-DGM-111).
    pub suppress_brackets: Option<bool>,
    /// Visible public features (FR-DGM-113).
    pub show_public: Option<bool>,
    /// Visible protected features (FR-DGM-113).
    pub show_protected: Option<bool>,
    /// Visible private features (FR-DGM-113).
    pub show_private: Option<bool>,
    /// Visible package features (FR-DGM-113, `AttPkg`).
    pub show_package: Option<bool>,
    /// "Show Attribute Detail": `false` is Name Only (FR-DGM-114).
    pub attribute_types: Option<bool>,
    /// "Show Parameter Detail" (FR-DGM-115, `OpParams`).
    pub parameters: Option<ParameterDisplay>,
    /// "Suppress All Connector Labels" (FR-DGM-122).
    pub suppress_connector_labels: Option<bool>,
}

/// The display options of a diagram as stored (FR-DGM-084 to FR-DGM-122);
/// the read side of [`DiagramOptionsPatch`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent diagram option of the baseline"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagramDisplayOptions {
    /// See [`DiagramOptionsPatch::use_alias`].
    pub use_alias: bool,
    /// See [`DiagramOptionsPatch::show_element_stereotypes`].
    pub show_element_stereotypes: bool,
    /// See [`DiagramOptionsPatch::show_attributes`].
    pub show_attributes: bool,
    /// See [`DiagramOptionsPatch::show_operations`].
    pub show_operations: bool,
    /// See [`DiagramOptionsPatch::show_notes`].
    pub show_notes: bool,
    /// See [`DiagramOptionsPatch::show_tags`].
    pub show_tags: bool,
    /// See [`DiagramOptionsPatch::show_constraints`].
    pub show_constraints: bool,
    /// See [`DiagramOptionsPatch::show_package_contents`].
    pub show_package_contents: bool,
    /// See [`DiagramOptionsPatch::show_foreign`].
    pub show_foreign: bool,
    /// See [`DiagramOptionsPatch::show_qualifiers`].
    pub show_qualifiers: bool,
    /// See [`DiagramOptionsPatch::show_feature_stereotypes`].
    pub show_feature_stereotypes: bool,
    /// See [`DiagramOptionsPatch::show_return_type`].
    pub show_return_type: bool,
    /// See [`DiagramOptionsPatch::show_property_string`].
    pub show_property_string: bool,
    /// See [`DiagramOptionsPatch::suppress_brackets`].
    pub suppress_brackets: bool,
    /// See [`DiagramOptionsPatch::show_public`].
    pub show_public: bool,
    /// See [`DiagramOptionsPatch::show_protected`].
    pub show_protected: bool,
    /// See [`DiagramOptionsPatch::show_private`].
    pub show_private: bool,
    /// See [`DiagramOptionsPatch::show_package`].
    pub show_package: bool,
    /// See [`DiagramOptionsPatch::attribute_types`].
    pub attribute_types: bool,
    /// See [`DiagramOptionsPatch::parameters`].
    pub parameters: ParameterDisplay,
    /// See [`DiagramOptionsPatch::suppress_connector_labels`].
    pub suppress_connector_labels: bool,
}

/// Line colour and width of a connector on one diagram (FR-DGM-521);
/// absent fields remove the override.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkAppearance {
    /// Line colour.
    pub color: Option<Colorref>,
    /// Line width in pixels, 1 to 5.
    pub width: Option<i64>,
}
