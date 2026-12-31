//! Projection of a stored diagram into the renderer's scene (D-05, D-07).
//!
//! The renderer works on plain data ([`DiagramScene`]); this module reads a
//! diagram, its placed elements and shown connectors from the repository
//! and maps them, with the metamodel of the notation registry, into that
//! data: element content with formatted feature compartments, per object
//! appearance overrides, z-order, connector ends, labels, stored bend
//! points, attach points and moved labels, and the diagram options.
//!
//! Stored diagram geometry is already y-down in `oa-model` (its codecs
//! negate EA's y values), so positions map one to one onto scene pixels.

use std::collections::{BTreeSet, HashMap};

use serde::Serialize;

use oa_geom::Point;
use oa_layout::{LabelSlot, LineStyle};
use oa_model::codec::{self, Colorref, LabelSlot as StoredSlot, LinkGeometry};
use oa_model::{
    Aggregation, Connector, ConnectorEnd as StoredEnd, ConstraintOwner, Diagram, DiagramLink,
    DiagramObject, Element, ElementId, Navigability as StoredNavigability, PackageId,
    StereotypeOwner, TagOwner,
};
use oa_notation::{
    Appearance, Color, Compartment, CompartmentKind, ConnectorKind, Direction, ElementContent,
    ElementKind, Feature, Navigability, NotationRegistry,
};
use oa_render::{
    ConnectorAppearance, ConnectorEnd, DiagramOptions, DiagramScene, LabelAlign, SceneConnector,
    SceneElement,
};
use oa_repo::{ChangeKind, ItemRef, ModelChange, ModelRead};

use crate::error::AppResult;
mod uml;

pub(crate) use uml::without_lifeline;

use crate::format::{
    self, AttributeDetail, FeatureOptions, ParameterDetail, attribute_line, grouped_by_stereotype,
    literal_line, operation_line, plain_notes,
};

/// A diagram projected into a renderable scene.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiagramProjection {
    /// The scene the renderer draws.
    pub scene: DiagramScene,
    /// What the projection could not show faithfully yet, one sentence
    /// each (element types without a native shape, connectors without
    /// notation, ends that are not on the diagram).
    pub approximations: Vec<String>,
}

/// The diagram level options that decide the scene content.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent diagram option of the baseline"
)]
struct Options {
    features: FeatureOptions,
    show_tags: bool,
    show_constraints: bool,
    show_notes: bool,
    use_alias: bool,
    show_foreign: bool,
    package_contents: bool,
}

impl Options {
    fn of(d: &Diagram) -> Self {
        let pdata = &d.options;
        let style = &d.style_ex;
        let flag = |list: &codec::KvList, key: &str| list.get_bool(key);
        let features = FeatureOptions {
            // HideQuals: "Show Qualifiers and Visibility Indicators" off.
            qualifiers: !flag(style, "HideQuals").unwrap_or(false),
            attribute_detail: if style.get_int("VisibleAttributeDetail") == Some(1) {
                AttributeDetail::NameOnly
            } else {
                AttributeDetail::NameAndType
            },
            parameter_detail: pdata
                .get_int("OpParams")
                .map_or(ParameterDetail::TypeOnly, ParameterDetail::from_code),
            return_type: flag(style, "ShowOpRetType").unwrap_or(true),
            stereotypes: !flag(pdata, "HideStereo").unwrap_or(false),
            guillemets: true,
            property_string: !flag(pdata, "HideProps").unwrap_or(false),
            suppress_brackets: flag(style, "SuppressBrackets").unwrap_or(false),
            scopes: [
                d.show_public,
                d.show_protected,
                d.show_private,
                flag(style, "AttPkg").unwrap_or(true),
            ],
        };
        Self {
            features,
            show_tags: flag(pdata, "ShowTags").unwrap_or(false),
            show_constraints: flag(pdata, "ShowCons").unwrap_or(false),
            show_notes: flag(style, "ShowNotes").unwrap_or(false),
            use_alias: flag(pdata, "UseAlias").unwrap_or(false),
            show_foreign: d.show_foreign,
            package_contents: d.show_package_contents,
        }
    }

    fn scene_options(d: &Diagram) -> DiagramOptions {
        let mut o = DiagramOptions::default();
        let pdata = &d.options;
        o.shapes.show_attributes = !pdata.get_bool("HideAtts").unwrap_or(false);
        o.shapes.show_operations = !pdata.get_bool("HideOps").unwrap_or(false);
        o.shapes.show_stereotypes = !pdata.get_bool("HideEStereo").unwrap_or(false);
        o.suppress_connector_labels = d.style_ex.get_bool("SuppConnectorLabels").unwrap_or(false);
        o
    }
}

#[expect(clippy::cast_precision_loss, reason = "diagram coordinates are small")]
fn px(v: i64) -> f64 {
    v as f64
}

/// The font overrides of a placement (FR-VIS-015). Enterprise Architect
/// 17.2 applies the size and the styles only together with a face:
/// `fontsz`, `bold`, `italic` and `ul` on their own change nothing. A
/// face without a size is drawn at 10 points.
fn element_font(s: &codec::Appearance) -> Appearance {
    let face = s.font.clone().filter(|f| !f.is_empty());
    let with_face = face.is_some();
    Appearance {
        font_family: face,
        font_size_pt: with_face.then(|| {
            s.font_size
                .filter(|z| *z > 0)
                .map_or(FACE_ONLY_SIZE_PT, tenths)
        }),
        font_bold: s.bold.filter(|_| with_face),
        font_italic: s.italic.filter(|_| with_face),
        font_underline: s.underline.filter(|_| with_face),
        ..Appearance::default()
    }
}

/// The size of an element font stored with a face and no size.
const FACE_ONLY_SIZE_PT: f64 = 10.0;

/// A stored `fontsz` (tenths of a point) in points.
#[expect(clippy::cast_precision_loss, reason = "font sizes are small")]
fn tenths(v: i64) -> f64 {
    v as f64 / 10.0
}

fn color(c: Colorref) -> Option<Color> {
    c.rgb().map(|(r, g, b)| Color::rgb(r, g, b))
}

/// The visibility symbol prefix of a role name (FR-VIS-264). The public
/// `+` shows only on diagrams that store `SPT=1` in `StyleEx`, which
/// Enterprise Architect 17.2 writes on a new diagram: the example model's
/// `Actual Organizations` diagram, without it, shows `member` where its
/// `Domain Modeling` diagram shows `+billing`.
fn role_text(end: &StoredEnd, public_scope: bool) -> String {
    if end.role.is_empty() {
        return String::new();
    }
    let symbol = match format::visibility(&end.access) {
        Some(oa_notation::Visibility::Public) if !public_scope => "",
        v => v.map_or("", oa_notation::Visibility::symbol),
    };
    format!("{symbol}{}", end.role)
}

fn navigability(end: &StoredEnd) -> Navigability {
    match end.navigability() {
        StoredNavigability::Navigable => Navigability::Navigable,
        StoredNavigability::NonNavigable => Navigability::NonNavigable,
        StoredNavigability::Unspecified => Navigability::Unspecified,
    }
}

fn direction(d: &oa_model::Direction) -> Direction {
    match d {
        oa_model::Direction::SourceToDestination => Direction::SourceToTarget,
        oa_model::Direction::DestinationToSource => Direction::TargetToSource,
        oa_model::Direction::BiDirectional => Direction::BiDirectional,
        oa_model::Direction::Unspecified | oa_model::Direction::Other(_) => Direction::Unspecified,
    }
}

/// The routing style of a link: the `Mode`, refined by `TREE` for the tree,
/// lateral and orthogonal styles EA stores as Mode 3 (research section 14.1).
fn line_style(link: &DiagramLink) -> LineStyle {
    match crate::exec::stored_line_style(link) {
        Some(codec::LineStyle::AutoRouting) => LineStyle::AutoRouting,
        Some(codec::LineStyle::Custom) => LineStyle::CustomLine,
        Some(codec::LineStyle::TreeVertical) => LineStyle::TreeVertical,
        Some(codec::LineStyle::TreeHorizontal) => LineStyle::TreeHorizontal,
        Some(codec::LineStyle::LateralVertical) => LineStyle::LateralVertical,
        Some(codec::LineStyle::LateralHorizontal) => LineStyle::LateralHorizontal,
        Some(codec::LineStyle::OrthogonalSquare) => LineStyle::OrthogonalSquare,
        Some(codec::LineStyle::OrthogonalRounded) => LineStyle::OrthogonalRounded,
        Some(codec::LineStyle::Direct | codec::LineStyle::Other(_)) | None => LineStyle::Direct,
    }
}

const fn layout_slot(slot: StoredSlot) -> LabelSlot {
    match slot {
        StoredSlot::SourceBottom => LabelSlot::SourceBottom,
        StoredSlot::SourceTop => LabelSlot::SourceTop,
        StoredSlot::MiddleTop => LabelSlot::MiddleTop,
        StoredSlot::MiddleBottom => LabelSlot::MiddleBottom,
        StoredSlot::TargetTop => LabelSlot::TargetTop,
        StoredSlot::TargetBottom => LabelSlot::TargetBottom,
        StoredSlot::Irhs => LabelSlot::TargetExtra,
        StoredSlot::Ilhs => LabelSlot::SourceExtra,
    }
}

/// The stored slot of a label drawn in slot (FR-DGM-526): the inverse of
/// the projection's mapping, with the ends swapped for a link that is drawn
/// from its stored target (`reversed`).
pub fn stored_label_slot(slot: LabelSlot, reversed: bool) -> StoredSlot {
    let slot = if reversed {
        match slot {
            LabelSlot::SourceTop => LabelSlot::TargetTop,
            LabelSlot::SourceBottom => LabelSlot::TargetBottom,
            LabelSlot::SourceExtra => LabelSlot::TargetExtra,
            LabelSlot::TargetTop => LabelSlot::SourceTop,
            LabelSlot::TargetBottom => LabelSlot::SourceBottom,
            LabelSlot::TargetExtra => LabelSlot::SourceExtra,
            middle => middle,
        }
    } else {
        slot
    };
    match slot {
        LabelSlot::SourceBottom => StoredSlot::SourceBottom,
        LabelSlot::SourceTop => StoredSlot::SourceTop,
        LabelSlot::MiddleTop => StoredSlot::MiddleTop,
        LabelSlot::MiddleBottom => StoredSlot::MiddleBottom,
        LabelSlot::TargetTop => StoredSlot::TargetTop,
        LabelSlot::TargetBottom => StoredSlot::TargetBottom,
        LabelSlot::TargetExtra => StoredSlot::Irhs,
        LabelSlot::SourceExtra => StoredSlot::Ilhs,
    }
}

/// Sign of a stored label offset's y value: y down, unlike the end offsets
/// of the same geometry string. Read y down, the 28 moved labels of the
/// sample files all move away from their line (multiplicities further
/// below, names further above); read y up they would all move toward and
/// across it (docs/decisions/0006-uml-coverage.md).
const LABEL_OFFSET_Y: f64 = 1.0;

/// Hidden labels and the offsets of moved labels (FR-VIS-259, FR-DGM-526).
fn labels(geometry: &LinkGeometry, all_hidden: bool, c: &mut SceneConnector) {
    for slot in StoredSlot::ALL {
        let target = layout_slot(slot);
        if all_hidden {
            c.labels.insert(target, String::new());
            continue;
        }
        let Some(label) = geometry.label(slot) else {
            continue;
        };
        if label.hidden() {
            c.labels.insert(target, String::new());
        }
        let align = match label.alignment() {
            Some(0) => Some(LabelAlign::Left),
            Some(2) => Some(LabelAlign::Right),
            _ => None,
        };
        if let Some(align) = align {
            c.label_align.insert(target, align);
        }
        let (ox, oy) = label.offset();
        if ox != 0 || oy != 0 {
            c.label_offsets
                .insert(target, Point::new(px(ox), LABEL_OFFSET_Y * px(oy)));
        }
    }
}

fn anchor((x, y): (i64, i64)) -> Option<Point> {
    (x != 0 || y != 0).then(|| Point::new(px(x), px(y)))
}

/// Swaps the two ends of a scene connector, keeping what is drawn at each
/// element: used when the stored aggregate end is the source.
fn reversed(mut c: SceneConnector) -> SceneConnector {
    std::mem::swap(&mut c.source, &mut c.target);
    std::mem::swap(&mut c.source_end, &mut c.target_end);
    std::mem::swap(&mut c.source_anchor, &mut c.target_anchor);
    c.waypoints.reverse();
    c.direction = match c.direction {
        Direction::SourceToTarget => Direction::TargetToSource,
        Direction::TargetToSource => Direction::SourceToTarget,
        other => other,
    };
    let swap = |slot: LabelSlot| match slot {
        LabelSlot::SourceTop => LabelSlot::TargetTop,
        LabelSlot::SourceBottom => LabelSlot::TargetBottom,
        LabelSlot::SourceExtra => LabelSlot::TargetExtra,
        LabelSlot::TargetTop => LabelSlot::SourceTop,
        LabelSlot::TargetBottom => LabelSlot::SourceBottom,
        LabelSlot::TargetExtra => LabelSlot::SourceExtra,
        middle => middle,
    };
    c.labels = c.labels.into_iter().map(|(k, v)| (swap(k), v)).collect();
    c.label_offsets = c
        .label_offsets
        .into_iter()
        .map(|(k, v)| (swap(k), v))
        .collect();
    c.label_align = c
        .label_align
        .into_iter()
        .map(|(k, v)| (swap(k), v))
        .collect();
    c
}

/// Builds scenes for the diagrams of one model.
pub(crate) struct Projector<'a> {
    model: &'a dyn ModelRead,
    registry: &'a NotationRegistry,
}

/// What projecting one element needs besides the element itself.
struct ElementContext<'c> {
    diagram: &'c Diagram,
    options: &'c Options,
    elements: &'c HashMap<ElementId, Element>,
    /// Package names already read.
    packages: HashMap<PackageId, String>,
}

struct Placed<'d> {
    object: &'d DiagramObject,
    id: String,
}

/// How far Enterprise Architect 17.2 grows a diagram's owner frame past
/// an element outside it: right of the rightmost and below the lowest
/// (probe frames grown by elements right of, below and across their
/// stored rectangle, `docs/research/vis-measurements.md`, "Diagram
/// frames").
const OWNER_FRAME_GROW_RIGHT: f64 = 37.0;
const OWNER_FRAME_GROW_BOTTOM: f64 = 63.0;

/// Grows a diagram's owner frame over the elements outside its stored
/// rectangle, as Enterprise Architect 17.2 draws it without storing the
/// grown rectangle: to the leftmost element's left, past the rightmost
/// element's right and below the lowest element's bottom. Elements on the
/// owner's border (entry and exit points, ports, pins) do not grow it.
fn grow_owner_frame(
    scene: &mut DiagramScene,
    placed: &[Placed<'_>],
    elements: &HashMap<ElementId, Element>,
) {
    let Some(index) = scene
        .elements
        .iter()
        .position(|el| el.content.frames_diagram)
    else {
        return;
    };
    let owner = placed
        .iter()
        .find(|p| p.id == scene.elements[index].id)
        .map(|p| p.object.element);
    let frame = &scene.elements[index];
    let top = frame.y;
    let stored_right = frame.x + frame.width.unwrap_or(0.0);
    let stored_bottom = top + frame.height.unwrap_or(0.0);
    let (mut left, mut right, mut bottom) = (frame.x, stored_right, stored_bottom);
    for (other, p) in scene.elements.iter().zip(placed) {
        let on_border = elements
            .get(&p.object.element)
            .is_some_and(|e| e.parent == owner && uml::embedded_on_border(other.content.kind));
        if other.content.frames_diagram || on_border {
            continue;
        }
        let other_right = other.x + other.width.unwrap_or(0.0);
        let other_bottom = other.y + other.height.unwrap_or(0.0);
        left = left.min(other.x);
        if other_right > stored_right {
            right = right.max(other_right + OWNER_FRAME_GROW_RIGHT);
        }
        if other_bottom > stored_bottom {
            bottom = bottom.max(other_bottom + OWNER_FRAME_GROW_BOTTOM);
        }
    }
    let frame = &mut scene.elements[index];
    frame.x = left;
    frame.width = Some(right - left);
    frame.height = Some(bottom - top);
}

impl<'a> Projector<'a> {
    pub(crate) fn new(model: &'a dyn ModelRead, registry: &'a NotationRegistry) -> Self {
        Self { model, registry }
    }

    /// Projects one diagram.
    pub(crate) fn project(&self, d: &Diagram) -> AppResult<DiagramProjection> {
        let m = self.model;
        let options = Options::of(d);
        let mut approximations = Vec::new();
        let mut scene = DiagramScene {
            name: d.name.clone(),
            kind: Some(self.frame_kind(d)),
            // The diagram Theme of EA (StyleEx `Theme=`) is not mapped onto
            // the calibrated profiles yet, so the renderer default applies.
            profile: None,
            options: Options::scene_options(d),
            elements: Vec::new(),
            connectors: Vec::new(),
            messages: Vec::new(),
        };
        let mut objects = m.diagram_objects(d.id)?;
        let owner = self.framed_owner(d)?;
        if d.diagram_type.as_str() == "Sequence"
            && let Some(owner) = owner
        {
            // A framed sequence diagram is drawn without its own
            // Interaction, the image's frame standing for it
            // (`docs/research/sequence-storage.md`, section 5).
            objects.retain(|o| o.element != owner);
        }
        let mut elements: HashMap<ElementId, Element> = HashMap::new();
        for o in &objects {
            if let std::collections::hash_map::Entry::Vacant(slot) = elements.entry(o.element) {
                slot.insert(m.element(o.element)?);
            }
        }
        let placed: Vec<Placed<'_>> = objects
            .iter()
            .map(|o| Placed {
                object: o,
                id: format!("object-{}", o.id.0),
            })
            .collect();
        let mut ctx = ElementContext {
            diagram: d,
            options: &options,
            elements: &elements,
            packages: HashMap::new(),
        };
        for p in &placed {
            let e = &elements[&p.object.element];
            let mut el = self.element(&mut ctx, p, e)?;
            self.decorate(&ctx, p, &placed, e, &mut el)?;
            if owner == Some(e.id) && d.diagram_type.as_str() != "Sequence" {
                self.owner_frame(d, &scene, e, &mut el)?;
            }
            if el.content.kind == ElementKind::Placeholder {
                approximations.push(format!(
                    "{} `{}` is drawn as a placeholder: the {} notation is not implemented yet",
                    e.element_type, e.name, e.element_type
                ));
            }
            scene.elements.push(el);
        }
        grow_owner_frame(&mut scene, &placed, &elements);
        let mut links = HashMap::new();
        for link in m.diagram_links(d.id)? {
            if link.hidden {
                continue;
            }
            let c = m.connector(link.connector)?;
            if uml::is_message(&c) {
                // Messages are bound to their diagram, not linked to it
                // (research section 9.1); they are projected below.
                continue;
            }
            match self.connector(
                &link,
                &c,
                &placed,
                d.style_ex.get_bool("SPT").unwrap_or(false),
            )? {
                Ok(sc) => {
                    links.insert(c.id, sc.id.clone());
                    scene.connectors.push(sc);
                }
                Err(why) => approximations.push(why),
            }
        }
        self.diagram_extras(
            d,
            &placed,
            &elements,
            &links,
            &mut scene,
            &mut approximations,
        )?;
        Ok(DiagramProjection {
            scene,
            approximations,
        })
    }

    /// The owner a framed diagram (`StyleEx` `SF=1`) draws as its frame:
    /// the diagram's parent element, or for a diagram owned by a package
    /// the package's element twin.
    fn framed_owner(&self, d: &Diagram) -> AppResult<Option<ElementId>> {
        if d.style_ex.get_int("SF") != Some(1) {
            return Ok(None);
        }
        Ok(match d.parent {
            Some(parent) => Some(parent),
            None => self.model.package(d.package)?.element,
        })
    }

    /// Turns the placement of a framed diagram's owner into the diagram's
    /// frame, as Enterprise Architect 17.2 draws it: titled with the
    /// diagram's kind and name and showing the owner's regions. The image
    /// then has no frame of its own.
    fn owner_frame(
        &self,
        d: &Diagram,
        scene: &DiagramScene,
        e: &Element,
        el: &mut SceneElement,
    ) -> AppResult<()> {
        let mut content = ElementContent::new(el.content.kind, d.name.clone());
        content.keyword.clone_from(&scene.kind);
        content.frames_diagram = true;
        content.regions = oa_repo::partitions(&self.model.cross_references(&e.guid)?)
            .into_iter()
            .map(|p| oa_notation::Region {
                label: p.name,
                size: p.size,
            })
            .collect();
        el.content = content;
        Ok(())
    }

    /// The projection of `d` after `changes`, built from `previous` (its
    /// projection before them) when the changes only move, size, restyle
    /// or reorder placed elements and shown connectors of `d`: those are
    /// projected again, everything else is kept. `None` when any other
    /// change happened, or the diagram has messages (whose layout follows
    /// the lifelines), and the caller must project the whole diagram.
    pub(crate) fn update(
        &self,
        d: &Diagram,
        previous: &DiagramProjection,
        changes: &[ModelChange],
    ) -> AppResult<Option<DiagramProjection>> {
        if !previous.scene.messages.is_empty() {
            return Ok(None);
        }
        let mut objects_changed = BTreeSet::new();
        let mut links_changed = BTreeSet::new();
        for change in changes {
            match (change.kind, &change.item) {
                (ChangeKind::Updated, ItemRef::DiagramObject { diagram, id })
                    if *diagram == d.id =>
                {
                    objects_changed.insert(*id);
                }
                (ChangeKind::Updated, ItemRef::DiagramLink { diagram, id }) if *diagram == d.id => {
                    links_changed.insert(*id);
                }
                // Placements and links of other diagrams do not show here.
                (
                    _,
                    ItemRef::DiagramObject { diagram, .. } | ItemRef::DiagramLink { diagram, .. },
                ) if *diagram != d.id => {}
                _ => return Ok(None),
            }
        }
        let m = self.model;
        let mut projection = previous.clone();
        let objects = m.diagram_objects(d.id)?;
        let placed: Vec<Placed<'_>> = objects
            .iter()
            .map(|o| Placed {
                object: o,
                id: format!("object-{}", o.id.0),
            })
            .collect();
        if !objects_changed.is_empty() {
            let on_diagram: BTreeSet<ElementId> = objects.iter().map(|o| o.element).collect();
            let mut elements: HashMap<ElementId, Element> = HashMap::new();
            for p in placed
                .iter()
                .filter(|p| objects_changed.contains(&p.object.id))
            {
                let e = m.element(p.object.element)?;
                if let Some(parent) = e.parent.filter(|p| on_diagram.contains(p)) {
                    elements.insert(parent, m.element(parent)?);
                }
                elements.insert(e.id, e);
            }
            let options = Options::of(d);
            let mut ctx = ElementContext {
                diagram: d,
                options: &options,
                elements: &elements,
                packages: HashMap::new(),
            };
            for p in placed
                .iter()
                .filter(|p| objects_changed.contains(&p.object.id))
            {
                let e = &elements[&p.object.element];
                let mut el = self.element(&mut ctx, p, e)?;
                self.decorate(&ctx, p, &placed, e, &mut el)?;
                match projection.scene.elements.iter_mut().find(|s| s.id == p.id) {
                    // A placement that changed place in the z-order
                    // changes the order of the scene's elements.
                    Some(slot) if slot.z == el.z => *slot = el,
                    _ => return Ok(None),
                }
            }
        }
        if !links_changed.is_empty() {
            for link in m.diagram_links(d.id)? {
                if !links_changed.contains(&link.id) {
                    continue;
                }
                let c = m.connector(link.connector)?;
                if link.hidden || uml::is_message(&c) {
                    return Ok(None);
                }
                let Ok(sc) = self.connector(
                    &link,
                    &c,
                    &placed,
                    d.style_ex.get_bool("SPT").unwrap_or(false),
                )?
                else {
                    return Ok(None);
                };
                match projection
                    .scene
                    .connectors
                    .iter_mut()
                    .find(|s| s.id == sc.id)
                {
                    Some(slot) => *slot = sc,
                    None => return Ok(None),
                }
            }
        }
        Ok(Some(projection))
    }

    /// A scene with only the given placements of `d`, stored or not, for
    /// measuring their automatic sizes (FR-MCP-062, FR-MCP-065). Scene ids
    /// are the positions in `objects`.
    pub(crate) fn measurement_scene(
        &self,
        d: &Diagram,
        objects: &[DiagramObject],
    ) -> AppResult<DiagramScene> {
        let m = self.model;
        let options = Options::of(d);
        let mut elements: HashMap<ElementId, Element> = HashMap::new();
        for o in objects {
            if let std::collections::hash_map::Entry::Vacant(slot) = elements.entry(o.element) {
                slot.insert(m.element(o.element)?);
            }
        }
        let mut ctx = ElementContext {
            diagram: d,
            options: &options,
            elements: &elements,
            packages: HashMap::new(),
        };
        let mut scene = DiagramScene {
            name: d.name.clone(),
            kind: Some(self.frame_kind(d)),
            profile: None,
            options: Options::scene_options(d),
            elements: Vec::with_capacity(objects.len()),
            connectors: Vec::new(),
            messages: Vec::new(),
        };
        for (i, object) in objects.iter().enumerate() {
            let placed = Placed {
                object,
                id: i.to_string(),
            };
            let e = &elements[&object.element];
            scene.elements.push(self.element(&mut ctx, &placed, e)?);
        }
        Ok(scene)
    }

    fn frame_kind(&self, d: &Diagram) -> String {
        if let Some(extended) = d.extended_type() {
            // Extended diagrams: the requirement diagram has its own
            // keyword (FR-VIS-298); others show their type name.
            let ty = extended.rsplit("::").next().unwrap_or(extended);
            if ty.eq_ignore_ascii_case("Requirements") {
                return "req".to_owned();
            }
        }
        self.registry
            .metamodel()
            .diagram_type(d.diagram_type.as_str())
            .map_or_else(|| d.diagram_type.to_string(), |t| t.frame_kind.clone())
    }

    /// Stereotype names as diagrams show them: unqualified, without the
    /// profile (`«entity»`, not `«Profile::entity»`).
    fn stereotypes(&self, owner: StereotypeOwner, fallback: &str) -> AppResult<Vec<String>> {
        let mut list: Vec<String> = self
            .model
            .stereotypes(owner)?
            .iter()
            .map(|s| s.name().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        let name = fallback.rsplit("::").next().unwrap_or(fallback);
        if list.is_empty() && !name.is_empty() {
            return Ok(vec![name.to_owned()]);
        }
        // Enterprise Architect shows the first stereotype as the element
        // row spells it («service» for the profile's Service).
        if let Some(first) = list.first_mut()
            && first.eq_ignore_ascii_case(name)
        {
            name.clone_into(first);
        }
        Ok(list)
    }

    /// The stereotypes of an element that Enterprise Architect may draw as
    /// its built-in icons: those applied without a profile or from its own
    /// `EAUML` profile. A stereotype of the same name from another profile (`ICONIX::boundary`,
    /// `VHDL::entity`) is drawn as a keyword on the rectangle
    /// (`docs/research/sequence-storage.md`, section 5).
    fn icon_stereotypes(&self, e: &Element) -> AppResult<Vec<String>> {
        let list = self.model.stereotypes(StereotypeOwner::Element(e.id))?;
        if list.is_empty() {
            let name = e
                .stereotype
                .strip_prefix("EAUML::")
                .unwrap_or(&e.stereotype);
            return Ok(if name.contains("::") || name.is_empty() {
                Vec::new()
            } else {
                vec![name.to_owned()]
            });
        }
        Ok(list
            .iter()
            .filter(|s| s.fq_name().is_none_or(|fq| fq.starts_with("EAUML::")))
            .map(|s| s.name().to_owned())
            .collect())
    }

    fn package_name(
        &self,
        id: PackageId,
        cache: &mut HashMap<PackageId, String>,
    ) -> AppResult<String> {
        if let Some(name) = cache.get(&id) {
            return Ok(name.clone());
        }
        let name = self.model.package(id)?.name;
        cache.insert(id, name.clone());
        Ok(name)
    }

    fn element(
        &self,
        ctx: &mut ElementContext<'_>,
        placed: &Placed<'_>,
        e: &Element,
    ) -> AppResult<SceneElement> {
        let meta = self.registry.metamodel();
        let options = ctx.options;
        let object = placed.object;
        let stereotypes = self.stereotypes(StereotypeOwner::Element(e.id), &e.stereotype)?;
        let kind = self.notation(ctx, e, &self.icon_stereotypes(e)?);
        let name = if options.use_alias && !e.alias.is_empty() {
            e.alias.clone()
        } else {
            e.name.clone()
        };
        let mut content = ElementContent::new(kind, name);
        // An Interface drawn as a ball: Enterprise Architect stores
        // `Lollipop=1` in the placement's style.
        content.circle_notation =
            kind == ElementKind::Interface && object.style.0.get_bool("Lollipop") == Some(true);
        if kind == ElementKind::Placeholder {
            content.keyword = Some(e.element_type.to_string());
        }
        content.stereotypes = stereotypes;
        if kind == ElementKind::DataStore {
            // The shape draws «datastore» itself; the stereotype that makes
            // the Object a datastore is not repeated.
            content
                .stereotypes
                .retain(|s| !s.eq_ignore_ascii_case(oa_model::DATASTORE_STEREOTYPE));
        }
        // Enterprise Architect stores every interface as abstract but draws
        // its name upright; only other abstract classifiers are italic.
        content.is_abstract = e.is_abstract && e.element_type != oa_model::ElementType::Interface;
        if (uml::shows_classifier(kind) || uml::is_instance(e))
            && let Some(name) = self.classifier_name(ctx.elements, e)?
        {
            // A Part's multiplicity follows its type: `stock: Book[0..*]`.
            let multiplicity = e.multiplicity.trim();
            content.classifier = Some(if kind == ElementKind::Part && !multiplicity.is_empty() {
                format!("{name}[{multiplicity}]")
            } else if kind == ElementKind::Port && self.is_conjugated(e)? {
                format!("~{name}")
            } else {
                name
            });
        }
        // `(from Package)` for elements owned outside the diagram's package
        // when the diagram highlights foreign elements (`ShowForeign`). The
        // element twin of a package is owned by the parent package.
        if options.show_foreign && e.package != ctx.diagram.package {
            content.namespace = Some(self.package_name(e.package, &mut ctx.packages)?);
        }
        if matches!(
            kind,
            ElementKind::Note | ElementKind::Constraint | ElementKind::Text
        ) {
            content.notes = plain_notes(&e.notes);
            // Formatted notes keep their formatting (FR-VIS-189).
            if kind == ElementKind::Note && oa_notation::has_markup(&e.notes) {
                content.notes_rich = oa_notation::parse_rich(&e.notes);
            }
            if kind == ElementKind::Note {
                content.note_style =
                    oa_notation::NoteStyle::from_stored(e.style_ex.get_int("NS").unwrap_or(0));
            }
            if kind == ElementKind::Text && content.notes.is_empty() {
                content.notes.clone_from(&e.name);
            }
        }
        content.compartments = self.compartments(options, object, e, kind)?;
        let rect = object.rect;
        let mut el = SceneElement::new(placed.id.clone(), px(rect.left), px(rect.top), content);
        if rect.width() > 0 {
            el.width = Some(px(rect.width()));
        }
        if rect.height() > 0 {
            el.height = Some(px(rect.height()));
        }
        // `Sequence` is 1-based with the lowest value in front; the scene
        // draws lower z first.
        el.z = i32::try_from(-object.z_order).unwrap_or(i32::MIN);
        // Enterprise Architect 17.2 draws a Part inside its classifier flat
        // and without a shadow, but Ports and exposed interfaces on their
        // owner's border with the gradient and shadow of other elements.
        let owner_shown = e
            .parent
            .is_some_and(|parent| ctx.elements.contains_key(&parent));
        el.embedded = owner_shown
            && match kind {
                ElementKind::Part => true,
                ElementKind::Port
                | ElementKind::ProvidedInterface
                | ElementKind::RequiredInterface => false,
                _ => meta.needs_owner(e.element_type.as_str()),
            };
        el.appearance = Self::appearance(object, e);
        Ok(el)
    }

    /// Per object overrides (`ObjectStyle`) over the element's own colours
    /// (`t_object.Backcolor` and siblings); `-1` means the default.
    fn appearance(o: &DiagramObject, e: &Element) -> Appearance {
        let s = o.style.appearance();
        let pick = |object: Option<Colorref>, element: Colorref| {
            object.and_then(color).or_else(|| color(element))
        };
        let width = s
            .line_width
            .filter(|w| *w > 0)
            .or(Some(e.border_width).filter(|w| *w > 0));
        Appearance {
            fill: pick(s.fill, e.fill_color),
            line: pick(s.line_color, e.border_color),
            text: pick(s.font_color, e.font_color),
            line_width: width.map(px),
            ..element_font(&s)
        }
    }

    fn compartments(
        &self,
        options: &Options,
        o: &DiagramObject,
        e: &Element,
        kind: ElementKind,
    ) -> AppResult<Vec<Compartment>> {
        let m = self.model;
        let f = &options.features;
        let mut list = Vec::new();
        let rectangle = uml::has_feature_compartments(kind);
        if let Some(list) = self.behaviour_compartments(e, kind)? {
            return Ok(list);
        }
        if kind == ElementKind::Package {
            if options.package_contents
                && let Some(own) = e.twin_package()
            {
                list.push(self.package_contents(own)?);
            }
            return Ok(list);
        }
        if !rectangle {
            return Ok(list);
        }
        let mut attributes = m.attributes(e.id)?;
        attributes.sort_by_key(|a| a.position);
        // Enterprise Architect 17.2 shows every attribute of an
        // Enumeration as a literal, by name, where the attributes go
        // (FR-VIS-119), whatever its literal flag, stereotype or type.
        if kind == ElementKind::Enumeration {
            if !attributes.is_empty() {
                list.push(Compartment::new(
                    CompartmentKind::Literals,
                    attributes.iter().map(literal_line).collect(),
                ));
            }
        } else {
            // Enterprise Architect lists attributes and operations by name,
            // its default "Sort Features Alphabetically"; literals keep
            // their order.
            attributes.sort_by_cached_key(|a| a.name.to_lowercase());
            let attribute_lines = grouped_by_stereotype(
                attributes
                    .iter()
                    .filter(|a| f.shows_scope(&a.scope))
                    .map(|a| (a.stereotype.clone(), attribute_line(a, f)))
                    .collect(),
                f,
            );
            if !attribute_lines.is_empty() {
                list.push(Compartment::new(
                    CompartmentKind::Attributes,
                    attribute_lines,
                ));
            }
        }
        let mut operations = m.operations(e.id)?;
        operations.sort_by_key(|op| op.position);
        operations.sort_by_cached_key(|op| op.name.to_lowercase());
        let mut operation_lines = Vec::new();
        for op in operations.iter().filter(|op| f.shows_scope(&op.scope)) {
            let mut params = m.parameters(op.id)?;
            params.sort_by_key(|p| p.position);
            operation_lines.push((op.stereotype.clone(), operation_line(op, &params, f)));
        }
        let operation_lines = grouped_by_stereotype(operation_lines, f);
        if !operation_lines.is_empty() {
            list.push(Compartment::new(
                CompartmentKind::Operations,
                operation_lines,
            ));
        }
        let object_flag = |key: &str| o.style.0.get_bool(key);
        if object_flag("Tag").unwrap_or(options.show_tags) {
            let tags: Vec<Feature> = m
                .tagged_values(&TagOwner::Element(e.id))?
                .iter()
                .map(|t| Feature::new(None, format!("{} = {}", t.name, t.text())))
                .collect();
            if !tags.is_empty() {
                list.push(Compartment::new(CompartmentKind::Tags, tags));
            }
        }
        if object_flag("Constraint").unwrap_or(options.show_constraints) {
            let constraints: Vec<Feature> = m
                .constraints(ConstraintOwner::Element(e.id))?
                .iter()
                .map(|c| Feature::new(None, c.name.clone()))
                .collect();
            if !constraints.is_empty() {
                list.push(Compartment::new(CompartmentKind::Constraints, constraints));
            }
        }
        if options.show_notes && !e.notes.is_empty() {
            list.push(Compartment::new(
                CompartmentKind::Notes,
                vec![Feature::new(None, plain_notes(&e.notes))],
            ));
        }
        Ok(list)
    }

    /// The Package contents compartment (FR-VIS-137): nested packages, then
    /// elements, with their scope symbols.
    fn package_contents(&self, package: PackageId) -> AppResult<Compartment> {
        let m = self.model;
        let mut items = Vec::new();
        // Enterprise Architect 17.2 lists each child by name, ignoring
        // case, with its type's icon, its visibility (a Package's is
        // public) and abstract elements, Interfaces among them, in italics.
        let mut children = m.child_packages(package)?;
        children.sort_by_cached_key(|p| (p.position.unwrap_or(0), p.name.to_lowercase()));
        let child_twins: Vec<Option<ElementId>> = children.iter().map(|p| p.element).collect();
        for p in &children {
            items.push(Feature {
                kind: Some(ElementKind::Package),
                ..Feature::new(Some(oa_notation::Visibility::Public), p.name.clone())
            });
        }
        let mut elements = m.package_elements(package)?;
        elements.retain(|e| e.parent.is_none() && !child_twins.contains(&Some(e.id)));
        elements.retain(|e| e.twin_package().is_none());
        elements.sort_by_cached_key(|e| (e.position.unwrap_or(0), e.name.to_lowercase()));
        let meta = self.registry.metamodel();
        for e in &elements {
            items.push(Feature {
                is_abstract: e.is_abstract,
                kind: Some(meta.element_kind_for(e.element_type.as_str(), e.subtype)),
                ..Feature::new(format::visibility(&e.scope), e.name.clone())
            });
        }
        Ok(Compartment::new(CompartmentKind::Contents, items))
    }

    /// The placement of a connector end: the one whose `DUID` the link
    /// names, else the first placement of the element (research section
    /// 5.3: many stored `SOID`/`EOID` values match no placement).
    fn end<'p>(
        placed: &'p [Placed<'_>],
        element: ElementId,
        duid: Option<&str>,
    ) -> Option<&'p str> {
        let mut candidates = placed.iter().filter(|p| p.object.element == element);
        let first = candidates.clone().next();
        duid.and_then(|duid| candidates.find(|p| p.object.style.duid() == Some(duid)))
            .or(first)
            .map(|p| p.id.as_str())
    }

    fn connector_kind(&self, c: &Connector) -> Option<ConnectorKind> {
        let aggregate = |end: &StoredEnd| match end.aggregation {
            Aggregation::Composite => Some(ConnectorKind::Composition),
            Aggregation::Shared => Some(ConnectorKind::Aggregation),
            Aggregation::None | Aggregation::Other(_) => None,
        };
        let stereotype = c.stereotype.rsplit("::").next().unwrap_or_default();
        let base = self
            .registry
            .metamodel()
            .connector_type(c.connector_type.as_str())
            .and_then(|t| t.kind_for(stereotype));
        match base {
            Some(ConnectorKind::Association | ConnectorKind::Aggregation) => aggregate(&c.target)
                .or_else(|| aggregate(&c.source))
                .or(base),
            other => other,
        }
    }

    /// A shown connector, or the reason it cannot be drawn.
    fn connector(
        &self,
        link: &DiagramLink,
        c: &Connector,
        placed: &[Placed<'_>],
        public_scope: bool,
    ) -> AppResult<Result<SceneConnector, String>> {
        let Some(kind) = self.connector_kind(c) else {
            return Ok(Err(format!(
                "{} connector `{}` is not drawn: its notation is not implemented yet",
                c.connector_type, c.guid
            )));
        };
        let (Some(source), Some(target)) = (
            Self::end(placed, c.source.element, link.style.source_duid()),
            Self::end(placed, c.target.element, link.style.target_duid()),
        ) else {
            return Ok(Err(format!(
                "{} connector `{}` is not drawn: an end is not on the diagram",
                c.connector_type, c.guid
            )));
        };
        let mut sc = SceneConnector::new(kind, source, target);
        sc.id = format!("link-{}", link.id.0);
        sc.style = line_style(link);
        sc.waypoints = link
            .path
            .waypoints()
            .unwrap_or_default()
            .iter()
            .map(|p| Point::new(px(p.x), px(p.y)))
            .collect();
        sc.source_anchor = anchor(link.geometry.start_offset());
        sc.target_anchor = anchor(link.geometry.end_offset());
        sc.direction = direction(&c.direction);
        sc.name.clone_from(&c.name);
        let stereotypes = self.stereotypes(StereotypeOwner::Connector(c.id), &c.stereotype)?;
        // A stereotype that selects the notation is shown by its keyword.
        let keyword = oa_notation::ConnectorTypeDef::of(kind).keyword;
        sc.stereotypes = stereotypes
            .into_iter()
            .filter(|s| Some(s.to_ascii_lowercase().as_str()) != keyword)
            .collect();
        c.guard().clone_into(&mut sc.guard);
        uml::transition_labels(c, &mut sc);
        for (end, out) in [
            (&c.source, &mut sc.source_end),
            (&c.target, &mut sc.target_end),
        ] {
            let mut constraint = end.constraint.clone();
            if end.is_ordered {
                if !constraint.is_empty() {
                    constraint.push_str(", ");
                }
                constraint.push_str("ordered");
            }
            *out = ConnectorEnd {
                role: role_text(end, public_scope),
                multiplicity: end.multiplicity.clone(),
                constraint,
                navigability: navigability(end),
                qualifier: end.qualifier.clone(),
            };
        }
        labels(&link.geometry, link.style.labels_hidden(), &mut sc);
        sc.appearance = ConnectorAppearance {
            color: link
                .style
                .color()
                .and_then(color)
                .or_else(|| color(c.line_color)),
            width: link.style.width().filter(|w| *w > 0).map(px),
        };
        let aggregate_at_source = !matches!(c.source.aggregation, Aggregation::None)
            && matches!(c.target.aggregation, Aggregation::None);
        if matches!(
            kind,
            ConnectorKind::Aggregation | ConnectorKind::Composition
        ) && aggregate_at_source
        {
            sc = reversed(sc);
        }
        Ok(Ok(sc))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use oa_geom::Point;
    use oa_layout::LabelSlot;
    use oa_model::codec::{self, LabelSlot as StoredSlot, LinkGeometry, LinkStyle};
    use oa_notation::{ConnectorKind, Direction};
    use oa_render::SceneConnector;
    use proptest::prelude::*;

    use super::{LABEL_OFFSET_Y, labels, reversed};

    /// FR-VIS-015: an element's font size and styles count only with a
    /// face, as in Enterprise Architect 17.2.
    #[test]
    fn fr_vis_015_element_fonts_need_a_face() {
        let font =
            |style: &str| super::element_font(&codec::ObjectStyle::parse(style).appearance());
        let alone = font("fontsz=140;italic=1;ul=1;bold=0;");
        assert_eq!(alone, oa_notation::Appearance::default());
        let arial = font("font=Arial;fontsz=120;italic=1;ul=1;bold=0;");
        assert_eq!(arial.font_family.as_deref(), Some("Arial"));
        assert_eq!(arial.font_size_pt, Some(12.0));
        assert_eq!(
            (arial.font_bold, arial.font_italic, arial.font_underline),
            (Some(false), Some(true), Some(true))
        );
        let face_only = font("font=Arial;");
        assert_eq!(face_only.font_size_pt, Some(10.0));
    }

    /// FR-DGM-526: a drawn label maps back to the slot it is stored in.
    #[test]
    fn stored_label_slots_invert_the_projection() {
        for stored in StoredSlot::ALL {
            let drawn = super::layout_slot(stored);
            assert_eq!(super::stored_label_slot(drawn, false), stored);
        }
        assert_eq!(
            super::stored_label_slot(LabelSlot::SourceTop, true),
            StoredSlot::TargetTop
        );
        assert_eq!(
            super::stored_label_slot(LabelSlot::MiddleTop, true),
            StoredSlot::MiddleTop
        );
    }

    #[test]
    fn stored_label_offsets_and_hidden_labels() {
        let geometry = LinkGeometry::parse(
            "SX=0;SY=0;EX=0;EY=0;EDGE=2;$LLB=CX=18:CY=13:OX=-4:OY=4:HDN=0;LLT=;LMT=CX=27:CY=13:OX=0:OY=0:HDN=1;LMB=;LRT=;LRB=;IRHS=;ILHS=;",
        );
        let mut c = SceneConnector::new(ConnectorKind::Association, "a", "b");
        labels(&geometry, false, &mut c);
        assert_eq!(
            c.label_offsets.get(&LabelSlot::SourceBottom),
            Some(&Point::new(-4.0, 4.0 * LABEL_OFFSET_Y))
        );
        assert_eq!(c.labels.get(&LabelSlot::MiddleTop), Some(&String::new()));
        assert_eq!(c.labels.len(), 1);
        let mut all = SceneConnector::new(ConnectorKind::Association, "a", "b");
        labels(&geometry, true, &mut all);
        assert_eq!(all.labels.len(), 8);
        assert!(LinkStyle::parse("Mode=3;Hidden=1;").labels_hidden());
    }

    proptest! {
        /// Reversing twice gives the connector back, and once swaps every
        /// end property with its counterpart.
        #[test]
        fn reversing_is_an_involution(
            role in "[a-z]{0,5}",
            multiplicity in "[0-9*.]{0,4}",
            x in -50.0f64..50.0,
            y in -50.0f64..50.0,
            to_target in any::<bool>(),
        ) {
            let mut c = SceneConnector::new(ConnectorKind::Aggregation, "a", "b");
            c.source_end.role.clone_from(&role);
            c.target_end.multiplicity.clone_from(&multiplicity);
            c.source_anchor = Some(Point::new(x, y));
            c.waypoints = vec![Point::new(x, 0.0), Point::new(0.0, y)];
            c.direction = if to_target { Direction::SourceToTarget } else { Direction::Unspecified };
            c.labels = BTreeMap::from([(LabelSlot::SourceTop, "r".to_owned())]);
            c.label_offsets = BTreeMap::from([(LabelSlot::TargetBottom, Point::new(x, y))]);
            let once = reversed(c.clone());
            prop_assert_eq!(&once.source, "b");
            prop_assert_eq!(&once.target_end.role, &role);
            prop_assert_eq!(&once.source_end.multiplicity, &multiplicity);
            prop_assert_eq!(once.target_anchor, Some(Point::new(x, y)));
            prop_assert!(once.labels.contains_key(&LabelSlot::TargetTop));
            prop_assert!(once.label_offsets.contains_key(&LabelSlot::SourceBottom));
            prop_assert_eq!(reversed(once), c);
        }
    }
}
