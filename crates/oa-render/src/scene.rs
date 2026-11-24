//! The diagram scene: the plain data input of the renderer.
//!
//! A scene is independent of the repository (`oa-app` maps repository data
//! into it). It is serialized as JSON for the `open-architect export
//! --scene` command and the showcase files under `tests/fidelity/scenes/`.

use std::collections::BTreeMap;

use oa_geom::Point;
use oa_layout::{LabelSlot, LineStyle};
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
    /// Visual profile; the renderer default (VP-D) when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileId>,
    /// Diagram options.
    pub options: DiagramOptions,
    /// Elements in drawing order (before z-order sorting).
    pub elements: Vec<SceneElement>,
    /// Connectors in drawing order.
    pub connectors: Vec<SceneConnector>,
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
    /// Margin around the content of an exported image (FR-VIS-303).
    pub margin: f64,
    /// Hide every connector label (FR-VIS-263).
    pub suppress_connector_labels: bool,
    /// Draw labels on an opaque paper-coloured box (FR-VIS-262).
    pub opaque_labels: bool,
    /// Image background; the profile paper colour when absent
    /// (FR-VIS-307 allows white for saved images).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Color>,
}

impl Default for DiagramOptions {
    fn default() -> Self {
        Self {
            shapes: ShapeOptions::default(),
            connectors: ConnectorOptions::default(),
            render_mode: RenderMode::Enhanced,
            frame: false,
            margin: 6.0,
            suppress_connector_labels: false,
            opaque_labels: false,
            background: None,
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
    /// The content to draw.
    #[serde(flatten)]
    pub content: ElementContent,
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
    /// Appearance overrides.
    #[serde(default, skip_serializing_if = "is_default")]
    pub appearance: ConnectorAppearance,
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
            appearance: ConnectorAppearance::default(),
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
