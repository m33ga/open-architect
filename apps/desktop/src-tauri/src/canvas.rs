//! The editing side of the diagram view: the geometry of the diagrams a
//! window shows, hit testing against it, the geometry of the selection and
//! the Toolbox pages (FR-DGM-217, FR-DGM-325 to FR-DGM-327).
//!
//! Every position comes from the [`oa_render::SceneLayout`] the renderer
//! produced together with the display list the canvas paints, so what the
//! user clicks is exactly what is drawn. The scene ids of that layout are
//! translated to model GUIDs with the [`oa_app::DiagramIndex`] of the same
//! projection, so the user interface only ever handles GUIDs.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

use oa_app::DiagramIndex;
use oa_geom::{Point, Rect};
use oa_notation::ProfileId;
use oa_render::{HandlePosition, Hit, HitOptions, LineEnd, Renderer, SceneLayout, element_handles};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::project::{BridgeError, BridgeErrorKind, BridgeResult};
use crate::wire::DisplayList;

/// A rendered diagram with what the canvas needs to edit it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RenderedDiagram {
    /// The display list to paint. When `patch` is set, its items and
    /// glyphs are left out: the patch says how to build them from the
    /// rendering the canvas has.
    pub list: DisplayList,
    /// The change from the rendering of revision `patch.base`, which the
    /// canvas asked for with `since`.
    pub patch: Option<crate::wire::DisplayPatch>,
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
    /// The projection the layout was rendered from, for edit previews and
    /// the next, incremental, projection.
    pub projection: oa_app::DiagramProjection,
    /// The display list sent to the canvas, which the next rendering is
    /// sent as a change from.
    pub sent: std::sync::Arc<DisplayList>,
    /// The profile override it was rendered with.
    pub profile: Option<ProfileId>,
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

    /// Runs `f` with a copy of the view of a diagram, outside the lock,
    /// for work that takes longer than a hit test.
    ///
    /// # Errors
    ///
    /// Fails when the diagram has not been rendered in this window.
    pub fn with_copy<R>(&self, diagram: &str, f: impl FnOnce(View) -> R) -> BridgeResult<R> {
        let view = self.with(diagram, Clone::clone)?;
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

/// A connector label slot as drawn (FR-VIS-255, FR-DGM-526).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LabelSlotName {
    /// Source role.
    SourceTop,
    /// Source multiplicity.
    SourceBottom,
    /// Name.
    MiddleTop,
    /// Stereotype, guard and constraints.
    MiddleBottom,
    /// Target role.
    TargetTop,
    /// Target multiplicity.
    TargetBottom,
    /// Source end stereotype and constraints.
    SourceExtra,
    /// Target end stereotype and constraints.
    TargetExtra,
}

impl From<oa_layout::LabelSlot> for LabelSlotName {
    fn from(s: oa_layout::LabelSlot) -> Self {
        use oa_layout::LabelSlot as L;
        match s {
            L::SourceTop => Self::SourceTop,
            L::SourceBottom => Self::SourceBottom,
            L::MiddleTop => Self::MiddleTop,
            L::MiddleBottom => Self::MiddleBottom,
            L::TargetTop => Self::TargetTop,
            L::TargetBottom => Self::TargetBottom,
            L::SourceExtra => Self::SourceExtra,
            L::TargetExtra => Self::TargetExtra,
        }
    }
}

impl From<LabelSlotName> for oa_layout::LabelSlot {
    fn from(s: LabelSlotName) -> Self {
        use LabelSlotName as N;
        match s {
            N::SourceTop => Self::SourceTop,
            N::SourceBottom => Self::SourceBottom,
            N::MiddleTop => Self::MiddleTop,
            N::MiddleBottom => Self::MiddleBottom,
            N::TargetTop => Self::TargetTop,
            N::TargetBottom => Self::TargetBottom,
            N::SourceExtra => Self::SourceExtra,
            N::TargetExtra => Self::TargetExtra,
        }
    }
}

/// What lies under a point of a diagram.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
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
        /// Which label.
        slot: LabelSlotName,
        /// Where it is drawn.
        rect: Box2,
    },
    /// The Quick Linker arrow of the one selected element (FR-DGM-303).
    QuickLinker {
        /// Element GUID.
        element: String,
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
    /// The Quick Linker arrow beside the upper right corner (FR-DGM-303).
    pub linker: Box2,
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
        // The arrow of a single selected element lies outside its border,
        // above everything else.
        if let [only] = scene.as_slice()
            && let Some(e) = self.layout.element(only)
            && linker_box(e.rect, handle_size(zoom)).contains(at)
        {
            return Some(CanvasHit::QuickLinker {
                element: self.element_guid(only)?.0,
            });
        }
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
            Hit::Label { connector, slot } => CanvasHit::Label {
                rect: self
                    .layout
                    .connector(&connector)?
                    .labels
                    .iter()
                    .find(|l| l.slot == slot)?
                    .rect
                    .into(),
                connector: self.connector_guid(&connector)?,
                slot: slot.into(),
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

    /// The element next to a selected one in a direction (FR-DGM-333):
    /// among the elements whose centre lies on that side, the nearest by
    /// distance along the direction plus twice the distance across it;
    /// moving left or right, a candidate above wins a tie. (dx, dy) is
    /// one of the four unit directions, y down.
    pub fn neighbour(&self, from: &str, dx: i32, dy: i32) -> Option<String> {
        let g = oa_model::Guid::parse(from).ok()?;
        let id = self.index.scene_id_of_element(&g)?;
        let start = self.layout.element(id)?.rect.center();
        let mut best: Option<(f64, f64, &str)> = None;
        for e in &self.layout.elements {
            if e.id == id {
                continue;
            }
            let c = e.rect.center();
            let (along, across) = (
                (c.x - start.x) * f64::from(dx) + (c.y - start.y) * f64::from(dy),
                (c.x - start.x) * f64::from(dy) + (c.y - start.y) * f64::from(dx),
            );
            if along <= 0.5 {
                continue;
            }
            let cost = along + 2.0 * across.abs();
            // Moving sideways, upward candidates first on equal cost.
            let tie = if dx == 0 { across } else { c.y - start.y };
            if best.is_none_or(|(b, t, _)| cost < b - 1e-9 || ((cost - b).abs() <= 1e-9 && tie < t))
            {
                best = Some((cost, tie, &e.id));
            }
        }
        best.and_then(|(_, _, id)| self.element_guid(id).map(|(g, _)| g))
    }

    /// The elements and connectors whose name contains `text`, ignoring
    /// case, elements first in reading order (top to bottom, then left to
    /// right), for Find in Diagram.
    pub fn find(&self, text: &str) -> Items {
        let needle = text.trim().to_lowercase();
        if needle.is_empty() {
            return Items::default();
        }
        let scene = &self.projection.scene;
        let mut elements: Vec<(f64, f64, String)> = scene
            .elements
            .iter()
            .filter(|e| e.content.name.to_lowercase().contains(&needle))
            .filter_map(|e| {
                let at = self.layout.element(&e.id)?.rect;
                Some((at.top(), at.left(), self.element_guid(&e.id)?.0))
            })
            .collect();
        elements.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        Items {
            elements: elements.into_iter().map(|(_, _, g)| g).collect(),
            connectors: scene
                .connectors
                .iter()
                .filter(|c| c.name.to_lowercase().contains(&needle))
                .filter_map(|c| self.connector_guid(&c.id))
                .collect(),
        }
    }

    /// The connector before or after a selected one in drawing order,
    /// wrapping around (FR-DGM-337).
    pub fn next_connector(&self, from: &str, forward: bool) -> Option<String> {
        let g = oa_model::Guid::parse(from).ok()?;
        let id = self.index.scene_id_of_connector(&g)?;
        let all: Vec<&str> = self
            .layout
            .connectors
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        let at = all.iter().position(|c| *c == id)?;
        let n = all.len();
        let next = if forward {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        self.connector_guid(all[next])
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
            linker: linker_box(e.rect, size).into(),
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

/// New bend points of a connector, in drawn order, for an edit preview.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
pub struct LinePoints {
    /// Connector GUID.
    pub connector: String,
    /// Bend points in drawn order.
    #[ts(type = "Array<[number, number]>")]
    pub points: Vec<[f64; 2]>,
}

/// A connector label moved by a drag, for an edit preview.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
pub struct LabelMove {
    /// Connector GUID.
    pub connector: String,
    /// The label as drawn.
    pub slot: LabelSlotName,
    /// Horizontal move in pixels.
    pub dx: f64,
    /// Vertical move in pixels, y down.
    pub dy: f64,
}

/// New bounds of a placed element, for an edit preview.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
pub struct PreviewObject {
    /// Element GUID.
    pub element: String,
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

/// What a drag preview is asked to show.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, TS)]
#[serde(default)]
pub struct PreviewRequest {
    /// Elements with new bounds.
    pub objects: Vec<PreviewObject>,
    /// Connectors with new bend points.
    pub lines: Vec<LinePoints>,
    /// Moved connector labels.
    pub labels: Vec<LabelMove>,
    /// Further group ids to draw: those an earlier preview of the same
    /// drag replaced, so the canvas keeps showing them.
    pub include: Vec<String>,
}

/// What a drag would commit, rendered exactly as the committed diagram
/// will be (FR-DGM-347): the moved or resized elements, the connectors
/// that follow them and the labels that make way for them.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditPreview {
    /// The display list of the changed items only, in the coordinates of
    /// the view's rendering (display list position (0, 0) is the diagram
    /// point `origin_x`, `origin_y` of that rendering).
    pub list: DisplayList,
    /// The diagram point drawn at display list position (0, 0).
    pub origin_x: f64,
    /// See `origin_x`.
    pub origin_y: f64,
    /// Group ids of the view's display list that the preview replaces;
    /// the canvas leaves them out while it shows the preview.
    pub replaces: Vec<String>,
}

impl View {
    /// Renders the items an edit changes as they would look after it:
    /// `objects` are elements with new bounds, `lines` connectors with
    /// new bend points; `include` are further scene ids to draw (those an
    /// earlier preview of the same drag replaced).
    ///
    /// # Errors
    ///
    /// Fails when the renderer cannot draw the changed scene.
    pub fn preview(
        mut self,
        renderer: &Renderer,
        request: &PreviewRequest,
    ) -> BridgeResult<EditPreview> {
        let PreviewRequest {
            objects,
            lines,
            labels,
            include,
        } = request;
        let mut ids: HashSet<String> = include.iter().cloned().collect();
        let mut areas: Vec<Rect> = Vec::new();
        for b in objects {
            let Ok(g) = oa_model::Guid::parse(&b.element) else {
                continue;
            };
            let Some(id) = self.index.scene_id_of_element(&g).map(str::to_owned) else {
                continue;
            };
            if let Some(old) = self.layout.element(&id) {
                areas.push(old.rect);
            }
            if let Some(el) = self
                .projection
                .scene
                .elements
                .iter_mut()
                .find(|e| e.id == id)
            {
                el.x = b.x;
                el.y = b.y;
                el.width = Some(b.w);
                el.height = Some(b.h);
            }
            areas.push(Rect::new(b.x, b.y, b.w, b.h));
            ids.insert(id);
        }
        for line in lines {
            let Ok(g) = oa_model::Guid::parse(&line.connector) else {
                continue;
            };
            let Some(id) = self.index.scene_id_of_connector(&g).map(str::to_owned) else {
                continue;
            };
            if let Some(c) = self
                .projection
                .scene
                .connectors
                .iter_mut()
                .find(|c| c.id == id)
            {
                c.style = oa_layout::LineStyle::CustomLine;
                c.waypoints = line.points.iter().map(|p| Point::new(p[0], p[1])).collect();
            }
            ids.insert(id);
        }
        for m in labels {
            let Ok(g) = oa_model::Guid::parse(&m.connector) else {
                continue;
            };
            let Some(id) = self.index.scene_id_of_connector(&g).map(str::to_owned) else {
                continue;
            };
            if let Some(c) = self
                .projection
                .scene
                .connectors
                .iter_mut()
                .find(|c| c.id == id)
            {
                let offset = c.label_offsets.entry(m.slot.into()).or_default();
                *offset = Point::new(offset.x + m.dx, offset.y + m.dy);
            }
            ids.insert(id);
        }
        // Lines attached to a changed element follow it; a label in its
        // default place makes way for an element moved over it.
        for c in &self.layout.connectors {
            let attached = ids.contains(&c.source) || ids.contains(&c.target);
            let crossed = c
                .labels
                .iter()
                .any(|l| areas.iter().any(|a| a.intersects(&l.rect)));
            if attached || crossed {
                ids.insert(c.id.clone());
            }
        }
        let origin = self.layout.origin;
        let (list, _) = renderer
            .render_subset(&self.projection.scene, self.profile, &ids, origin)
            .map_err(|error| {
                BridgeError::new(
                    BridgeErrorKind::Internal,
                    format!("The change cannot be previewed: {error}."),
                )
            })?;
        let mut replaces: Vec<String> = ids.into_iter().collect();
        replaces.sort();
        Ok(EditPreview {
            list: DisplayList::from(&list),
            origin_x: origin.x,
            origin_y: origin.y,
            replaces,
        })
    }
}

/// The Quick Linker arrow of an element: a square of twice the handle
/// size beside the upper right corner, clear of the corner handle.
pub fn linker_box(rect: Rect, handle: f64) -> Rect {
    let side = handle * 2.0;
    Rect::new(
        rect.right() + handle,
        rect.top() - side - handle * 0.25,
        side,
        side,
    )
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
    /// Stored element subtype that selects the notation (a pseudostate's
    /// kind, a Value Lifeline).
    #[ts(type = "number | null")]
    pub subtype: Option<i64>,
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

/// A Toolbox page by its identifier, from whichever diagram type has it,
/// for a page pinned in the Toolbox (FR-DGM-227).
pub fn toolbox_page(registry: &oa_notation::NotationRegistry, id: &str) -> Option<ToolPage> {
    std::iter::once(String::new())
        .chain(
            registry
                .metamodel()
                .diagram_types()
                .iter()
                .map(|t| t.name.clone()),
        )
        .flat_map(|t| toolbox(registry, &t))
        .find(|p| p.id == id)
}

/// What the Quick Linker offers (FR-DGM-304, FR-DGM-308).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct QuickLinks {
    /// Element types to create at the release point: the element tools of
    /// the diagram's Toolbox that some connector tool may join to the
    /// source. Empty when a target element is given.
    pub elements: Vec<Tool>,
    /// Connector tools that may join the source to the target type.
    pub connectors: Vec<Tool>,
}

/// The Quick Linker menus for a source element type, and for a target type
/// when one is known: data from the Toolbox pages of the diagram type and
/// the connection rules of the metamodel (decision D-07), so a language
/// adds Quick Linker entries by adding tools and rules.
pub fn quick_links(
    registry: &oa_notation::NotationRegistry,
    diagram_type: &str,
    source: &str,
    target: Option<&str>,
) -> QuickLinks {
    let pages = toolbox(registry, diagram_type);
    let mut connectors: Vec<Tool> = Vec::new();
    let mut elements: Vec<Tool> = Vec::new();
    for tool in pages.iter().flat_map(|p| p.tools.iter()) {
        let list = match tool.kind {
            ToolKind::Connector => &mut connectors,
            ToolKind::Element => &mut elements,
        };
        if !list
            .iter()
            .any(|t| t.type_name == tool.type_name && t.stereotype == tool.stereotype)
        {
            list.push(tool.clone());
        }
    }
    let joins = |c: &Tool, to: &str| {
        registry
            .metamodel()
            .check_connection(
                &c.type_name,
                c.stereotype.as_deref().unwrap_or(""),
                source,
                to,
            )
            .is_ok()
    };
    match target {
        Some(to) => QuickLinks {
            elements: Vec::new(),
            connectors: connectors.into_iter().filter(|c| joins(c, to)).collect(),
        },
        None => QuickLinks {
            elements: elements
                .into_iter()
                .filter(|e| connectors.iter().any(|c| joins(c, &e.type_name)))
                .collect(),
            connectors: Vec::new(),
        },
    }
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
                        subtype,
                        stereotype,
                    } => Tool {
                        id: item.id.clone(),
                        label: item.label.clone(),
                        icon: item.icon.clone(),
                        kind: ToolKind::Element,
                        type_name: element_type.clone(),
                        subtype: *subtype,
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
                        subtype: None,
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
