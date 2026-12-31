//! The diagram scene: the plain data input of the renderer.
//!
//! A scene is independent of the repository (`oa-app` maps repository data
//! into it). It is serialized as JSON for the `open-architect export
//! --scene` command and the showcase files under `tests/fidelity/scenes/`.

use std::collections::BTreeMap;

use oa_geom::Point;
use oa_layout::{ActivationFlags, LabelSlot, LineStyle, MessageSort};
use oa_notation::{
    Appearance, Color, ConnectorKind, ConnectorOptions, Direction, ElementContent, Navigability,
    ProfileId, ShapeOptions,
};
use serde::{Deserialize, Serialize};

/// A diagram ready to render.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagramScene {
    /// Diagram name, shown in the export frame title (FR-VIS-297).
    pub name: String,
    /// Diagram kind abbreviation for the frame title, for example `class`
    /// or `pkg` (FR-VIS-298).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Visual profile; the renderer default (EA) when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
    /// Diagram options.
    pub options: DiagramOptions,
    /// Elements in drawing order (before z-order sorting).
    pub elements: Vec<SceneElement>,
    /// Connectors in drawing order.
    pub connectors: Vec<SceneConnector>,
    /// Sequence diagram Messages in diagram order (top down), between
    /// lifelines and other participants.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<SceneMessage>,
}

impl DiagramScene {
    /// Parses a scene from JSON.
    ///
    /// # Errors
    ///
    /// Returns the JSON error when the text is not a valid scene.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Serializes the scene as pretty JSON.
    ///
    /// # Errors
    ///
    /// Returns the JSON error if serialization fails.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Renderer drawing modes (FR-VIS-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderMode {
    /// No anti-aliasing and no gradients (FR-VIS-002).
    Basic,
    /// Anti-aliased, with gradients, identical on every platform
    /// (FR-VIS-003, default per FR-VIS-005).
    #[default]
    Enhanced,
}

/// Diagram level options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent diagram option of the baseline"
)]
pub struct DiagramOptions {
    /// Element appearance options.
    #[serde(flatten)]
    pub shapes: ShapeOptions,
    /// Connector options.
    #[serde(flatten)]
    pub connectors: ConnectorOptions,
    /// Drawing mode.
    pub render_mode: RenderMode,
    /// Draw the export frame with its title tab (FR-VIS-295).
    pub frame: bool,
    /// Margin around the content of an image without the frame
    /// (FR-VIS-303); 10, as in the baseline's saved images. A framed image
    /// has the baseline's fixed margins.
    pub margin: f64,
    /// Hide every connector label (FR-VIS-263).
    pub suppress_connector_labels: bool,
    /// Draw labels on an opaque paper-coloured box (FR-VIS-262).
    pub opaque_labels: bool,
    /// Image background; the profile paper colour when absent
    /// (FR-VIS-307 allows white for saved images).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Color>,
    /// Sequence options: numbering, activations and their width.
    #[serde(flatten)]
    pub sequence: SequenceDiagramOptions,
    /// Hop over crossed connectors ("Enable Connector line jumps", on by
    /// default, FR-VIS-237).
    pub line_jumps: bool,
    /// Colours of Communication Message groups 1, 2, 3, ... when "Use
    /// Communication Message Coloring" is on; empty when it is off. A
    /// message takes the colour of the group its number starts with, the
    /// list repeating.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub message_colors: Vec<Color>,
}

impl Default for DiagramOptions {
    fn default() -> Self {
        Self {
            shapes: ShapeOptions::default(),
            connectors: ConnectorOptions::default(),
            render_mode: RenderMode::Enhanced,
            frame: false,
            margin: 10.0,
            suppress_connector_labels: false,
            opaque_labels: false,
            background: None,
            sequence: SequenceDiagramOptions::default(),
            line_jumps: true,
            message_colors: Vec::new(),
        }
    }
}

/// Sequence and communication diagram options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SequenceDiagramOptions {
    /// Prefix Message labels with their numbers ("Show Sequence
    /// Numbering", diagram `ShowSN`, FR-VIS-266).
    pub sequence_numbers: bool,
    /// Draw activation bars (off with `SuppressFOC`, FR-UML-190).
    pub activations: bool,
    /// Activation bar width in pixels (focus of control width,
    /// FR-VIS-181).
    pub activation_width: f64,
}

impl Default for SequenceDiagramOptions {
    fn default() -> Self {
        Self {
            sequence_numbers: false,
            activations: true,
            activation_width: 10.0,
        }
    }
}

/// An element placed on the diagram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneElement {
    /// Identifier referenced by connectors.
    pub id: String,
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width; autosized when absent (FR-VIS-149).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    /// Height; autosized when absent (FR-VIS-149).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    /// Z-order; lower values are drawn first. Ties keep the scene order,
    /// with System Boundaries behind other elements (FR-VIS-192).
    #[serde(default)]
    pub z: i32,
    /// `true` for an element embedded in another one on the diagram: no
    /// gradient and no shadow (FR-VIS-062, FR-VIS-071).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub embedded: bool,
    /// Per object appearance overrides.
    #[serde(default, skip_serializing_if = "is_default")]
    pub appearance: Appearance,
    /// Draw the element as a sequence lifeline: its notation as the head at
    /// the top of the bounds and a dashed stem down to the bottom
    /// (FR-VIS-178, FR-UML-179).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifeline: Option<Lifeline>,
    /// The element this one is embedded in (Port, Pin, exposed interface):
    /// an exposed interface is joined to it by a stem line (FR-VIS-162).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The content to draw.
    #[serde(flatten)]
    pub content: ElementContent,
}

/// The lifeline of a sequence diagram participant.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lifeline {
    /// Height of the head at the top of the bounds (`d-lifeline.png`:
    /// 50 px).
    pub head_height: f64,
}

impl Default for Lifeline {
    fn default() -> Self {
        Self { head_height: 50.0 }
    }
}

/// A Message of a sequence diagram (FR-UML-181).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneMessage {
    /// Optional identifier; note links may attach to it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Sender element id: a lifeline, Endpoint, Gate or fragment.
    pub source: String,
    /// Receiver element id.
    pub target: String,
    /// Vertical position of the message line.
    pub y: f64,
    /// Call, reply, create or delete.
    #[serde(default, skip_serializing_if = "is_default")]
    pub sort: MessageSort,
    /// A synchronous call: filled arrowhead; otherwise an open one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub synchronous: bool,
    /// The label: name and arguments, for example `getCart(id)`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Activation overrides.
    #[serde(default, skip_serializing_if = "is_default")]
    pub flags: ActivationFlags,
    /// Hide the label (FR-UML-199).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hide_label: bool,
    /// Offset of a moved label from its default position, y-down
    /// (FR-VIS-259).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_offset: Option<Point>,
    /// Appearance overrides.
    #[serde(default, skip_serializing_if = "is_default")]
    pub appearance: ConnectorAppearance,
    /// On a timing diagram: when the message is sent, on the time axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_time: Option<f64>,
    /// On a timing diagram: when the message is received; it ends on the
    /// receiver's line just before a change there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_time: Option<f64>,
}

impl SceneMessage {
    /// A call from `source` to `target` at `y`.
    pub fn new(source: impl Into<String>, target: impl Into<String>, y: f64) -> Self {
        Self {
            id: String::new(),
            source: source.into(),
            target: target.into(),
            y,
            sort: MessageSort::Call,
            synchronous: false,
            label: String::new(),
            flags: ActivationFlags::default(),
            hide_label: false,
            label_offset: None,
            appearance: ConnectorAppearance::default(),
            source_time: None,
            target_time: None,
        }
    }
}

/// A Communication diagram Message drawn along its link (FR-UML-221,
/// FR-UML-223): a short arrow parallel to the connector with the numbered
/// label beside it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkMessage {
    /// The label, numbered: `1.2: confirm()`.
    pub label: String,
    /// The message runs from the connector's target to its source.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reverse: bool,
    /// A synchronous call: filled arrowhead.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub synchronous: bool,
    /// A reply: dashed, with an open arrowhead.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reply: bool,
    /// Where it was moved from the middle of the link, in pixels, y down
    /// (`SX` and `-SY` of the Message's diagram link).
    #[serde(skip_serializing_if = "is_default")]
    pub offset: (i64, i64),
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// One end of a connector.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectorEnd {
    /// Role name (`LLT`/`LRT`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub role: String,
    /// Multiplicity (`LLB`/`LRB`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub multiplicity: String,
    /// End constraints such as `ordered`, shown in braces (`ILHS`/`IRHS`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub constraint: String,
    /// Navigability.
    #[serde(skip_serializing_if = "is_default")]
    pub navigability: Navigability,
    /// Qualifier, drawn in a small box on the element edge at this end
    /// (FR-VIS-170).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub qualifier: String,
}

/// Connector appearance overrides.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectorAppearance {
    /// Line colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// Line width, 1 to 5 (FR-VIS-235).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
}

/// Horizontal alignment of the lines of a connector label within its box
/// (the stored `ALN` of a label: 0 left, 1 centre, 2 right).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelAlign {
    /// Lines start at the left of the box.
    Left,
    /// Lines are centred: what Enterprise Architect 17.2 writes for a new
    /// label, and how it draws a label without stored settings.
    #[default]
    Centre,
    /// Lines end at the right of the box.
    Right,
}

/// A connector between two elements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneConnector {
    /// Optional identifier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Connector type.
    pub kind: ConnectorKind,
    /// Source element id.
    pub source: String,
    /// Target element id.
    pub target: String,
    /// Line style.
    #[serde(default, skip_serializing_if = "is_default")]
    pub style: LineStyle,
    /// User line points.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waypoints: Vec<Point>,
    /// Stored source attach point as an offset from the source element's
    /// centre, y-down (FR-VIS-271); the centre when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_anchor: Option<Point>,
    /// Stored target attach point as an offset from the target element's
    /// centre, y-down; the centre when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_anchor: Option<Point>,
    /// Direction.
    #[serde(default, skip_serializing_if = "is_default")]
    pub direction: Direction,
    /// Connector name (`LMT`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Stereotypes (`LMB`); the type keyword is used when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// Guard condition, shown as `[guard]` (FR-VIS-265).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub guard: String,
    /// Items conveyed by an Information Flow.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conveyed: Vec<String>,
    /// Source end.
    #[serde(default, skip_serializing_if = "is_default")]
    pub source_end: ConnectorEnd,
    /// Target end.
    #[serde(default, skip_serializing_if = "is_default")]
    pub target_end: ConnectorEnd,
    /// Label texts replacing the defaults; an empty text hides the label.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<LabelSlot, String>,
    /// Offsets of moved labels from their default position, y-down
    /// (FR-VIS-259).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub label_offsets: BTreeMap<LabelSlot, Point>,
    /// Line alignment of labels that store one other than centred.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub label_align: BTreeMap<LabelSlot, LabelAlign>,
    /// Appearance overrides.
    #[serde(default, skip_serializing_if = "is_default")]
    pub appearance: ConnectorAppearance,
    /// Weight of a Control or Object Flow, shown as `{weight=n}`
    /// (FR-UML-130).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub weight: String,
    /// Triggers of a Transition, shown before the guard (FR-UML-151).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub trigger: String,
    /// Effect of a Transition, shown after a slash (FR-UML-151).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub effect: String,
    /// A State Transition: its `trigger [guard] /effect` label takes the
    /// name position instead of the guard position of flows.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transition: bool,
    /// The Class of an Association Class, joined to the middle of the line
    /// by a dashed line (FR-VIS-168).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub association_class: Option<String>,
    /// Communication Messages along the connector (FR-UML-221).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<LinkMessage>,
}

impl SceneConnector {
    /// A connector with defaults.
    pub fn new(kind: ConnectorKind, source: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            kind,
            source: source.into(),
            target: target.into(),
            style: LineStyle::Direct,
            waypoints: Vec::new(),
            source_anchor: None,
            target_anchor: None,
            direction: Direction::Unspecified,
            name: String::new(),
            stereotypes: Vec::new(),
            guard: String::new(),
            conveyed: Vec::new(),
            source_end: ConnectorEnd::default(),
            target_end: ConnectorEnd::default(),
            labels: BTreeMap::new(),
            label_offsets: BTreeMap::new(),
            label_align: BTreeMap::new(),
            appearance: ConnectorAppearance::default(),
            weight: String::new(),
            trigger: String::new(),
            effect: String::new(),
            transition: false,
            association_class: None,
            messages: Vec::new(),
        }
    }
}

impl SceneElement {
    /// An element at a position with automatic size.
    pub fn new(id: impl Into<String>, x: f64, y: f64, content: ElementContent) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            width: None,
            height: None,
            z: 0,
            embedded: false,
            appearance: Appearance::default(),
            lifeline: None,
            owner: None,
            content,
        }
    }

    /// This element with a fixed size.
    #[must_use]
    pub fn sized(mut self, width: f64, height: f64) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }
}

#[cfg(test)]
mod tests {
    use oa_notation::{ConnectorKind, ElementContent, ElementKind};

    use super::{DiagramScene, SceneConnector, SceneElement};

    #[test]
    fn scene_round_trips_through_json() {
        let mut scene = DiagramScene {
            name: "Demo".into(),
            ..DiagramScene::default()
        };
        scene.elements.push(SceneElement::new(
            "a",
            10.0,
            20.0,
            ElementContent::new(ElementKind::Class, "A"),
        ));
        scene.elements.push(
            SceneElement::new(
                "b",
                200.0,
                20.0,
                ElementContent::new(ElementKind::Class, "B"),
            )
            .sized(100.0, 80.0),
        );
        scene
            .connectors
            .push(SceneConnector::new(ConnectorKind::Association, "a", "b"));
        let json = scene.to_json().unwrap();
        let back = DiagramScene::from_json(&json).unwrap();
        assert_eq!(back, scene);
    }

    #[test]
    fn minimal_hand_written_scene_parses() {
        let scene = DiagramScene::from_json(
            r#"{
                "profile": "VP-B",
                "elements": [{"id": "a", "kind": "class", "name": "A", "x": 0, "y": 0}],
                "connectors": [{"kind": "generalization", "source": "a", "target": "a",
                                "style": "tree_vertical", "labels": {"middle_top": "x"}}]
            }"#,
        )
        .unwrap();
        assert_eq!(scene.elements[0].content.name, "A");
        assert_eq!(scene.connectors.len(), 1);
        assert!(scene.options.shapes.bold_names);
    }
}
