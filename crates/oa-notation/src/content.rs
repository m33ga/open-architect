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
    /// State internal behaviours (`entry/`, `do/`, `exit/` and internal
    /// transitions), shown without heading (FR-VIS-177).
    Behaviors,
    /// Object run state values (`variable = value`), shown without heading
    /// (FR-UML-270).
    RunState,
}

impl CompartmentKind {
    /// The default italic heading, `None` for compartments without heading
    /// (FR-VIS-120).
    pub const fn default_heading(self) -> Option<&'static str> {
        match self {
            Self::Attributes
            | Self::Operations
            | Self::Literals
            | Self::Contents
            | Self::Behaviors
            | Self::RunState => None,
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent notation option of the baseline"
)]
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
    /// Formatted text of Notes and Text elements, when the stored notes
    /// carry formatting; drawn instead of [`ElementContent::notes`]
    /// (FR-VIS-189).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes_rich: Vec<crate::RichParagraph>,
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
    /// Subdivisions of the element: Combined Fragment operands, State
    /// regions, Loop and Conditional Node partitions.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<Region>,
    /// Vertical orientation: a vertical swimlane (name band at the top),
    /// regions side by side.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vertical: bool,
    /// The element decomposes into a behaviour or child diagram: a rake on
    /// Actions and Activities, the submachine sign on States; a classifier
    /// showing its Parts inside keeps its name at the top.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub composite: bool,
    /// For an element embedded in another one (Port, Pin, exposed
    /// interface, Entry Point): the side of the owner it sits on. Decides
    /// where its label goes and which way a socket opens (FR-VIS-162,
    /// FR-VIS-203).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    /// Template parameters, shown in a dashed box over the top right
    /// corner (FR-VIS-171).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub template_parameters: Vec<String>,
    /// Use Case in rectangle notation (FR-UML-064, `UCRect=1`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rectangle_notation: bool,
    /// Offset of the label of an embedded element or icon from its default
    /// position, as the user moved it (`ObjectStyle` `LBL` `OX`/`OY`,
    /// FR-VIS-203).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_offset: Option<oa_geom::Point>,
    /// The label of an embedded element or icon is hidden (`LBL` `HDN=1`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub label_hidden: bool,
    /// Drawn as the head of a sequence lifeline (FR-VIS-178, FR-VIS-182),
    /// which changes the name style and the Actor figure. Set by the
    /// renderer for scene elements with a lifeline.
    #[serde(skip)]
    pub head: bool,
    /// The states and timeline of a timing diagram lifeline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeline: Option<Timeline>,
}

/// A State or Value Lifeline of a timing diagram
/// (`exampleofatimingdiagram.png`, FR-UML-228 to FR-UML-242).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeline {
    /// A Value Lifeline: two parallel lines with the value written
    /// between them; otherwise a State Lifeline whose line steps between
    /// its states.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub value: bool,
    /// The states (or values), top to bottom; a lifeline starts in the
    /// first one.
    pub states: Vec<String>,
    /// Changes of state in time order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<TimelineTransition>,
    /// The time axis shared by the lifelines of the diagram.
    pub axis: TimeAxis,
    /// The lifeline is the lowest of its diagram and carries the time
    /// ruler in the bottom [`TimeAxis::RULER`] pixels of its rectangle.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ruler: bool,
}

/// A change of state on a timing diagram lifeline.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TimelineTransition {
    /// When the change happens, in the units of the time axis.
    pub time: f64,
    /// The state (or value) the lifeline changes to.
    pub state: String,
    /// The event that causes the change, written beside it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub event: String,
    /// Time constraint written after the event, `{t..t+3}`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub time_constraint: String,
    /// Duration constraint on the state entered, drawn above the lifeline
    /// from this change to the next, `{d..d*3}`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub duration_constraint: String,
}

/// The time axis of a timing diagram: the range it shows and where it
/// starts inside each lifeline (FR-UML-230, FR-UML-231).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimeAxis {
    /// First time shown.
    pub start: f64,
    /// Last time shown.
    pub end: f64,
    /// Distance of the start of the axis from the left edge of a
    /// lifeline, in pixels.
    pub offset: f64,
    /// Time between two labelled ticks of the ruler; chosen from the range
    /// when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
}

impl Default for TimeAxis {
    fn default() -> Self {
        Self {
            start: 0.0,
            end: 100.0,
            offset: Self::OFFSET,
            step: None,
        }
    }
}

impl TimeAxis {
    /// Distance of time 0 from the left edge of the lifelines in
    /// `exampleofatimingdiagram.png` (82 px; the timeline start position
    /// of FR-UML-231 defaults to 80).
    pub const OFFSET: f64 = 82.0;
    /// Space kept right of the end of the axis.
    pub const RIGHT: f64 = 10.0;
    /// Height of the time ruler (`exampleofatimingdiagram.png`: 19 px).
    pub const RULER: f64 = 19.0;
    /// Pixels per time unit the layout aims for (2.389 in
    /// `exampleofatimingdiagram.png`).
    pub const SCALE: f64 = 2.389;

    /// The x of `time` in a lifeline spanning `left` to `right`.
    pub fn x(&self, left: f64, right: f64, time: f64) -> f64 {
        let x0 = left + self.offset;
        let x1 = (right - Self::RIGHT).max(x0 + 1.0);
        let span = (self.end - self.start).max(f64::EPSILON);
        x0 + (time - self.start) / span * (x1 - x0)
    }

    /// The time between two labelled ticks: a 1, 2 or 5 times a power of
    /// ten that leaves at least 20 px between labels, and whole units on
    /// an axis of 5 units or more, whose fractional labels would crowd.
    pub fn tick_step(&self, width: f64) -> f64 {
        if let Some(s) = self.step.filter(|s| *s > 0.0) {
            return s;
        }
        let span = (self.end - self.start).max(f64::EPSILON);
        let per_px = span / width.max(1.0);
        let wanted = per_px * 20.0;
        let wanted = if span >= 5.0 { wanted.max(1.0) } else { wanted };
        let mut base = 10f64.powf(wanted.log10().floor());
        loop {
            for m in [1.0, 2.0, 5.0] {
                if base * m >= wanted {
                    return base * m;
                }
            }
            base *= 10.0;
        }
    }
}

/// One subdivision of an element (see [`ElementContent::regions`]).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Region {
    /// Text at the top left of the region: an operand guard (without the
    /// brackets) or a region name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Extent of the region across the dividing direction in pixels; the
    /// last region takes what is left, and regions without a size share the
    /// rest equally.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
}

impl Region {
    /// A region with a label and no stored size.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            size: None,
        }
    }
}

/// A side of an owning element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Left edge.
    Left,
    /// Top edge.
    Top,
    /// Right edge.
    Right,
    /// Bottom edge.
    Bottom,
}

impl Side {
    /// The unit vector pointing away from the owner.
    pub const fn outward(self) -> (f64, f64) {
        match self {
            Self::Left => (-1.0, 0.0),
            Self::Top => (0.0, -1.0),
            Self::Right => (1.0, 0.0),
            Self::Bottom => (0.0, 1.0),
        }
    }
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
            notes_rich: Vec::new(),
            circle_notation: false,
            show_attributes: None,
            show_operations: None,
            regions: Vec::new(),
            vertical: false,
            composite: false,
            side: None,
            template_parameters: Vec::new(),
            rectangle_notation: false,
            label_offset: None,
            label_hidden: false,
            head: false,
            timeline: None,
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
    /// Show the State compartment divider under every State name ("Show
    /// State Compartment", FR-VIS-177, FR-UML-155; default off).
    pub state_compartment: bool,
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
            state_compartment: false,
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
