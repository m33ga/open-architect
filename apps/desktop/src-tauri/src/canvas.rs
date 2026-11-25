//! The editing side of the diagram view: the geometry of the diagrams a
//! window shows, hit testing against it, the geometry of the selection and
//! the Toolbox pages (FR-DGM-217, FR-DGM-325 to FR-DGM-327).
//!
//! Every position comes from the [`oa_render::SceneLayout`] the renderer
//! produced together with the display list the canvas paints, so what the
//! user clicks is exactly what is drawn. The scene ids of that layout are
//! translated to model GUIDs with the [`oa_app::DiagramIndex`] of the same
//! projection, so the user interface only ever handles GUIDs.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use oa_app::DiagramIndex;
use oa_geom::{Point, Rect};
use oa_render::{HandlePosition, Hit, HitOptions, LineEnd, SceneLayout, element_handles};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::project::{BridgeError, BridgeErrorKind, BridgeResult};
use crate::wire::DisplayList;

/// A rendered diagram with what the canvas needs to edit it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RenderedDiagram {
    /// The display list to paint.
    pub list: DisplayList,
    /// The diagram point drawn at display list position (0, 0).
    pub origin_x: f64,
    /// See `origin_x`.
    pub origin_y: f64,
    /// Model revision the rendering shows; 0 for sample diagrams.
    pub revision: u32,
    /// `true` when the diagram belongs to a project open for editing.
    pub editable: bool,
    /// Stored diagram type, for the Toolbox; `null` for samples.
    pub diagram_type: Option<String>,
    /// GUID of the package or element that owns the diagram, where new
    /// elements are created (FR-DGM-248); `null` for samples.
    pub owner: Option<String>,
    /// Diagram name.
    pub name: String,
    /// What the drawing cannot show faithfully yet, one sentence each.
    pub approximations: Vec<String>,
}

/// The geometry of one rendered project diagram.
#[derive(Debug, Clone)]
pub struct View {
    /// Revision the geometry belongs to.
    pub revision: u32,
    /// Where everything was drawn.
    pub layout: SceneLayout,
    /// What the scene ids stand for.
    pub index: DiagramIndex,
}

/// The views of the project diagrams a window has rendered, by diagram
/// GUID.
#[derive(Debug, Default)]
pub struct ViewCache {
    views: Mutex<HashMap<String, View>>,
}

impl ViewCache {
    /// Stores the newest view of a diagram; an older revision never
    /// replaces a newer one.
    pub fn store(&self, diagram: &str, view: View) {
        let mut views = self.views.lock().unwrap_or_else(PoisonError::into_inner);
        if views
            .get(diagram)
            .is_none_or(|v| v.revision <= view.revision)
        {
            views.insert(diagram.to_owned(), view);
        }
    }

    /// Runs `f` with the view of a diagram.
    ///
    /// # Errors
    ///
    /// Fails when the diagram has not been rendered in this window.
    pub fn with<R>(&self, diagram: &str, f: impl FnOnce(&View) -> R) -> BridgeResult<R> {
        let views = self.views.lock().unwrap_or_else(PoisonError::into_inner);
        let view = views.get(diagram).ok_or_else(|| {
            BridgeError::new(
                BridgeErrorKind::NotFound,
                "The diagram is not shown any more. Open it again.",
            )
        })?;
        Ok(f(view))
    }

    /// Forgets every view, for example when the project closes.
    pub fn clear(&self) {
        self.views
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

/// A tracking handle of a selected element (FR-VIS-101).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Handle {
    /// Top left corner.
    TopLeft,
    /// Middle of the top edge.
    Top,
    /// Top right corner.
    TopRight,
    /// Middle of the right edge.
    Right,
    /// Bottom right corner.
    BottomRight,
    /// Middle of the bottom edge.
    Bottom,
    /// Bottom left corner.
    BottomLeft,
    /// Middle of the left edge.
    Left,
}

impl From<HandlePosition> for Handle {
    fn from(h: HandlePosition) -> Self {
        match h {
            HandlePosition::TopLeft => Self::TopLeft,
            HandlePosition::Top => Self::Top,
            HandlePosition::TopRight => Self::TopRight,
            HandlePosition::Right => Self::Right,
            HandlePosition::BottomRight => Self::BottomRight,
            HandlePosition::Bottom => Self::Bottom,
            HandlePosition::BottomLeft => Self::BottomLeft,
            HandlePosition::Left => Self::Left,
        }
    }
}

/// An end of a connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConnectorEndName {
    /// The source end.
    Source,
    /// The target end.
    Target,
}

/// What lies under a point of a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CanvasHit {
    /// An element; `package` is set when it is a package.
    Element {
        /// Element GUID (the package's element for a package).
        element: String,
        /// Package GUID when the element is a package.
        package: Option<String>,
    },
    /// The line of a connector.
    Connector {
        /// Connector GUID.
        connector: String,
        /// The segment that was hit, counted from the drawn source.
        segment: u32,
    },
    /// A connector label.
    Label {
        /// Connector GUID.
        connector: String,
    },
    /// A tracking handle of a selected element.
    Handle {
        /// Element GUID.
        element: String,
        /// Which handle.
        handle: Handle,
    },
    /// The end handle of a selected connector, in drawn order.
    LineEnd {
        /// Connector GUID.
        connector: String,
        /// Which end of the drawn line; see `ConnectorGeometry::reversed`.
        end: ConnectorEndName,
    },
    /// A bend point handle of a selected connector.
    BendPoint {
        /// Connector GUID.
        connector: String,
        /// Position in the drawn waypoint order.
        index: u32,
    },
}

/// A rectangle in diagram pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
pub struct Box2 {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

impl From<Rect> for Box2 {
    fn from(r: Rect) -> Self {
        Self {
            x: r.left(),
            y: r.top(),
            w: r.width(),
            h: r.height(),
        }
    }
}

/// A tracking handle square.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
pub struct HandleBox {
    /// Which handle.
    pub handle: Handle,
    /// Where it is drawn.
    pub rect: Box2,
}

/// The geometry of a selected element.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ElementGeometry {
    /// Element GUID.
    pub element: String,
    /// Package GUID when the element is a package.
    pub package: Option<String>,
    /// Stored element type.
    pub element_type: String,
    /// Bounds as drawn.
    pub rect: Box2,
    /// Smallest width and height (FR-VIS-151).
    pub min_width: f64,
    /// See `min_width`.
    pub min_height: f64,
    /// The eight tracking handles (FR-VIS-101).
    pub handles: Vec<HandleBox>,
}

/// The geometry of a selected connector.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorGeometry {
    /// Connector GUID.
    pub connector: String,
    /// Stored connector type.
    pub connector_type: String,
    /// The drawn line, from the drawn source to the drawn target.
    pub points: Vec<[f64; 2]>,
    /// The user line points in drawn order.
    pub waypoints: Vec<[f64; 2]>,
    /// GUID of the element at the drawn source.
    pub source: String,
    /// GUID of the element at the drawn target.
    pub target: String,
    /// `true` when the line is drawn from the stored target to the stored
    /// source (an aggregation stored at its source end).
    pub reversed: bool,
    /// Bounds of the labels.
    pub labels: Vec<Box2>,
}

/// Elements and connectors of a diagram, by GUID.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct Items {
    /// Element GUIDs, back to front.
    pub elements: Vec<String>,
    /// Connector GUIDs.
    pub connectors: Vec<String>,
}

/// The geometry of the selection.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
pub struct SelectionGeometry {
    /// Selected elements, back to front.
    pub elements: Vec<ElementGeometry>,
    /// Selected connectors.
    pub connectors: Vec<ConnectorGeometry>,
}

fn point(p: Point) -> [f64; 2] {
    [p.x, p.y]
}

impl View {
    fn element_guid(&self, scene_id: &str) -> Option<(String, Option<String>)> {
        self.index.object(scene_id).map(|o| {
            (
                o.element.to_string(),
                o.package.as_ref().map(ToString::to_string),
            )
        })
    }

    fn connector_guid(&self, scene_id: &str) -> Option<String> {
        self.index.link(scene_id).map(|l| l.connector.to_string())
    }

    /// Scene ids of selected element and connector GUIDs.
    fn scene_ids(&self, selected: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for guid in selected {
            let Ok(g) = oa_model::Guid::parse(guid) else {
                continue;
            };
            if let Some(id) = self.index.scene_id_of_element(&g) {
                out.push(id.to_owned());
            }
            if let Some(id) = self.index.scene_id_of_connector(&g) {
                out.push(id.to_owned());
            }
        }
        out
    }

    /// What lies under a diagram point.
    pub fn hit(&self, at: Point, zoom: f64, selected: &[String]) -> Option<CanvasHit> {
        let scene = self.scene_ids(selected);
        let zoom = zoom.max(0.05);
        let options = HitOptions {
            tolerance: 4.0 / zoom,
            handle_size: handle_size(zoom),
            selected: &scene,
        };
        Some(match self.layout.hit(at, &options)? {
            Hit::Element { element } => {
                let (element, package) = self.element_guid(&element)?;
                CanvasHit::Element { element, package }
            }
            Hit::Connector { connector, segment } => CanvasHit::Connector {
                connector: self.connector_guid(&connector)?,
                segment: u32::try_from(segment).unwrap_or(u32::MAX),
            },
            Hit::Label { connector, .. } => CanvasHit::Label {
                connector: self.connector_guid(&connector)?,
            },
            Hit::Handle { element, handle } => CanvasHit::Handle {
                element: self.element_guid(&element)?.0,
                handle: handle.into(),
            },
            Hit::LineEnd { connector, end } => CanvasHit::LineEnd {
                connector: self.connector_guid(&connector)?,
                end: match end {
                    LineEnd::Source => ConnectorEndName::Source,
                    LineEnd::Target => ConnectorEndName::Target,
                },
            },
            Hit::BendPoint { connector, index } => CanvasHit::BendPoint {
                connector: self.connector_guid(&connector)?,
                index: u32::try_from(index).unwrap_or(u32::MAX),
            },
        })
    }

    /// The front most element under a point, ignoring `except` (the
    /// elements being dragged), for drop and connection targets.
    pub fn element_at(&self, at: Point, except: &[String]) -> Option<ElementGeometry> {
        let except = self.scene_ids(except);
        let e = self.layout.element_at_except(at, &except)?;
        self.element_geometry(&e.id, 8.0)
    }

    /// GUIDs of the elements and connectors wholly inside a rectangle
    /// (FR-DGM-327).
    pub fn within(&self, rect: Rect) -> Items {
        Items {
            elements: self
                .layout
                .elements_within(rect)
                .into_iter()
                .filter_map(|id| self.element_guid(&id).map(|(g, _)| g))
                .collect(),
            connectors: self
                .layout
                .connectors_within(rect)
                .into_iter()
                .filter_map(|id| self.connector_guid(&id))
                .collect(),
        }
    }

    /// Every placed element and drawn connector, for "Select All"
    /// (FR-DGM-339).
    pub fn all(&self) -> Items {
        Items {
            elements: self
                .layout
                .elements
                .iter()
                .filter_map(|e| self.element_guid(&e.id).map(|(g, _)| g))
                .collect(),
            connectors: self
                .layout
                .connectors
                .iter()
                .filter_map(|c| self.connector_guid(&c.id))
                .collect(),
        }
    }

    fn element_geometry(&self, scene_id: &str, size: f64) -> Option<ElementGeometry> {
        let e = self.layout.element(scene_id)?;
        let o = self.index.object(scene_id)?;
        Some(ElementGeometry {
            element: o.element.to_string(),
            package: o.package.as_ref().map(ToString::to_string),
            element_type: o.element_type.clone(),
            rect: e.rect.into(),
            min_width: e.min_size.width,
            min_height: e.min_size.height,
            handles: element_handles(e.rect, size)
                .into_iter()
                .map(|(h, r)| HandleBox {
                    handle: h.into(),
                    rect: r.into(),
                })
                .collect(),
        })
    }

    /// The geometry of the selected elements and connectors, with handles
    /// sized for `zoom`.
    pub fn selection(&self, selected: &[String], zoom: f64) -> SelectionGeometry {
        let size = handle_size(zoom.max(0.05));
        let scene = self.scene_ids(selected);
        let mut out = SelectionGeometry::default();
        for e in &self.layout.elements {
            if scene.contains(&e.id)
                && let Some(g) = self.element_geometry(&e.id, size)
            {
                out.elements.push(g);
            }
        }
        for c in &self.layout.connectors {
            if !scene.contains(&c.id) {
                continue;
            }
            let (Some(link), Some(source), Some(target)) = (
                self.index.link(&c.id),
                self.element_guid(&c.source),
                self.element_guid(&c.target),
            ) else {
                continue;
            };
            out.connectors.push(ConnectorGeometry {
                connector: link.connector.to_string(),
                connector_type: link.connector_type.clone(),
                points: c.points.iter().copied().map(point).collect(),
                waypoints: c.waypoints.iter().copied().map(point).collect(),
                source: source.0,
                target: target.0,
                reversed: link.reversed,
                labels: c.labels.iter().map(|l| l.rect.into()).collect(),
            });
        }
        out
    }
}

/// Side of a tracking handle in diagram pixels: 8 screen pixels
/// (FR-VIS-102 default "Small") at any zoom.
pub fn handle_size(zoom: f64) -> f64 {
    8.0 / zoom
}

/// One tool of a Toolbox page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    /// Stable identifier.
    pub id: String,
    /// Label.
    pub label: String,
    /// Icon key.
    pub icon: String,
    /// `element` or `connector`.
    pub kind: ToolKind,
    /// Stored element or connector type.
    pub type_name: String,
    /// Stereotype applied on creation.
    pub stereotype: Option<String>,
    /// Aggregation set on a new connector's target end.
    pub aggregation: Option<String>,
    /// A new connector is directed from source to target.
    pub directed: bool,
}

/// What a tool creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ToolKind {
    /// An element.
    Element,
    /// A connector.
    Connector,
}

/// A Toolbox page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct ToolPage {
    /// Stable identifier.
    pub id: String,
    /// Title.
    pub name: String,
    /// Tools.
    pub tools: Vec<Tool>,
}

/// The Toolbox pages of a stored diagram type (FR-DGM-217).
pub fn toolbox(registry: &oa_notation::NotationRegistry, diagram_type: &str) -> Vec<ToolPage> {
    registry
        .toolboxes()
        .for_diagram(diagram_type)
        .into_iter()
        .map(|page| ToolPage {
            id: page.id.clone(),
            name: page.name.clone(),
            tools: page
                .items
                .iter()
                .map(|item| match &item.tool {
                    oa_notation::ToolKind::Element {
                        element_type,
                        stereotype,
                    } => Tool {
                        id: item.id.clone(),
                        label: item.label.clone(),
                        icon: item.icon.clone(),
                        kind: ToolKind::Element,
                        type_name: element_type.clone(),
                        stereotype: stereotype.clone(),
                        aggregation: None,
                        directed: false,
                    },
                    oa_notation::ToolKind::Connector {
                        connector_type,
                        stereotype,
                        aggregation,
                        directed,
                    } => Tool {
                        id: item.id.clone(),
                        label: item.label.clone(),
                        icon: item.icon.clone(),
                        kind: ToolKind::Connector,
                        type_name: connector_type.clone(),
                        stereotype: stereotype.clone(),
                        aggregation: aggregation.map(|a| {
                            match a {
                                oa_notation::EndAggregation::Shared => "shared",
                                oa_notation::EndAggregation::Composite => "composite",
                            }
                            .to_owned()
                        }),
                        directed: *directed,
                    },
                })
                .collect(),
        })
        .collect()
}
