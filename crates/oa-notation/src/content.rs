//! The visible content of an element: what a shape draws.

use serde::{Deserialize, Serialize};

use crate::ElementKind;

/// Feature visibility (FR-VIS-124).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    /// `+`
    Public,
    /// `-`
    Private,
    /// `#`
    Protected,
    /// `~`
    Package,
}

impl Visibility {
    /// The visibility symbol.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Public => "+",
            Self::Private => "-",
            Self::Protected => "#",
            Self::Package => "~",
        }
    }
}

/// One line of a compartment: an attribute, operation, literal, tag or
/// other entry.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Feature {
    /// Visibility symbol shown in the left column, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<Visibility>,
    /// The formatted feature text, for example `name: String`.
    pub text: String,
    /// Static features are underlined (FR-VIS-021).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_static: bool,
    /// Abstract operations are italic (FR-VIS-022).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_abstract: bool,
}

impl Feature {
    /// A feature with visibility.
    pub fn new(visibility: Option<Visibility>, text: impl Into<String>) -> Self {
        Self {
            visibility,
            text: text.into(),
            is_static: false,
            is_abstract: false,
        }
    }
}

/// Compartment kinds (FR-VIS-119).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompartmentKind {
    /// Attributes, shown without heading.
    #[default]
    Attributes,
    /// Operations, shown without heading.
    Operations,
    /// Enumeration literals, shown without heading.
    Literals,
    /// Use Case extension points.
    ExtensionPoints,
    /// Package contents.
    Contents,
    /// Tagged Values, `name = value` lines.
    Tags,
    /// Constraints, `{...}` lines.
    Constraints,
    /// Element notes, wrapped text.
    Notes,
    /// Any other compartment, shown with its heading.
    Custom,
}

impl CompartmentKind {
    /// The default italic heading, `None` for compartments without heading
    /// (FR-VIS-120).
    pub const fn default_heading(self) -> Option<&'static str> {
        match self {
            Self::Attributes | Self::Operations | Self::Literals | Self::Contents => None,
            Self::ExtensionPoints => Some("extension points"),
            Self::Tags => Some("tags"),
            Self::Constraints => Some("constraints"),
            Self::Notes => Some("notes"),
            Self::Custom => Some(""),
        }
    }
}

/// A compartment of a rectangle notation element.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Compartment {
    /// Kind.
    pub kind: CompartmentKind,
    /// Heading text overriding the default heading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// Lines of the compartment.
    pub items: Vec<Feature>,
}

impl Compartment {
    /// A compartment with items.
    pub fn new(kind: CompartmentKind, items: Vec<Feature>) -> Self {
        Self {
            kind,
            heading: None,
            items,
        }
    }

    /// The heading to draw, if any.
    pub fn heading_text(&self) -> Option<&str> {
        self.heading
            .as_deref()
            .or_else(|| self.kind.default_heading())
            .filter(|h| !h.is_empty())
    }
}

/// Everything a shape needs to draw an element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementContent {
    /// Element type.
    pub kind: ElementKind,
    /// Element name.
    pub name: String,
    /// Stereotypes, shown comma separated in one pair of guillemets
    /// (FR-VIS-116).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// Keyword shown in guillemets above the name in place of the shape's
    /// own keyword, for example the stored type of a placeholder element.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    /// Abstract classifiers draw their name in italic (FR-VIS-019).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_abstract: bool,
    /// Classifier of an Object, shown as `name : Classifier`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classifier: Option<String>,
    /// Owning package, shown as a `Namespace::` prefix or a `(from ...)`
    /// label when namespaces are shown (FR-VIS-142).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Compartments in drawing order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub compartments: Vec<Compartment>,
    /// Text of Notes, Constraints and Text elements.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Interface drawn as a circle (FR-VIS-165).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub circle_notation: bool,
    /// Per element override of the diagram's attribute compartment
    /// visibility (FR-VIS-122).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_attributes: Option<bool>,
    /// Per element override of the diagram's operation compartment
    /// visibility (FR-VIS-122).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_operations: Option<bool>,
}

impl Default for ElementContent {
    fn default() -> Self {
        Self::new(ElementKind::Class, "")
    }
}

impl ElementContent {
    /// An element with only a name.
    pub fn new(kind: ElementKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            stereotypes: Vec::new(),
            keyword: None,
            is_abstract: false,
            classifier: None,
            namespace: None,
            compartments: Vec::new(),
            notes: String::new(),
            circle_notation: false,
            show_attributes: None,
            show_operations: None,
        }
    }
}

/// Diagram level appearance options that affect shapes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent diagram option of the baseline"
)]
pub struct ShapeOptions {
    /// Bold element names (FR-VIS-018, default on).
    pub bold_names: bool,
    /// Show the Attributes compartments (FR-VIS-122).
    pub show_attributes: bool,
    /// Show the Operations compartments (FR-VIS-122).
    pub show_operations: bool,
    /// Show element stereotypes.
    pub show_stereotypes: bool,
    /// Use « and » instead of << and >> (FR-VIS-026, default on).
    pub guillemets: bool,
    /// Show `{abstract}` under abstract names (FR-VIS-020, default off).
    pub highlight_abstract: bool,
    /// Prefix names with the namespace (FR-VIS-142, default off).
    pub show_namespace: bool,
    /// Italic text in Notes (FR-VIS-024).
    pub italic_notes: bool,
    /// Draw element shadows (FR-VIS-067).
    pub shadows: bool,
    /// Draw gradients; off in the Basic renderer (FR-VIS-002).
    pub gradients: bool,
}

impl Default for ShapeOptions {
    fn default() -> Self {
        Self {
            bold_names: true,
            show_attributes: true,
            show_operations: true,
            show_stereotypes: true,
            guillemets: true,
            highlight_abstract: false,
            show_namespace: false,
            italic_notes: false,
            shadows: true,
            gradients: true,
        }
    }
}

impl ShapeOptions {
    /// Wraps stereotype or keyword text in guillemets (FR-VIS-026).
    pub fn guillemet(&self, text: &str) -> String {
        if self.guillemets {
            format!("\u{ab}{text}\u{bb}")
        } else {
            format!("<<{text}>>")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Compartment, CompartmentKind, ElementContent, ShapeOptions, Visibility};
    use crate::ElementKind;

    #[test]
    fn fr_vis_026_guillemets_toggle() {
        let mut o = ShapeOptions::default();
        assert_eq!(o.guillemet("entity"), "\u{ab}entity\u{bb}");
        o.guillemets = false;
        assert_eq!(o.guillemet("entity"), "<<entity>>");
    }

    #[test]
    fn fr_vis_124_visibility_symbols() {
        let symbols: Vec<_> = [
            Visibility::Public,
            Visibility::Private,
            Visibility::Protected,
            Visibility::Package,
        ]
        .iter()
        .map(|v| v.symbol())
        .collect();
        assert_eq!(symbols, ["+", "-", "#", "~"]);
    }

    #[test]
    fn fr_vis_120_headings() {
        assert_eq!(
            Compartment::new(CompartmentKind::Attributes, vec![]).heading_text(),
            None
        );
        assert_eq!(
            Compartment::new(CompartmentKind::Tags, vec![]).heading_text(),
            Some("tags")
        );
    }

    #[test]
    fn content_deserializes_with_defaults() {
        let c: ElementContent = serde_json::from_str(r#"{"kind":"actor","name":"User"}"#).unwrap();
        assert_eq!(c.kind, ElementKind::Actor);
        assert_eq!(c.compartments.len(), 0);
    }
}
