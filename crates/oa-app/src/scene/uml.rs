//! The projection of the composite structure, activity, state machine and
//! interaction notations (milestone M5, docs/decisions/0006-uml-coverage.md):
//! notations chosen by stored subtype and analysis stereotype, fragment
//! operators, lifelines and diagram bound Messages, embedded elements and
//! their owners, state behaviours, run states, transition labels, notes
//! attached to connectors and Association Classes.
//!
//! Where the stored form is inferred rather than observed in a sample file
//! the function says so; the decision record lists every such case.

use std::collections::{HashMap, HashSet};

use oa_layout::MessageSort;
use oa_model::codec::{LabelSlot as StoredSlot, LinkGeometry};
use oa_model::{Connector, ConnectorId, Diagram, DiagramId, Element, ElementId};
use oa_notation::{Compartment, CompartmentKind, ElementKind, Feature, Side};
use oa_render::{Lifeline, LinkMessage, SceneConnector, SceneElement, SceneMessage};

use super::{ElementContext, LABEL_OFFSET_Y, Placed, Projector, px};
use crate::error::AppResult;

/// Interaction operators by `InteractionFragment` subtype (research
/// section 7.2; subtype 0 `alt` observed).
const OPERATORS: [&str; 12] = [
    "alt", "opt", "break", "par", "loop", "critical", "neg", "assert", "strict", "seq", "ignore",
    "consider",
];

/// Gap between Messages when a stored message has no position.
const MESSAGE_PITCH: f64 = 40.0;

/// `true` for connectors drawn as Messages rather than as lines between
/// their ends: sequence Messages and Communication Messages.
pub(super) fn is_message(c: &Connector) -> bool {
    matches!(c.connector_type.as_str(), "Sequence" | "Collaboration")
}

/// Kinds that show their classifier as `name : Classifier`.
pub(super) const fn shows_classifier(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Object
            | ElementKind::Node
            | ElementKind::Device
            | ElementKind::ExecutionEnvironment
            | ElementKind::Part
            | ElementKind::Lifeline
            | ElementKind::ObjectNode
            | ElementKind::CollaborationUse
            | ElementKind::Port
            | ElementKind::Pin
    )
}

/// `true` for an instance (an Object or a Lifeline), which shows its
/// classifier whatever notation draws it.
pub(super) fn is_instance(e: &Element) -> bool {
    matches!(e.element_type.as_str(), "Object" | "Sequence")
}

/// Kinds that list attributes, operations, tags and constraints in
/// compartments (FR-VIS-119).
pub(super) const fn has_feature_compartments(kind: ElementKind) -> bool {
    use ElementKind as K;
    matches!(
        kind,
        K::Class
            | K::Interface
            | K::Enumeration
            | K::DataType
            | K::PrimitiveType
            | K::Signal
            | K::Object
            | K::UseCase
            | K::Component
            | K::Node
            | K::Device
            | K::ExecutionEnvironment
            | K::Artifact
            | K::Requirement
            | K::Part
            | K::InformationItem
            | K::Placeholder
    )
}

/// Kinds that sit on their owner's border.
pub(super) const fn embedded_on_border(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Port
            | ElementKind::Pin
            | ElementKind::ProvidedInterface
            | ElementKind::RequiredInterface
            | ElementKind::ExpansionNode
            | ElementKind::EntryPoint
            | ElementKind::ExitPoint
    )
}

/// Kinds that never get a lifeline on a Sequence diagram.
pub(crate) const fn without_lifeline(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Note
            | ElementKind::Constraint
            | ElementKind::Text
            | ElementKind::Boundary
            | ElementKind::Package
            | ElementKind::CombinedFragment
            | ElementKind::InteractionUse
            | ElementKind::Continuation
            | ElementKind::MessageEndpoint
            | ElementKind::Gate
            | ElementKind::DiagramFrame
    )
}

/// Trigger and effect of a Transition (FR-UML-151): `PDATA1` holds the
/// trigger text (a community schema source), `PDATA3` the effect
/// [inferred]; the guard is `PDATA2`, as for flows.
pub(super) fn transition_labels(c: &Connector, sc: &mut SceneConnector) {
    if matches!(
        c.connector_type.as_str(),
        "StateFlow" | "ProtocolTransition"
    ) {
        sc.transition = true;
        c.pdata[0].trim().clone_into(&mut sc.trigger);
        c.pdata[2].trim().clone_into(&mut sc.effect);
    }
}

/// The side of `owner` nearest to the centre of `r` (FR-VIS-203).
fn nearest_side(owner: oa_model::codec::DiagramRect, r: oa_model::codec::DiagramRect) -> Side {
    let cx = i64::midpoint(r.left, r.right);
    let cy = i64::midpoint(r.top, r.bottom);
    let candidates = [
        ((cx - owner.left).abs(), Side::Left),
        ((cx - owner.right).abs(), Side::Right),
        ((cy - owner.top).abs(), Side::Top),
        ((cy - owner.bottom).abs(), Side::Bottom),
    ];
    candidates
        .into_iter()
        .min_by_key(|(d, _)| *d)
        .map_or(Side::Bottom, |(_, s)| s)
}

/// The side of `owner` whose border an element of `kind` stands on.
fn border_side(
    kind: ElementKind,
    owner: oa_model::codec::DiagramRect,
    r: oa_model::codec::DiagramRect,
) -> Side {
    match kind {
        ElementKind::ProvidedInterface | ElementKind::RequiredInterface => interface_side(owner, r),
        _ => nearest_side(owner, r),
    }
}

/// The side of `owner` an exposed interface stands on: its box runs
/// out from the owner's edge, so a wide box stands on the left or right
/// and a tall one on the top or bottom, on the side its centre lies
/// beyond. On a small owner such as a Port the box's centre can be nearer
/// another edge than the one it starts at.
fn interface_side(owner: oa_model::codec::DiagramRect, r: oa_model::codec::DiagramRect) -> Side {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w == h {
        return nearest_side(owner, r);
    }
    let centre = |a: i64, b: i64| i64::midpoint(a, b);
    if w > h {
        if centre(r.left, r.right) < centre(owner.left, owner.right) {
            Side::Left
        } else {
            Side::Right
        }
    } else {
        if centre(r.top, r.bottom) > centre(owner.top, owner.bottom) {
            Side::Bottom
        } else {
            Side::Top
        }
    }
}

/// `idref1=12;idref2=40;` of a Note linked to connectors.
fn note_refs(text: &str) -> Vec<ConnectorId> {
    text.split(';')
        .filter_map(|kv| kv.split_once('='))
        .filter(|(k, _)| k.starts_with("idref"))
        .filter_map(|(_, v)| v.trim().parse().ok())
        .map(ConnectorId)
        .collect()
}

/// The run state values of an Object (`@VAR;Variable=..;Value=..;Op=..;
/// @ENDVAR;`, research section 7.6) as `variable op value` lines.
fn run_state_lines(text: &str) -> Vec<Feature> {
    text.split("@ENDVAR;")
        .filter_map(|block| {
            let block = block.trim().strip_prefix("@VAR;")?;
            let kv = oa_model::codec::KvList::parse(block);
            let var = kv.get("Variable")?.to_owned();
            let value = kv.get("Value").unwrap_or_default();
            let op = kv.get("Op").filter(|o| !o.is_empty()).unwrap_or("=");
            Some(Feature::new(None, format!("{var} {op} {value}")))
        })
        .collect()
}

impl Projector<'_> {
    /// The notation of an element: by stored type and subtype, with the
    /// analysis stereotypes drawn as their icons (FR-VIS-166) on instances,
    /// and on Classes when the diagram uses stereotype icons (`ShowIcons`),
    /// and an instance of an Actor drawn as an Actor. `icons` are the
    /// stereotypes Enterprise Architect draws as icons (see
    /// `Projector::icon_stereotypes`).
    pub(super) fn notation(
        &self,
        ctx: &ElementContext<'_>,
        e: &Element,
        icons: &[String],
    ) -> ElementKind {
        let d = ctx.diagram;
        let meta = self.registry.metamodel();
        let kind = meta.element_kind_for(e.element_type.as_str(), e.subtype);
        // An Object or Lifeline whose classifier is an Actor is drawn as
        // an Actor figure with its `name :Actor` label below, on every
        // diagram (Enterprise Architect's "Close Account" sequence and
        // "Customer Order" communication diagrams).
        if matches!(kind, ElementKind::Object | ElementKind::Lifeline)
            && let Some(c) = e.classifier
        {
            let actor = match ctx.elements.get(&c) {
                Some(el) => el.element_type.as_str() == "Actor",
                None => self
                    .model
                    .element(c)
                    .is_ok_and(|el| el.element_type.as_str() == "Actor"),
            };
            if actor {
                return ElementKind::Actor;
            }
        }
        let honours = match kind {
            ElementKind::Object | ElementKind::Lifeline => true,
            ElementKind::Class => d.options.get_bool("ShowIcons").unwrap_or(true),
            _ => false,
        };
        if honours {
            for s in icons {
                match s.to_ascii_lowercase().as_str() {
                    "boundary" => return ElementKind::AnalysisBoundary,
                    "control" => return ElementKind::AnalysisControl,
                    "entity" => return ElementKind::AnalysisEntity,
                    _ => {}
                }
            }
        }
        if kind == ElementKind::Object && d.diagram_type.as_str() == "Activity" {
            // An Object on an activity diagram is an object node, drawn
            // with its name not underlined as Enterprise Architect does.
            return ElementKind::ObjectNode;
        }
        kind
    }

    /// The name of an element's classifier: `Classifier` (Ctrl+L), else the
    /// classifier GUID that Parts and Ports keep (research section 7.3).
    pub(super) fn classifier_name(
        &self,
        elements: &HashMap<ElementId, Element>,
        e: &Element,
    ) -> AppResult<Option<String>> {
        if let Some(c) = e.classifier {
            return Ok(Some(match elements.get(&c) {
                Some(el) => el.name.clone(),
                None => self.model.element(c)?.name,
            }));
        }
        for text in [&e.classifier_guid, &e.pdata[0]] {
            if let Ok(guid) = text.trim().parse()
                && let Some(el) = self.model.find_element(&guid)?
            {
                return Ok(Some(el.name));
            }
        }
        Ok(None)
    }

    /// Whether a Port is conjugated: its `isConjugated` custom property,
    /// which Enterprise Architect writes as `true` or `-1`. A conjugated
    /// Port shows its type as `~Type` (FR-VIS-161).
    pub(super) fn is_conjugated(&self, e: &Element) -> AppResult<bool> {
        Ok(conjugated(&self.model.cross_references(&e.guid)?))
    }

    /// The internal behaviours of a State (FR-VIS-177): its operations
    /// stereotyped `entry`, `do` or `exit` (or other internal triggers),
    /// listed as `kind / behaviour`. `None` for kinds without them.
    pub(super) fn behaviour_compartments(
        &self,
        e: &Element,
        kind: ElementKind,
    ) -> AppResult<Option<Vec<Compartment>>> {
        if kind != ElementKind::State {
            return Ok(None);
        }
        let mut operations = self.model.operations(e.id)?;
        operations.sort_by_key(|o| o.position);
        let items: Vec<Feature> = operations
            .iter()
            .map(|o| {
                let trigger = if o.stereotype.is_empty() {
                    "do"
                } else {
                    o.stereotype.as_str()
                };
                Feature::new(None, format!("{trigger} / {}", o.name))
            })
            .collect();
        Ok(Some(if items.is_empty() {
            Vec::new()
        } else {
            vec![Compartment::new(CompartmentKind::Behaviors, items)]
        }))
    }

    /// The stored label position of an embedded element or icon and the
    /// stored partitions of an element.
    fn stored_layout(
        &self,
        me: &Placed<'_>,
        e: &Element,
        kind: ElementKind,
        content: &mut oa_notation::ElementContent,
    ) -> AppResult<()> {
        // A moved or hidden label of an embedded element or icon: the
        // ObjectStyle `LBL` slot (research section 14.2), offsets read y
        // down like connector labels (decision 0006).
        if let Some(lbl) = me.object.style.0.get("LBL") {
            let slot = oa_model::codec::KvList::parse_with(lbl, ':');
            content.label_hidden = slot.get_bool("HDN").unwrap_or(false);
            let (ox, oy) = (
                slot.get_int("OX").unwrap_or(0),
                slot.get_int("OY").unwrap_or(0),
            );
            if ox != 0 || oy != 0 {
                content.label_offset = Some(oa_geom::Point::new(px(ox), LABEL_OFFSET_Y * px(oy)));
            }
            if let (Some(cx), Some(cy)) = (slot.get_int("CX"), slot.get_int("CY"))
                && cx > 0
                && cy > 0
            {
                content.label_size = Some(oa_geom::Size::new(px(cx), px(cy)));
            }
        }
        // The states and transitions of a timing diagram lifeline (see
        // oa_repo::StoredTimeline); the diagram sets the axis.
        if kind == ElementKind::Timeline {
            let stored = crate::timing::timeline(self.model, e)?;
            content.timeline = Some(oa_notation::Timeline {
                value: crate::timing::is_value_lifeline(e),
                states: stored.states,
                transitions: stored
                    .transitions
                    .into_iter()
                    .map(|tr| oa_notation::TimelineTransition {
                        time: tr.time,
                        state: tr.state,
                        event: tr.event,
                        time_constraint: tr.time_constraint,
                        duration_constraint: tr.duration_constraint,
                    })
                    .collect(),
                ..oa_notation::Timeline::default()
            });
        }
        // Combined Fragment operands, State regions and Loop, Conditional
        // and Expansion region partitions are stored as `t_xref` partitions
        // [inferred encoding, see oa_repo::xref] (FR-UML-118, FR-UML-121,
        // FR-UML-140, FR-UML-209, FR-UML-210).
        if matches!(
            kind,
            ElementKind::CombinedFragment | ElementKind::State | ElementKind::ActivityRegion
        ) {
            let stored = oa_repo::partitions(&self.model.cross_references(&e.guid)?);
            if !stored.is_empty() {
                content.regions = stored
                    .into_iter()
                    .map(|p| oa_notation::Region {
                        label: p.name,
                        size: p.size,
                    })
                    .collect();
            }
        }
        Ok(())
    }

    /// Whether the diagram shows elements owned by `e` inside it, other
    /// than those on its border: the Parts of a structured classifier.
    fn shows_parts(&self, ctx: &ElementContext<'_>, placed: &[Placed<'_>], e: &Element) -> bool {
        placed.iter().any(|p| {
            ctx.elements.get(&p.object.element).is_some_and(|c| {
                c.parent == Some(e.id)
                    && !embedded_on_border(
                        self.registry
                            .metamodel()
                            .element_kind_for(c.element_type.as_str(), c.subtype),
                    )
            })
        })
    }

    /// Notation details that depend on the subtype, the owner, the diagram
    /// type or other placements.
    pub(super) fn decorate(
        &self,
        ctx: &ElementContext<'_>,
        me: &Placed<'_>,
        placed: &[Placed<'_>],
        e: &Element,
        el: &mut SceneElement,
    ) -> AppResult<()> {
        let kind = el.content.kind;
        let content = &mut el.content;
        self.stored_layout(me, e, kind, content)?;
        match kind {
            ElementKind::CombinedFragment => {
                content.keyword = usize::try_from(e.subtype)
                    .ok()
                    .and_then(|i| OPERATORS.get(i))
                    .map(|&s| s.to_owned());
            }
            ElementKind::InteractionUse if content.name.is_empty() => {
                if let Some(name) = self.classifier_name(ctx.elements, e)? {
                    content.name = name;
                }
            }
            ElementKind::DiagramFrame => {
                if e.element_type.as_str() == "Interaction" {
                    content.keyword = Some("sd".to_owned());
                } else if let Ok(id) = e.pdata[0].trim().parse::<i64>()
                    && let Ok(target) = self.model.diagram(DiagramId(id))
                {
                    // A diagram frame shows the referenced diagram's kind
                    // and name (FR-VIS-193).
                    content.keyword = Some(self.frame_kind(&target));
                    if content.name.is_empty() {
                        content.name = target.name;
                    }
                }
            }
            ElementKind::Partition => {
                // A vertical lane has `VPartition=1` in its placement's
                // style; lanes are horizontal by default (FR-UML-127). The
                // example model's eight vertical lanes all have it and
                // NType 0.
                content.vertical = me.object.style.0.get_int("VPartition") == Some(1);
            }
            ElementKind::Action => {
                // A call behaviour Action references its behaviour as its
                // classifier (FR-UML-088) and shows the rake.
                if let Some(c) = e.classifier {
                    let target = match ctx.elements.get(&c) {
                        Some(t) => t.element_type.to_string(),
                        None => self.model.element(c)?.element_type.to_string(),
                    };
                    content.composite =
                        matches!(target.as_str(), "Activity" | "Interaction" | "StateMachine");
                }
            }
            ElementKind::State => {
                // A submachine State (classifier a StateMachine) or a
                // composite one (subtype 8, child diagram) shows the
                // composite sign (UML 2.5.1 14.3.4).
                content.composite = e.subtype == 8 || e.classifier.is_some();
                let contains = placed.iter().any(|p| {
                    ctx.elements
                        .get(&p.object.element)
                        .is_some_and(|c| c.parent == Some(e.id))
                });
                if contains && content.regions.is_empty() {
                    content.regions.push(oa_notation::Region::default());
                }
            }
            ElementKind::Class | ElementKind::Component | ElementKind::Node
                if self.shows_parts(ctx, placed, e) =>
            {
                // A structured classifier shows its Parts inside, under
                // its name and compartments.
                content.composite = true;
            }
            ElementKind::Object => {
                let lines = run_state_lines(&e.run_state);
                if !lines.is_empty() {
                    content
                        .compartments
                        .push(Compartment::new(CompartmentKind::RunState, lines));
                }
            }
            ElementKind::UseCase => {
                content.rectangle_notation = me.object.style.0.get_bool("UCRect").unwrap_or(false);
            }
            ElementKind::AnalysisBoundary
            | ElementKind::AnalysisControl
            | ElementKind::AnalysisEntity => {
                // The icon replaces the stereotype text.
                content.stereotypes.retain(|s| {
                    !matches!(
                        s.to_ascii_lowercase().as_str(),
                        "boundary" | "control" | "entity"
                    )
                });
            }
            _ => {}
        }
        if embedded_on_border(kind)
            && let Some(parent) = e.parent
            && let Some(owner) = placed.iter().find(|p| p.object.element == parent)
        {
            el.owner = Some(owner.id.clone());
            el.content.side = Some(border_side(kind, owner.object.rect, me.object.rect));
        }
        // A Lifeline element, and every instance on a communication
        // diagram, is named as a lifeline (not underlined).
        if e.element_type.as_str() == "Sequence"
            || (ctx.diagram.diagram_type.as_str() == "Collaboration" && is_instance(e))
        {
            el.content.participant = true;
        }
        if ctx.diagram.diagram_type.as_str() == "Sequence" && !without_lifeline(kind) {
            el.lifeline = Some(Lifeline::default());
        }
        Ok(())
    }

    /// Diagram bound Messages, Communication Messages, notes attached to
    /// connectors, Association Classes and the sequence diagram options.
    #[expect(clippy::too_many_lines, reason = "one pass per stored feature")]
    pub(super) fn diagram_extras(
        &self,
        d: &Diagram,
        placed: &[Placed<'_>],
        elements: &HashMap<ElementId, Element>,
        links: &HashMap<ConnectorId, String>,
        scene: &mut oa_render::DiagramScene,
        approximations: &mut Vec<String>,
    ) -> AppResult<()> {
        let seq = &mut scene.options.sequence;
        seq.sequence_numbers = d.options.get_bool("ShowSN").unwrap_or(false);
        seq.activations = !d.style_ex.get_bool("SuppressFOC").unwrap_or(false);
        let timing = d.diagram_type.as_str() == "Timing";
        if timing {
            // The lifelines share the diagram's time axis; the lowest one
            // carries the ruler.
            let axis = crate::timing::axis(d);
            let lowest = scene
                .elements
                .iter()
                .enumerate()
                .filter(|(_, el)| el.content.timeline.is_some())
                .max_by(|(_, a), (_, b)| {
                    (a.y + a.height.unwrap_or(0.0)).total_cmp(&(b.y + b.height.unwrap_or(0.0)))
                })
                .map(|(i, _)| i);
            for (i, el) in scene.elements.iter_mut().enumerate() {
                if let Some(t) = &mut el.content.timeline {
                    t.axis = axis.clone();
                    t.ruler = Some(i) == lowest;
                }
            }
        }

        // Connectors bound to this diagram (sequence and communication
        // Messages carry `DiagramID`, research section 9.1).
        let mut seen = HashSet::new();
        let mut bound: Vec<Connector> = Vec::new();
        for e in elements.values() {
            for c in self.model.element_connectors(e.id)? {
                if c.diagram == Some(d.id) && is_message(&c) && seen.insert(c.id) {
                    bound.push(c);
                }
            }
        }
        bound.sort_by_key(|c| (c.sequence, c.id.0));
        let mut message_ids = HashMap::new();
        let mut last_y: Option<f64> = None;
        // On a sequence diagram a Message is drawn where Enterprise
        // Architect draws it: from the order and the stored offsets, not
        // from the cached `PtStartY` (`docs/research/sequence-storage.md`).
        let sequence = d.diagram_type.as_str() == "Sequence";
        // A communication Message is drawn moved by the offset of its
        // diagram link, which Enterprise Architect keeps when the cached
        // `PDATA5` of the Message is stale (example model diagram 27).
        let moved: HashMap<ConnectorId, (i64, i64)> = if bound
            .iter()
            .any(|c| c.connector_type.as_str() == "Collaboration")
        {
            self.model
                .diagram_links(d.id)?
                .into_iter()
                .map(|l| (l.connector, l.geometry.start_offset()))
                .collect()
        } else {
            HashMap::new()
        };
        let drawn: HashMap<ConnectorId, i64> = if sequence {
            let calls: Vec<Connector> = bound
                .iter()
                .filter(|c| c.connector_type.as_str() == "Sequence")
                .cloned()
                .collect();
            let ys = crate::exec::drawn_ys(&calls, crate::exec::top_margin(d));
            calls.iter().map(|c| c.id).zip(ys).collect()
        } else {
            HashMap::new()
        };
        let mut first_message: HashMap<String, ConnectorId> = HashMap::new();
        let mut created: Vec<(String, f64)> = Vec::new();
        for c in &bound {
            let (Some(source), Some(target)) = (
                Self::end(placed, c.source.element, None),
                Self::end(placed, c.target.element, None),
            ) else {
                approximations.push(format!(
                    "{} message `{}` is not drawn: an end is not on the diagram",
                    c.connector_type, c.name
                ));
                continue;
            };
            if c.connector_type.as_str() == "Collaboration" {
                let label = format!("{}: {}", c.message_number(), c.message_label());
                let offset = moved
                    .get(&c.id)
                    .copied()
                    .unwrap_or_else(|| LinkGeometry::parse(&c.default_geometry).start_offset());
                let found = scene.connectors.iter_mut().find(|sc| {
                    (sc.source == source && sc.target == target)
                        || (sc.source == target && sc.target == source)
                });
                if let Some(sc) = found {
                    let reverse = sc.source == target;
                    sc.messages.push(LinkMessage {
                        label,
                        reverse,
                        synchronous: c.pdata[0] == "Synchronous",
                        reply: c.is_reply(),
                        offset,
                    });
                } else {
                    // No link joins the ends: the baseline draws the
                    // Message's own line between them.
                    let mut sc = SceneConnector::new(
                        oa_notation::ConnectorKind::Association,
                        source.to_owned(),
                        target.to_owned(),
                    );
                    sc.id = format!("message-link-{}", c.id.0);
                    sc.messages.push(LinkMessage {
                        label,
                        reverse: false,
                        synchronous: c.pdata[0] == "Synchronous",
                        reply: c.is_reply(),
                        offset,
                    });
                    scene.connectors.push(sc);
                }
                continue;
            }
            let y = if let Some(&y) = drawn.get(&c.id) {
                px(y)
            } else if c.start_point.1 == 0 {
                // No stored position: below the previous message
                // [inferred spacing].
                last_y.map_or(100.0, |y| y + MESSAGE_PITCH)
            } else {
                -px(c.start_point.1)
            };
            last_y = Some(y);
            for end in [source, target] {
                first_message.entry(end.to_owned()).or_insert(c.id);
            }
            if message_sort(c) == MessageSort::Create && first_message.get(target) == Some(&c.id) {
                created.push((target.to_owned(), y));
            }
            let mut m = SceneMessage::new(source, target, y);
            m.id = format!("message-{}", c.id.0);
            m.synchronous = c.pdata[0] == "Synchronous";
            m.sort = message_sort(c);
            m.label = c.message_label();
            if timing {
                (m.source_time, m.target_time) = crate::timing::message_times(c);
                // Timing messages show their name, with arguments only
                // when there are some (`timing-messagelabel.png` "Msg").
                if c.style_ex.get("paramvalues").unwrap_or_default().is_empty() {
                    m.label.clone_from(&c.name);
                }
            }
            let geometry = LinkGeometry::parse(&c.default_geometry);
            if let Some(label) = geometry.label(StoredSlot::MiddleTop) {
                m.hide_label = label.hidden();
                let (ox, oy) = label.offset();
                if ox != 0 || oy != 0 {
                    m.label_offset = Some(oa_geom::Point::new(px(ox), LABEL_OFFSET_Y * px(oy)));
                }
            }
            message_ids.insert(c.id, m.id.clone());
            scene.messages.push(m);
        }
        // A lifeline created by a Message: Enterprise Architect stores its
        // head at the top margin with the others and draws it centred on
        // the create message.
        for (id, y) in created {
            if let Some(el) = scene.elements.iter_mut().find(|el| el.id == id)
                && let Some(lifeline) = &el.lifeline
            {
                let top = y - lifeline.head_height / 2.0;
                if el.y < top {
                    let bottom = el.y + el.height.unwrap_or(0.0);
                    el.y = top;
                    el.height = Some((bottom - top).max(lifeline.head_height));
                }
            }
        }

        // Notes linked to connectors (Note subtype 1 or 2, research
        // section 7.2) get a note link to the connector's middle.
        for p in placed {
            let Some(e) = elements.get(&p.object.element) else {
                continue;
            };
            if e.element_type.as_str() != "Note" || !matches!(e.subtype, 1 | 2) {
                continue;
            }
            for id in note_refs(&e.pdata[3]) {
                if let Some(target) = links.get(&id).or_else(|| message_ids.get(&id)) {
                    scene.connectors.push(SceneConnector::new(
                        oa_notation::ConnectorKind::NoteLink,
                        p.id.clone(),
                        target.clone(),
                    ));
                }
            }
        }

        // Association Classes: a Class of subtype 17 names its association
        // in `PDATA4` (research section 7.2).
        for p in placed {
            let Some(e) = elements.get(&p.object.element) else {
                continue;
            };
            if e.element_type.as_str() != "Class" || e.subtype != 17 {
                continue;
            }
            let Ok(id) = e.pdata[3].trim().parse::<i64>() else {
                continue;
            };
            if let Some(link) = links.get(&ConnectorId(id))
                && let Some(sc) = scene.connectors.iter_mut().find(|sc| sc.id == *link)
            {
                sc.association_class = Some(p.id.clone());
            }
        }
        Ok(())
    }
}

/// What a Message does: [`Connector::is_reply`] marks a return,
/// `SubType` `New`/`Delete` the lifecycle.
fn message_sort(c: &Connector) -> MessageSort {
    if c.is_reply() {
        return MessageSort::Reply;
    }
    match c.subtype.trim().to_ascii_lowercase().as_str() {
        "new" | "create" => MessageSort::Create,
        "delete" | "destroy" => MessageSort::Delete,
        _ => MessageSort::Call,
    }
}

/// Whether cross references hold `isConjugated` set in a
/// `CustomProperties` row.
fn conjugated(xrefs: &[oa_repo::CrossReference]) -> bool {
    xrefs
        .iter()
        .filter(|x| x.name == "CustomProperties")
        .filter_map(|x| oa_model::codec::CustomProperties::parse(&x.description))
        .flat_map(|p| p.items)
        .any(|p| {
            p.name == "isConjugated"
                && matches!(
                    p.value.trim().to_ascii_lowercase().as_str(),
                    "true" | "-1" | "1"
                )
        })
}

#[cfg(test)]
mod tests {
    use oa_model::ConnectorId;

    use oa_model::codec::DiagramRect;
    use oa_notation::{ElementKind, Side};

    use super::{border_side, conjugated, note_refs, run_state_lines};

    fn rect(left: i64, top: i64, right: i64, bottom: i64) -> DiagramRect {
        DiagramRect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn fr_vis_162_an_interface_on_a_port_stands_on_the_side_it_runs_out_of() {
        // Probe p-components: a 40 x 13 px provided interface right of a
        // 15 x 15 px Port, its centre nearer the Port's top than its right.
        let port = rect(165, 434, 180, 449);
        let provided = rect(180, 435, 220, 448);
        assert_eq!(
            border_side(ElementKind::ProvidedInterface, port, provided),
            Side::Right
        );
        let below = rect(166, 449, 179, 489);
        assert_eq!(
            border_side(ElementKind::RequiredInterface, port, below),
            Side::Bottom
        );
        let above = rect(166, 394, 179, 434);
        assert_eq!(
            border_side(ElementKind::ProvidedInterface, port, above),
            Side::Top
        );
        let left = rect(125, 435, 165, 448);
        assert_eq!(
            border_side(ElementKind::ProvidedInterface, port, left),
            Side::Left
        );
    }

    #[test]
    fn fr_vis_161_a_port_is_conjugated_by_its_custom_property() {
        let row = |value: &str| oa_repo::CrossReference {
            name: "CustomProperties".to_owned(),
            kind: "element property".to_owned(),
            description: format!(
                "@PROP=@NAME=isConjugated@ENDNAME;@TYPE=Boolean@ENDTYPE;@VALU={value}@ENDVALU;@PRMT=@ENDPRMT;@ENDPROP;"
            ),
            supplier: "<none>".to_owned(),
            behavior: String::new(),
        };
        assert!(conjugated(&[row("true")]));
        assert!(conjugated(&[row("-1")]));
        assert!(!conjugated(&[row("false")]));
        assert!(!conjugated(&[]));
    }

    #[test]
    fn fr_uml_270_run_state_lines() {
        let lines = run_state_lines(
            "@VAR;Variable=status;Value=online;Op==;@ENDVAR;@VAR;Variable=n;Value=5;Op=>=;@ENDVAR;",
        );
        let texts: Vec<&str> = lines.iter().map(|f| f.text.as_str()).collect();
        assert_eq!(texts, ["status = online", "n >= 5"]);
    }

    #[test]
    fn note_references_to_connectors() {
        assert_eq!(note_refs("idref1=54;"), [ConnectorId(54)]);
        assert_eq!(
            note_refs("idref1=3;idref2=40;"),
            [ConnectorId(3), ConnectorId(40)]
        );
        assert_eq!(note_refs("Yes"), Vec::<ConnectorId>::new());
    }
}
