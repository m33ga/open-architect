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
    /// A stereotype heading such as `«id»`, above the features of a
    /// compartment that carry that stereotype (FR-VIS-127).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_group: bool,
    /// The kind of a Package contents line's element, for its icon
    /// (FR-VIS-137).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ElementKind>,
}

impl Feature {
    /// A feature with visibility.
    pub fn new(visibility: Option<Visibility>, text: impl Into<String>) -> Self {
        Self {
            visibility,
            text: text.into(),
            is_static: false,
            is_abstract: false,
            is_group: false,
            kind: None,
        }
    }

    /// A stereotype heading of a compartment, for example `«id»`.
    pub fn group(text: impl Into<String>) -> Self {
        Self {
            is_group: true,
            ..Self::new(None, text)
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
    /// The size Enterprise Architect keeps for that label (`LBL` `CX`/`CY`),
    /// which it counts when it sizes a saved image (FR-VIS-161).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_size: Option<oa_geom::Size>,
    /// The label of an embedded element or icon is hidden (`LBL` `HDN=1`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub label_hidden: bool,
    /// Drawn as the head of a sequence lifeline (FR-VIS-178, FR-VIS-182),
    /// which changes the name style and the Actor figure. Set by the
    /// renderer for scene elements with a lifeline.
    #[serde(skip)]
    pub head: bool,
    /// Named as a lifeline (a Lifeline element, or an instance on a
    /// communication diagram): `name: Classifier`, never underlined
    /// (Enterprise Architect 17.2).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub participant: bool,
    /// The style of a Note.
    #[serde(skip_serializing_if = "NoteStyle::is_folded")]
    pub note_style: NoteStyle,
    /// The states and timeline of a timing diagram lifeline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeline: Option<Timeline>,
    /// The element is the owner of its own diagram drawn as the diagram's
    /// frame (`StyleEx` `SF=1`): a transparent rectangle with a title tab
    /// showing [`ElementContent::keyword`] (the diagram kind) and
    /// [`ElementContent::name`] (the diagram name), its regions below
    /// the tab. A diagram with such a frame has no export frame.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub frames_diagram: bool,
}

/// A State or Value Lifeline of a timing diagram (FR-UML-228 to
/// FR-UML-242), drawn as Enterprise Architect draws it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeline {
    /// A Value Lifeline: two parallel lines with the value written
    /// between them; otherwise a State Lifeline whose line steps between
    /// its states.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub value: bool,
    /// The states (or values), top to bottom.
    pub states: Vec<String>,
    /// Changes of state in time order; the first one gives the state the
    /// lifeline starts in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<TimelineTransition>,
    /// The time axis shared by the lifelines of the diagram.
    pub axis: TimeAxis,
    /// The lifeline is the lowest of its diagram: the time ruler is drawn
    /// below its rectangle, [`TimeAxis::RULER`] pixels high.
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
    /// Time constraint written after the event, `t..t+3`, drawn in
    /// braces.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub time_constraint: String,
    /// Duration constraint on the state entered, `d..d*3`, drawn in
    /// braces above the lifeline from this change to the next.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub duration_constraint: String,
}

/// The time axis of a timing diagram, as Enterprise Architect stores it in
/// the diagram (`TDurLow`, `TDurHigh`, `TDurUnit`, `TDurHide`, `StartPos`;
/// FR-UML-230, FR-UML-231).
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
    /// Unit written at the left end of the ruler, `Time (ms)`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub unit: String,
    /// The ruler and the ticks are hidden.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl Default for TimeAxis {
    fn default() -> Self {
        Self {
            start: 0.0,
            end: 100.0,
            offset: Self::OFFSET,
            unit: String::new(),
            hidden: false,
        }
    }
}

impl TimeAxis {
    /// Enterprise Architect's default distance of the start of the axis
    /// from the left edge of a lifeline (`StartPos=80`).
    pub const OFFSET: f64 = 80.0;
    /// Distance of the end of the axis from the right edge of a lifeline:
    /// its border.
    pub const RIGHT: f64 = 2.0;
    /// Height of the time ruler below the lowest lifeline.
    pub const RULER: f64 = 20.0;
    /// Width Enterprise Architect allows per character of the longest
    /// time label when it spaces the ticks.
    const TICK_CHAR: f64 = 5.0;
    /// Room it adds to that width.
    const TICK_PAD: f64 = 3.0;

    /// The x of `time` in a lifeline spanning `left` to `right`: the axis
    /// runs from `offset` px into the lifeline to its right border.
    pub fn x(&self, left: f64, right: f64, time: f64) -> f64 {
        let x0 = left + self.offset;
        let x1 = (right - Self::RIGHT).max(x0 + 1.0);
        let span = (self.end - self.start).max(f64::EPSILON);
        x0 + (time - self.start) / span * (x1 - x0)
    }

    /// The time between two ticks of an axis `width` pixels long, as
    /// Enterprise Architect 17.2 chooses it: ticks at least as far apart
    /// as the last time's label is wide (5 px a character and 3 px), the
    /// step that gives rounded up to a multiple of 5, or 1 when 1 is
    /// enough (`docs/research/timing-diagrams.md`).
    pub fn tick_step(&self, width: f64) -> f64 {
        let span = (self.end - self.start).max(f64::EPSILON);
        #[expect(clippy::cast_precision_loss, reason = "a few characters")]
        let chars = Self::label(self.end).chars().count() as f64;
        let ticks = (width / chars.mul_add(Self::TICK_CHAR, Self::TICK_PAD)).max(1.0);
        let wanted = span / ticks;
        if wanted <= 1.0 {
            1.0
        } else {
            (wanted / 5.0).ceil() * 5.0
        }
    }

    /// The label of time `t` on the ruler: whole times without a decimal
    /// point, others with up to three decimals.
    pub fn label(t: f64) -> String {
        if (t - t.round()).abs() < 1e-9 {
            format!("{}", t.round())
        } else {
            let s = format!("{t:.3}");
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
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

/// The style of a Note: the element's `StyleEx` `NS` key in Enterprise
/// Architect 17.2 (`docs/research/vis-measurements.md`, "Note styles").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteStyle {
    /// `NS=0` or none: the folded top right corner.
    #[default]
    Folded,
    /// `NS=3`: a rectangle with a pin at the middle of its top edge.
    Pinned,
    /// `NS=4`: a rectangle with a shaded band under its top edge.
    Banded,
    /// `NS=5`: a rectangle with a paper clip at its top left.
    Clipped,
}

impl NoteStyle {
    /// The style stored as `NS=<n>`; styles without a drawing of their
    /// own (`NS=1` and `NS=2`, which show the modification date) are
    /// drawn folded.
    #[must_use]
    pub fn from_stored(n: i64) -> Self {
        match n {
            3 => Self::Pinned,
            4 => Self::Banded,
            5 => Self::Clipped,
            _ => Self::Folded,
        }
    }

    /// `true` for the default style.
    #[must_use]
    pub fn is_folded(&self) -> bool {
        *self == Self::Folded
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
            label_size: None,
            label_hidden: false,
            head: false,
            participant: false,
            note_style: NoteStyle::Folded,
            timeline: None,
            frames_diagram: false,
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
