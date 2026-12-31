//! Messages and the geometry of sequence diagrams (FR-UML-181 to
//! FR-UML-192, research section 9.1, decision 0006).
//!
//! A Message is stored the way EA stores it: a `t_connector` row of type
//! `Sequence` (or `Collaboration` on a communication diagram) bound to its
//! diagram by `DiagramID`, ordered by `SeqNo`, with no `t_diagramlinks`
//! row; on a sequence diagram `PtStartY`/`PtEndY` hold the line's y
//! (negative) and `PtStartX`/`PtEndX` the x of the activation edges.
//!
//! The vertical structure of a sequence diagram lives only in geometry: a
//! Message belongs to a Combined Fragment because its y lies inside the
//! fragment's rectangle, to an operand because it lies between the
//! operand's dividers. New Messages and interaction elements are appended
//! below what is there (inside a fragment when asked to) or inserted
//! between the Messages, pushing what follows down as Enterprise Architect
//! does; a deleted or moved Message pulls what followed it up. The layout
//! ([`layout`]) reads the structure back from the geometry and spaces it
//! the way the baseline's screenshots show (`exampleofasequencediagram.png`
//! and decision 0007): lifelines side by side with their heads at one
//! height, messages 35 px apart, fragments around the messages they hold.

#![allow(
    clippy::many_single_char_names,
    reason = "geometry code names elements, rectangles and coordinates x, d, c, e, r, y as the other executors do"
)]

use std::collections::HashMap;

use oa_model::codec::{DiagramRect, LabelBox, LabelSlot, LinkGeometry};
use oa_model::{
    Connector, ConnectorType, Diagram, DiagramId, DiagramObject, DiagramType, Direction, Element,
    ElementId, StereotypeOwner,
};
use oa_notation::ElementKind;
use oa_repo::StoredPartition;

use super::Exec;
use super::diagrams::auto_sizes;
use crate::command::{MessageKind, MessageSpec, Placement};
use crate::error::{AppError, AppResult};
use crate::refs::Ref;

/// Left margin of a laid out sequence diagram.
const LEFT: i64 = 30;
/// Top of the lifeline heads: Enterprise Architect's top margin of a
/// sequence diagram (`SeqTopMargin`) when the diagram does not set one.
const TOP: i64 = 50;
/// Height of a lifeline head (`d-lifeline.png`, the renderer's default).
pub(crate) const HEAD: i64 = 50;
/// Gap between the heads and the first message: Enterprise Architect
/// draws the first Message 85 px below the top margin.
const FIRST_GAP: i64 = FIRST_MESSAGE - HEAD;
/// Where Enterprise Architect draws the first Message, below the top
/// margin, when it is not moved (`docs/research/sequence-storage.md`).
const FIRST_MESSAGE: i64 = 85;
/// Gap between two messages (`exampleofasequencediagram.png`).
const PITCH: i64 = 35;
/// Drop of a self message from where it leaves to where it returns
/// (`oa_layout::SequenceOptions::self_drop`).
const SELF_DROP: i64 = 15;
/// Gap after a create message: the created head is centred on it.
const AFTER_CREATE: i64 = HEAD / 2 + 20;
/// Gap after a delete message: room for the cross 30 px below.
const AFTER_DELETE: i64 = 55;
/// Gap between something and a fragment, ref or continuation below it.
const BEFORE_BLOCK: i64 = 25;
/// First message below a fragment's top or an operand divider.
const INSIDE_FIRST: i64 = 35;
/// Last message to the operand divider below it.
const BEFORE_DIVIDER: i64 = 25;
/// Last message to the bottom of its fragment.
const FRAGMENT_TAIL: i64 = 25;
/// Bottom of a fragment, ref or continuation to the message below it.
const AFTER_BLOCK: i64 = 35;
/// Bottom of a fragment, ref or continuation to the next one.
const BLOCK_TO_BLOCK: i64 = 10;
/// Height of a ref (Interaction Use): the least that centres its name
/// below the `ref` tab, as the baseline's screenshots show it
/// (`interactionocc.png`, `d-interactionoccurrence.png`).
const USE_HEIGHT: i64 = 50;
/// Height of a Continuation.
const CONTINUATION_HEIGHT: i64 = 26;
/// Lifeline stems end this far below the last message or fragment.
const TAIL: i64 = 40;
/// Shortest lifeline (head and stem) of a diagram without messages.
const MIN_LIFELINE: i64 = 200;
/// Smallest gap between two lifeline heads.
const LANE_GAP: i64 = 40;
/// Room around a message label between two lifelines.
const LABEL_ROOM: f64 = 30.0;
/// Smallest height of a block or an operand that a removed Message
/// shrinks.
const MIN_BLOCK: i64 = 20;

/// Least room a dragged Message keeps below the Message before it (or
/// the heads).
const MIN_GAP: i64 = 10;
/// Fragment border beyond the lifelines it covers, per nesting level.
const FRAGMENT_PAD: i64 = 10;
/// Half the width of an activation bar.
const HALF_BAR: i64 = 5;

/// What an element is on a sequence diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// A participant with a lifeline.
    Lane,
    /// A Combined Fragment: holds messages, divided into operands.
    Fragment,
    /// An Interaction Use (`ref`).
    Use,
    /// A Continuation.
    Continuation,
    /// A lost or found message's end or a gate.
    Endpoint,
    /// Notes and everything else, kept beside the interaction.
    Other,
}

impl Role {
    const fn is_block(self) -> bool {
        matches!(self, Self::Fragment | Self::Use | Self::Continuation)
    }
}

/// The role of an element on a sequence diagram.
pub(crate) fn role(x: &Exec<'_>, e: &Element) -> Role {
    match e.element_type.as_str() {
        "InteractionFragment" => Role::Fragment,
        "InteractionOccurrence" => Role::Use,
        "InteractionState" => Role::Continuation,
        "MessageEndpoint" => Role::Endpoint,
        t => {
            let kind = x.notation.metamodel().element_kind_for(t, e.subtype);
            if crate::scene::without_lifeline(kind) || kind == ElementKind::Placeholder {
                Role::Other
            } else {
                Role::Lane
            }
        }
    }
}

/// The connector type of Messages on a diagram type, if it has Messages.
pub(crate) fn message_type(diagram_type: &DiagramType) -> Option<ConnectorType> {
    match diagram_type.as_str() {
        "Sequence" | "Timing" => Some(ConnectorType::Sequence),
        "Collaboration" | "Analysis" => Some(ConnectorType::Collaboration),
        _ => None,
    }
}

pub(crate) use crate::is_message_type;

/// The width of an element's head on a sequence diagram: Actors and the
/// analysis icons are narrower than rectangle heads (the screenshot's
/// 40 px actor, 50 px icons).
fn lane_width(x: &Exec<'_>, e: &Element, default: i64) -> i64 {
    let kind = x
        .notation
        .metamodel()
        .element_kind_for(e.element_type.as_str(), e.subtype);
    let icon = ["boundary", "control", "entity"]
        .iter()
        .any(|s| e.stereotype.eq_ignore_ascii_case(s));
    if kind == ElementKind::Actor {
        40
    } else if icon {
        50
    } else {
        default
    }
}

/// The top margin of a sequence diagram: its `StyleEx` `SeqTopMargin`,
/// 50 px when absent. Enterprise Architect draws the lifeline heads there.
pub(crate) fn top_margin(d: &Diagram) -> i64 {
    d.style_ex.get_int("SeqTopMargin").unwrap_or(TOP)
}

/// The y at which Enterprise Architect 17.2 draws each Message of a
/// sequence diagram, given in `SeqNo` order: the first at the top margin
/// plus 85, each next one 35 px below the one before, each moved by its
/// `PDATA5` `SY` (positive is up). The stored `PtStartY` is only a cache
/// that Enterprise Architect rewrites; fragments and other elements do not
/// move Messages (`docs/research/sequence-storage.md`, section 4).
pub(crate) fn drawn_ys(messages: &[Connector], margin: i64) -> Vec<i64> {
    let mut previous: Option<i64> = None;
    messages
        .iter()
        .map(|c| {
            let offset = LinkGeometry::parse(&c.default_geometry).sequence_offset();
            let y = previous.map_or(margin + FIRST_MESSAGE, |p| p + PITCH) - offset;
            previous = Some(y);
            y
        })
        .collect()
}

/// What a sequence diagram holds, read from the model.
struct Interaction {
    objects: Vec<DiagramObject>,
    elements: Vec<Element>,
    roles: Vec<Role>,
    /// Messages in `SeqNo` order.
    messages: Vec<Connector>,
    /// The top margin (see [`top_margin`]).
    margin: i64,
}

impl Interaction {
    fn read(x: &Exec<'_>, d: &Diagram) -> AppResult<Self> {
        let objects = x.model().diagram_objects(d.id)?;
        let elements: Vec<Element> = objects
            .iter()
            .map(|o| x.model().element(o.element))
            .collect::<Result<_, _>>()?;
        let roles = elements.iter().map(|e| role(x, e)).collect();
        let messages = bound_messages(x, d.id, &elements)?;
        Ok(Self {
            objects,
            elements,
            roles,
            messages,
            margin: top_margin(d),
        })
    }

    fn index_of(&self, element: ElementId) -> Option<usize> {
        self.objects.iter().position(|o| o.element == element)
    }

    fn lanes(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.objects.len()).filter(|&i| self.roles[i] == Role::Lane)
    }

    /// Bottom of the heads of the lifelines that start at the top.
    fn head_bottom(&self) -> i64 {
        self.lanes()
            .map(|i| self.objects[i].rect.top + HEAD)
            .min()
            .unwrap_or(self.margin + HEAD)
    }

    /// The y of every message, in order; missing ones 40 px apart as the
    /// projection draws them.
    fn message_ys(&self) -> Vec<i64> {
        drawn_ys(&self.messages, self.margin)
    }
}

/// The Messages bound to diagram `d` between the given elements.
fn bound_messages(x: &Exec<'_>, d: DiagramId, elements: &[Element]) -> AppResult<Vec<Connector>> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for e in elements {
        for c in x.model().element_connectors(e.id)? {
            if c.diagram == Some(d) && is_message_type(&c.connector_type) && seen.insert(c.id) {
                out.push(c);
            }
        }
    }
    out.sort_by_key(|c| (c.sequence, c.id.0));
    Ok(out)
}

/// The y one pitch above the first Message: Enterprise Architect measures
/// the first Message from the top margin, `FIRST_MESSAGE` below it.
const fn before_first(it: &Interaction) -> i64 {
    it.margin + FIRST_MESSAGE - PITCH
}

/// Moves what lies below `at` on a sequence diagram by `push` pixels (up
/// when negative), as a Message inserted or removed at `at` moves what
/// follows it in Enterprise Architect, whose Messages count their offsets
/// from the Message before: the Messages below `at`, the blocks and
/// message ends below it move; a block across it grows or shrinks in the
/// operand holding it; the lifelines stretch or shorten. Returns the new
/// heights of `it.messages` (`ys` moved); stores no Message.
fn push_below(
    x: &mut Exec<'_>,
    it: &Interaction,
    ys: &[i64],
    at: i64,
    push: i64,
) -> AppResult<Vec<i64>> {
    let moved = ys
        .iter()
        .map(|&y| if y > at { y + push } else { y })
        .collect();
    if push == 0 {
        return Ok(moved);
    }
    for (i, o) in it.objects.iter().enumerate() {
        let mut r = o.rect;
        match it.roles[i] {
            Role::Lane if r.bottom > at => {
                r.bottom = (r.bottom + push).max(r.top + MIN_LIFELINE.min(r.height()));
            }
            Role::Endpoint if i64::midpoint(r.top, r.bottom) > at => {
                r.top += push;
                r.bottom += push;
            }
            role if role.is_block() => {
                if r.top >= at {
                    r.top += push;
                    r.bottom += push;
                } else if r.bottom > at {
                    let height = if role == Role::Fragment {
                        resize_operand(x, &it.elements[i], r, at, push)?
                    } else {
                        (r.height() + push).max(MIN_BLOCK)
                    };
                    r.bottom = r.top + height;
                }
            }
            _ => {}
        }
        move_object(x, o, r)?;
    }
    Ok(moved)
}

/// Grows (or shrinks) the operand of fragment `e` (drawn at `rect`) that
/// holds `at` by `by` pixels; returns the fragment's new height.
fn resize_operand(
    x: &mut Exec<'_>,
    e: &Element,
    rect: DiagramRect,
    at: i64,
    by: i64,
) -> AppResult<i64> {
    let mut parts = partitions_of(x, e)?;
    if parts.is_empty() {
        return Ok((rect.height() + by).max(MIN_BLOCK));
    }
    let divs = dividers(&parts, rect.height());
    let mut sizes = operand_sizes(&divs, parts.len(), rect.height());
    let k = divs.iter().filter(|&&d| rect.top + d < at).count();
    sizes[k] = (sizes[k] + by).max(MIN_BLOCK);
    set_sizes(&mut parts, &sizes);
    x.w.set_partitions(e.id, &parts)?;
    Ok(sizes.iter().sum())
}

/// The heights of a fragment's `n` operands from its dividers.
fn operand_sizes(divs: &[i64], n: usize, height: i64) -> Vec<i64> {
    let mut sizes = Vec::with_capacity(n);
    let mut prev = 0;
    for k in 0..n {
        let end = divs.get(k).copied().unwrap_or(height);
        sizes.push(end - prev);
        prev = end;
    }
    sizes
}

/// The place among the Messages of `it` (other than `moving`) that a
/// Message put `before` or `after` another takes: the index, in
/// `others`, of the Message it goes in front of (`others.len()` for the
/// end).
fn slot_of(
    x: &Exec<'_>,
    it: &Interaction,
    d: &Diagram,
    others: &[usize],
    before: Option<&Ref>,
    after: Option<&Ref>,
) -> AppResult<Option<usize>> {
    let find = |r: &Ref| -> AppResult<usize> {
        let c = x.resolver().connector(r)?;
        others
            .iter()
            .position(|&m| it.messages[m].id == c.id)
            .ok_or_else(|| {
                AppError::invalid(format!(
                    "{} is not another Message of diagram {}; `before` and `after` name a                      Message of the same sequence diagram",
                    if c.name.is_empty() { c.guid.as_str() } else { c.name.as_str() },
                    d.name
                ))
            })
    };
    match (before, after) {
        (Some(_), Some(_)) => Err(AppError::invalid("give `before` or `after`, not both")),
        (Some(b), None) => Ok(Some(find(b)?)),
        (None, Some(a)) => Ok(Some(find(a)? + 1)),
        (None, None) => Ok(None),
    }
}

/// Where a Message goes in front of `others[slot]` (or after the last of
/// `others`) on a diagram drawn with Messages at `ys`, and how far it
/// pushes what follows: one pitch, the room a Message takes.
fn slot_y(
    it: &Interaction,
    ys: &[i64],
    others: &[usize],
    slot: usize,
    kind: MessageKind,
) -> (i64, i64) {
    let y = match (
        others.get(slot),
        slot.checked_sub(1).and_then(|p| others.get(p)),
    ) {
        (Some(&next), _) => ys[next],
        (None, Some(&last)) => ys[last] + pitch_after(message_kind(&it.messages[last])),
        (None, None) => before_first(it) + PITCH,
    };
    (y, pitch_after(kind))
}

/// The operand dividers of a fragment, as offsets below its top.
fn dividers(parts: &[StoredPartition], height: i64) -> Vec<i64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    let n = parts.len();
    for (i, p) in parts.iter().enumerate() {
        if i + 1 == n {
            break;
        }
        #[expect(clippy::cast_precision_loss, reason = "pixel sizes are small")]
        let share = (height as f64 - at) / (n - i) as f64;
        at += p.size.unwrap_or(share);
        #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
        out.push(at.round() as i64);
    }
    out
}

fn partitions_of(x: &Exec<'_>, e: &Element) -> AppResult<Vec<StoredPartition>> {
    Ok(oa_repo::partitions(&x.model().cross_references(&e.guid)?))
}

/// The y below which something new goes when it is appended at the top
/// level: below the last message and below every block.
fn append_y(it: &Interaction, ys: &[i64], block: bool, skip: &[usize]) -> i64 {
    let mut y = it.head_bottom() + if block { BEFORE_BLOCK } else { FIRST_GAP };
    if let (Some(&last), Some(c)) = (ys.last(), it.messages.last()) {
        let gap = if block {
            BEFORE_BLOCK
        } else {
            pitch_after(message_kind(c))
        };
        y = y.max(last + gap);
    }
    for i in 0..it.objects.len() {
        if it.roles[i].is_block() && !skip.contains(&i) {
            let gap = if block { BLOCK_TO_BLOCK } else { AFTER_BLOCK };
            y = y.max(it.objects[i].rect.bottom + gap);
        }
    }
    y
}

const fn pitch_after(kind: MessageKind) -> i64 {
    match kind {
        MessageKind::Create => AFTER_CREATE,
        MessageKind::Delete => AFTER_DELETE,
        _ => PITCH,
    }
}

/// What a stored Message does, as [`crate::scene`] draws it.
pub(crate) fn message_kind(c: &Connector) -> MessageKind {
    if c.is_reply() {
        return MessageKind::Reply;
    }
    match c.subtype.trim().to_ascii_lowercase().as_str() {
        "new" | "create" => MessageKind::Create,
        "delete" | "destroy" => MessageKind::Delete,
        _ if c.pdata[0] == "Asynchronous" => MessageKind::Asynchronous,
        _ => MessageKind::Synchronous,
    }
}

/// Stores a communication Message as Enterprise Architect 17.2 does
/// (`docs/research/sequence-storage.md`): its sequence number in `PDATA4`,
/// the reply mark in `StateFlags` (`IsReturn=true;`), and the link it is
/// drawn along in `SourceIsAggregate`, with its position beside that link
/// in `PDATA5`. Enterprise Architect draws a Message without a link as a
/// label only, so a link (an Association, as Enterprise Architect's example
/// model has) is made when none joins the ends on the diagram.
fn communication_message(
    x: &mut Exec<'_>,
    d: &Diagram,
    c: &mut Connector,
    reply: bool,
) -> AppResult<()> {
    c.pdata[3] = c.sequence.to_string();
    c.state_flags = format!("IsReturn={reply};");
    c.source.style.set("Navigable", "Non-Navigable");
    c.source.navigable_flag = Some(0);
    c.target.navigable_flag = Some(1);
    let objects = x.model().diagram_objects(d.id)?;
    let rect = |e: ElementId| {
        objects
            .iter()
            .find(|o| o.element == e)
            .map_or_else(DiagramRect::default, |o| o.rect)
    };
    let shown: Vec<_> = x
        .model()
        .diagram_links(d.id)?
        .into_iter()
        .filter(|l| !l.hidden)
        .map(|l| l.connector)
        .collect();
    let (s, t) = (c.source.element, c.target.element);
    let existing = x.model().element_connectors(s)?.into_iter().find(|l| {
        !is_message_type(&l.connector_type)
            && shown.contains(&l.id)
            && ((l.source.element, l.target.element) == (s, t)
                || (l.source.element, l.target.element) == (t, s))
    });
    let link = if let Some(link) = existing {
        link.id
    } else {
        let link = Connector::new(ConnectorType::Association, s, t);
        let id = x.w.insert_connector(&link)?;
        super::sync_links(x, id)?;
        id
    };
    c.set_message_link(link);
    // Enterprise Architect draws every Message on a link at the same spot
    // unless it is moved: each one after the first is moved 20 px (down
    // beside an upright link, up beside a level one), so the labels do
    // not overlap. Enterprise Architect keeps these offsets when it saves.
    let before = x
        .model()
        .element_connectors(s)?
        .iter()
        .filter(|m| m.diagram == Some(d.id) && m.message_link() == Some(link))
        .count();
    let edge = super::diagrams::edge_towards(rect(s), rect(t));
    let step = if matches!(
        edge,
        oa_model::codec::Edge::Top | oa_model::codec::Edge::Bottom
    ) {
        -MESSAGE_STEP
    } else {
        MESSAGE_STEP
    };
    #[expect(clippy::cast_possible_wrap, reason = "few Messages on one link")]
    let offset = step * before as i64;
    c.default_geometry = format!("SX=0;SY={offset};EX=0;EY={offset};EDGE={};", edge.code());
    Ok(())
}

/// How far each further Message on a communication link is moved.
const MESSAGE_STEP: i64 = 20;

/// Points a communication Message's stored edge (`EDGE` in its `PDATA5`
/// and in its link) the way its ends now face. Its offset keeps its size
/// and is turned around when the link turns between upright and level
/// (see [`communication_message`]).
pub(crate) fn point_message(
    x: &mut Exec<'_>,
    mut c: Connector,
    link: &oa_model::DiagramLink,
    edge: oa_model::codec::Edge,
) -> AppResult<()> {
    if c.connector_type != ConnectorType::Collaboration {
        return Ok(());
    }
    let upright = |e: Option<oa_model::codec::Edge>| {
        matches!(
            e,
            Some(oa_model::codec::Edge::Top | oa_model::codec::Edge::Bottom)
        )
    };
    let repoint = |g: &mut LinkGeometry| {
        if upright(g.edge()) != upright(Some(edge)) {
            let ((sx, sy), (ex, ey)) = (g.start_offset(), g.end_offset());
            g.set_offsets((sx, -sy), (ex, -ey));
        }
        g.set_edge(edge);
    };
    let mut geometry = LinkGeometry::parse(&c.default_geometry);
    if geometry.edge() != Some(edge) {
        repoint(&mut geometry);
        c.default_geometry = geometry.to_string();
        x.w.update_connector(&c)?;
    }
    let mut shown = link.clone();
    if shown.geometry.edge() != Some(edge) {
        repoint(&mut shown.geometry);
    }
    if shown != *link {
        x.w.update_diagram_link(&shown)?;
    }
    Ok(())
}

/// Makes room in fragment `f` (object index) for something at `y` that
/// needs `below` pixels under it, in operand `operand`: adds operands up
/// to it, grows the fragment and the fragments around it. Returns the y
/// at which the new item goes.
fn room_in_fragment(
    x: &mut Exec<'_>,
    it: &Interaction,
    ys: &[i64],
    f: usize,
    operand: usize,
    block: bool,
    height: i64,
) -> AppResult<i64> {
    let rect = it.objects[f].rect;
    let e = &it.elements[f];
    let mut parts = partitions_of(x, e)?;
    while parts.len() <= operand {
        parts.push(StoredPartition::default());
    }
    let divs = dividers(&parts, rect.height());
    // Content already in the fragment: messages and blocks inside it.
    let inside = |y: i64| y > rect.top && y < rect.bottom;
    let mut last_in_operand: Option<i64> = None;
    let op_top = |k: usize| {
        if k == 0 {
            rect.top
        } else {
            rect.top + divs.get(k - 1).copied().unwrap_or(rect.height())
        }
    };
    let op_bottom = |k: usize| divs.get(k).map_or(rect.bottom, |d| rect.top + d);
    for (m, &y) in ys.iter().enumerate() {
        let _ = m;
        if inside(y) {
            let k = divs.iter().filter(|&&d| rect.top + d < y).count();
            if k == operand {
                last_in_operand = Some(last_in_operand.map_or(y, |l: i64| l.max(y)));
            }
        }
    }
    for i in 0..it.objects.len() {
        if i != f && it.roles[i].is_block() {
            let r = it.objects[i].rect;
            if r.top > rect.top && r.bottom < rect.bottom {
                let k = divs.iter().filter(|&&d| rect.top + d < r.top).count();
                if k == operand {
                    last_in_operand =
                        Some(last_in_operand.map_or(r.bottom, |l: i64| l.max(r.bottom)));
                }
            }
        }
    }
    let start = op_top(operand);
    let first = INSIDE_FIRST;
    let y = match last_in_operand {
        Some(l) => l + if block { BEFORE_BLOCK } else { PITCH },
        None => start + if block { BEFORE_BLOCK } else { first },
    };
    // The operand must reach below the new item.
    let needed_bottom = y
        + height
        + if operand + 1 < parts.len() {
            BEFORE_DIVIDER
        } else {
            FRAGMENT_TAIL
        };
    let grow = (needed_bottom - op_bottom(operand)).max(0);
    if grow > 0 || parts.len() != partitions_of(x, e)?.len() {
        let sizes = operand_sizes(&divs, parts.len(), rect.height());
        set_sizes(&mut parts, &sizes);
        x.w.set_partitions(e.id, &parts)?;
    }
    if grow > 0 {
        // The operand grows and everything below it moves down: the
        // operands after it, the fragments around it, the Messages and
        // blocks that follow, as a Message inserted there pushes them in
        // Enterprise Architect.
        let moved = push_below(x, it, ys, op_bottom(operand) - 1, grow)?;
        store_ys(x, it, &moved)?;
    }
    Ok(y)
}

/// Stores operand sizes, top to bottom. Enterprise Architect gives every
/// operand its height, and the heights add up to the fragment's
/// (`docs/research/sequence-storage.md`).
#[expect(clippy::cast_precision_loss, reason = "pixel sizes are small")]
fn set_sizes(parts: &mut [StoredPartition], sizes: &[i64]) {
    for (k, p) in parts.iter_mut().enumerate() {
        p.size = sizes.get(k).map(|&s| s as f64);
    }
}

/// Gives the operands of a Combined Fragment placed at `height` equal
/// shares of it, when they have no sizes yet: Enterprise Architect stores a
/// height for every operand.
pub(crate) fn share_height(x: &mut Exec<'_>, e: &Element, height: i64) -> AppResult<()> {
    let mut parts = partitions_of(x, e)?;
    if e.element_type.as_str() != "InteractionFragment"
        || parts.is_empty()
        || parts.iter().any(|p| p.size.is_some())
    {
        return Ok(());
    }
    let n = i64::try_from(parts.len()).unwrap_or(1);
    let sizes: Vec<i64> = (0..n)
        .map(|k| height * (k + 1) / n - height * k / n)
        .collect();
    set_sizes(&mut parts, &sizes);
    Ok(x.w.set_partitions(e.id, &parts)?)
}

fn move_object(x: &mut Exec<'_>, o: &DiagramObject, rect: DiagramRect) -> AppResult<()> {
    if o.rect != rect {
        let mut moved = o.clone();
        moved.rect = rect;
        x.w.update_diagram_object(&moved)?;
    }
    Ok(())
}

/// Grows every lifeline so its stem reaches `bottom`.
fn stretch_lanes(x: &mut Exec<'_>, it: &Interaction, bottom: i64) -> AppResult<()> {
    for i in it.lanes() {
        let o = &it.objects[i];
        if o.rect.bottom < bottom {
            let mut r = o.rect;
            r.bottom = bottom;
            move_object(x, o, r)?;
        }
    }
    Ok(())
}

/// Where a new element goes on a sequence diagram, or `None` when the
/// ordinary placement applies (an explicit position, or an element that
/// is not part of the interaction).
/// Where a lifeline goes: right of the others with its head in line
/// with theirs, its stem reaching below everything placed (or at the x
/// it was dropped at).
fn lane_rect(
    x: &Exec<'_>,
    element: &Element,
    placement: &Placement,
    it: &Interaction,
    lanes: &[usize],
    lowest: Option<i64>,
    (width, height): (i64, i64),
) -> DiagramRect {
    let left = lanes
        .iter()
        .map(|&i| it.objects[i].rect.right + LANE_GAP)
        .max()
        .unwrap_or(LEFT);
    let width = placement
        .width
        .unwrap_or_else(|| lane_width(x, element, width));
    let bottom = lowest.map_or(it.margin + MIN_LIFELINE.max(height), |l| l + TAIL);
    let top = if placement.x.is_some() && placement.y.is_some() {
        lanes
            .iter()
            .map(|&i| it.objects[i].rect.top)
            .min()
            .unwrap_or(it.margin)
    } else {
        placement.y.unwrap_or(it.margin)
    };
    DiagramRect {
        left: placement.x.unwrap_or(left),
        top,
        right: placement.x.unwrap_or(left) + width,
        bottom: bottom.max(top + height),
    }
}

pub(crate) fn placement_rect(
    x: &mut Exec<'_>,
    d: &Diagram,
    element: &Element,
    placement: &Placement,
    (width, height): (i64, i64),
) -> AppResult<Option<DiagramRect>> {
    if d.diagram_type.as_str() != "Sequence" {
        return Ok(None);
    }
    // A lifeline dropped at a point keeps its x but, as in Enterprise
    // Architect, its head is in line with the others and its stem reaches
    // below the messages; other elements go exactly where they are put.
    let lane = role(x, element) == Role::Lane;
    if placement.x.is_some() && placement.y.is_some() && !lane {
        return Ok(None);
    }
    let it = Interaction::read(x, d)?;
    let ys = it.message_ys();
    let lanes: Vec<usize> = it.lanes().collect();
    let lowest = ys
        .iter()
        .copied()
        .chain(
            (0..it.objects.len())
                .filter(|&i| it.roles[i].is_block())
                .map(|i| it.objects[i].rect.bottom),
        )
        .max();
    match role(x, element) {
        Role::Lane => Ok(Some(lane_rect(
            x,
            element,
            placement,
            &it,
            &lanes,
            lowest,
            (width, height),
        ))),
        r @ (Role::Fragment | Role::Use | Role::Continuation) => {
            let h = match r {
                Role::Use => USE_HEIGHT,
                Role::Continuation => CONTINUATION_HEIGHT,
                _ => INSIDE_FIRST + FRAGMENT_TAIL,
            };
            let container = match &placement.inside {
                Some(inside) => {
                    let target = x.resolver().element(inside)?;
                    let Some(f) = it
                        .index_of(target.id)
                        .filter(|&i| it.roles[i] == Role::Fragment)
                    else {
                        return Err(AppError::invalid(format!(
                            "{} is not a Combined Fragment on diagram {}; a sequence diagram \
                             element can only be put inside a fragment",
                            target.name, d.name
                        )));
                    };
                    Some(f)
                }
                None => None,
            };
            let covered = covered_lanes(x, d, &it, &placement.covers)?;
            let (top, left, right) = if let Some(f) = container {
                let top =
                    room_in_fragment(x, &it, &ys, f, placement.operand.unwrap_or(0), true, h)?;
                let fr = x
                    .model()
                    .diagram_objects(d.id)?
                    .into_iter()
                    .find(|o| o.element == it.objects[f].element)
                    .map_or(it.objects[f].rect, |o| o.rect);
                (top, fr.left + FRAGMENT_PAD, fr.right - FRAGMENT_PAD)
            } else {
                let top = append_y(&it, &ys, true, &[]);
                let left = lanes
                    .iter()
                    .map(|&i| it.objects[i].rect.left)
                    .min()
                    .map_or(LEFT, |l| l - FRAGMENT_PAD);
                let right = lanes
                    .iter()
                    .map(|&i| it.objects[i].rect.right)
                    .max()
                    .map_or(LEFT + width, |r| r + FRAGMENT_PAD);
                (top, left, right)
            };
            // A ref or continuation over chosen lifelines spans just them.
            let (left, right) = match (
                covered.iter().map(|&i| it.objects[i].rect.left).min(),
                covered.iter().map(|&i| it.objects[i].rect.right).max(),
            ) {
                (Some(l), Some(r)) => (l - FRAGMENT_PAD, r + FRAGMENT_PAD),
                _ => (left, right),
            };
            let rect = DiagramRect {
                left: placement.x.unwrap_or(left),
                top: placement.y.unwrap_or(top),
                right: placement.x.unwrap_or(left) + placement.width.unwrap_or(right - left),
                bottom: placement.y.unwrap_or(top) + placement.height.unwrap_or(h),
            };
            let it = Interaction::read(x, d)?;
            stretch_lanes(x, &it, rect.bottom + TAIL)?;
            Ok(Some(rect))
        }
        Role::Endpoint | Role::Other => Ok(None),
    }
}

/// The lifelines (object indices) named by `covers`.
fn covered_lanes(
    x: &Exec<'_>,
    d: &Diagram,
    it: &Interaction,
    covers: &[Ref],
) -> AppResult<Vec<usize>> {
    covers
        .iter()
        .map(|r| {
            let e = x.resolver().element(r)?;
            it.index_of(e.id)
                .filter(|&i| it.roles[i] == Role::Lane)
                .ok_or_else(|| {
                    AppError::invalid(format!(
                        "{} is not a lifeline on diagram {}; a ref or continuation covers \
                         lifelines placed before it",
                        e.name, d.name
                    ))
                })
        })
        .collect()
}

/// Picks the diagram a Message between `source` and `target` belongs to.
fn message_diagram(
    x: &Exec<'_>,
    connector_type: &ConnectorType,
    spec: &MessageSpec,
    source: &Element,
    target: &Element,
) -> AppResult<Option<Diagram>> {
    if let Some(r) = &spec.diagram {
        let d = x.resolver().diagram(r)?;
        let objects = x.model().diagram_objects(d.id)?;
        for e in [source, target] {
            if !objects.iter().any(|o| o.element == e.id) {
                return Err(AppError::invalid(format!(
                    "{} is not on diagram {}; place both ends of a message on its diagram first",
                    e.name, d.name
                )));
            }
        }
        if message_type(&d.diagram_type).is_none() {
            return Err(AppError::invalid(format!(
                "{} is a {} diagram; messages belong to sequence, communication and timing \
                 diagrams",
                d.name, d.diagram_type
            )));
        }
        return Ok(Some(d));
    }
    let on_source: Vec<DiagramId> = x.model().diagrams_showing(source.id)?;
    let on_target: Vec<DiagramId> = x.model().diagrams_showing(target.id)?;
    let mut best: Option<Diagram> = None;
    for id in on_source.iter().filter(|id| on_target.contains(id)) {
        let d = x.model().diagram(*id)?;
        let _ = connector_type;
        if message_type(&d.diagram_type).is_some() && best.as_ref().is_none_or(|b| b.id.0 < d.id.0)
        {
            best = Some(d);
        }
    }
    Ok(best)
}

/// The call details Enterprise Architect keeps in a Message's `PDATA2`:
/// the return value (`void` when there is none). `params` (parameter
/// types) and `paramsDlg` (parameter names) come only from an operation the
/// Message is bound to, which Open Architect does not offer; the arguments
/// are `StyleEx` `paramvalues` (`docs/research/sequence-storage.md`).
fn call_text(spec: &MessageSpec) -> String {
    let value = spec.return_value.trim();
    format!("retval={};", if value.is_empty() { "void" } else { value })
}

/// Caches the line of a sequence diagram Message at height `y` the way
/// Enterprise Architect 17.2 writes it when it saves the diagram
/// (`docs/research/sequence-storage.md`): `PtStartX`/`PtEndX` at the
/// activation edges 5 px either side of the lifeline centres, a create
/// message ending at the side of the created head, a self message ending
/// 5 px further right and 15 px lower; `Start_Edge`/`End_Edge` 2 (right)
/// and 4 (left) in the direction the line points. Enterprise Architect
/// draws the line from the lifelines and the stored order, not from these
/// values.
fn set_message_line(c: &mut Connector, source: DiagramRect, target: DiagramRect, y: i64) {
    let sx = i64::midpoint(source.left, source.right);
    let tx = i64::midpoint(target.left, target.right);
    if c.source.element == c.target.element {
        c.start_point = (sx + HALF_BAR, -y);
        c.end_point = (sx + 2 * HALF_BAR, -(y + SELF_DROP));
        (c.start_edge, c.end_edge) = (2, 4);
        return;
    }
    let right = tx >= sx;
    let towards = if right { HALF_BAR } else { -HALF_BAR };
    let end_x = if message_kind(c) == MessageKind::Create {
        if right { target.left } else { target.right }
    } else {
        tx - towards
    };
    c.start_point = (sx + towards, -y);
    c.end_point = (end_x, -y);
    (c.start_edge, c.end_edge) = if right { (2, 4) } else { (4, 2) };
}

/// Creates a Message (see [`crate::Command::CreateMessage`]).
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "the fields of one command, stored as EA stores them"
)]
pub(crate) fn create_message(
    x: &mut Exec<'_>,
    connector_type: &ConnectorType,
    source: &Ref,
    target: &Ref,
    name: &str,
    stereotypes: &[String],
    notes: &str,
    spec: &MessageSpec,
    local: Option<&String>,
) -> AppResult<()> {
    if !is_message_type(connector_type) {
        return Err(AppError::invalid(format!(
            "a message is a Sequence (sequence and timing diagrams) or Collaboration \
             (communication diagrams) connector, not {connector_type}"
        )));
    }
    let s = x.resolver().element(source)?;
    let t = x.resolver().element(target)?;
    let first = stereotypes.first().map_or_else(String::new, |n| {
        oa_model::codec::Stereotype::new(n).name().to_owned()
    });
    super::relations::check(
        x.notation,
        x.options.strict_syntax,
        connector_type,
        &first,
        &s,
        &t,
    )?;
    let diagram = message_diagram(x, connector_type, spec, &s, &t)?;
    // A message takes the kind its diagram uses: `Sequence` on sequence
    // and timing diagrams, `Collaboration` on communication diagrams.
    let connector_type = diagram
        .as_ref()
        .and_then(|d| message_type(&d.diagram_type))
        .unwrap_or_else(|| connector_type.clone());
    let mut c = Connector::new(connector_type.clone(), s.id, t.id);
    name.clone_into(&mut c.name);
    notes.clone_into(&mut c.notes);
    c.stereotype = first;
    c.direction = Direction::SourceToDestination;
    c.route_style = 1;
    match spec.kind {
        MessageKind::Asynchronous | MessageKind::Create => "Asynchronous",
        _ => "Synchronous",
    }
    .clone_into(&mut c.pdata[0]);
    c.pdata[1] = call_text(spec);
    "Call".clone_into(&mut c.pdata[2]);
    // `PDATA4` marks a reply with 1 and any other Message with 0.
    let reply = spec.kind == MessageKind::Reply;
    (if reply { "1" } else { "0" }).clone_into(&mut c.pdata[3]);
    match spec.kind {
        MessageKind::Create => "New".clone_into(&mut c.subtype),
        MessageKind::Delete => "Delete".clone_into(&mut c.subtype),
        _ => {}
    }
    if !spec.arguments.is_empty() {
        c.style_ex.set("paramvalues", &spec.arguments);
    }
    // A timing diagram message: when it is sent and received
    // (FR-UML-242: Start Time and End Time).
    if let Some(send) = spec.send_time.filter(|t| t.is_finite()) {
        let receive = spec.receive_time.filter(|t| t.is_finite()).unwrap_or(send);
        crate::timing::set_message_times(&mut c, send, receive);
    }
    "Activation=0;ExtendActivationUp=0;EndActivation=0;StopActivation=0;EndCoregionHead=0;\
     StartCoregionHead=0;"
        .clone_into(&mut c.state_flags);
    if diagram
        .as_ref()
        .is_some_and(|d| d.diagram_type.as_str() == "Timing")
    {
        // A timing diagram message has neither flags nor the reply mark
        // (Enterprise Architect's example model).
        c.state_flags.clear();
        if !reply {
            c.pdata[3].clear();
        }
    }
    let mut grow_to = None;
    if let Some(d) = &diagram {
        c.diagram = Some(d.id);
        let it = Interaction::read(x, d)?;
        c.sequence = it.messages.iter().map(|m| m.sequence).max().unwrap_or(0) + 1;
        if d.diagram_type.as_str() == "Timing" {
            crate::timing::finish_message(x.model(), d, &mut c)?;
        }
        if connector_type == ConnectorType::Collaboration {
            communication_message(x, d, &mut c, reply)?;
        }
        if d.diagram_type.as_str() == "Sequence" {
            let ys = it.message_ys();
            let all: Vec<usize> = (0..it.messages.len()).collect();
            let slot = slot_of(x, &it, d, &all, spec.before.as_ref(), spec.after.as_ref())?;
            let y = match (spec.y, slot, &spec.fragment) {
                (Some(y), ..) if y > it.head_bottom() => {
                    // As in Enterprise Architect: the Messages after it
                    // move down as far as it is below the one before it.
                    // (Drawn from a head, it goes below the others.)
                    let before = all.iter().filter(|&&m| ys[m] <= y).count();
                    let prev = before.checked_sub(1).map_or(before_first(&it), |p| ys[p]);
                    let moved = push_below(x, &it, &ys, y, (y - prev).max(0))?;
                    store_ys(x, &it, &moved)?;
                    y
                }
                (_, Some(slot), _) => {
                    // It takes the place of the Message it goes before,
                    // which moves down with what follows by one pitch.
                    let (y, push) = slot_y(&it, &ys, &all, slot, spec.kind);
                    let moved = push_below(x, &it, &ys, y - 1, push)?;
                    store_ys(x, &it, &moved)?;
                    y
                }
                (_, None, Some(fragment)) => {
                    let fe = x.resolver().element(fragment)?;
                    let Some(f) = it
                        .index_of(fe.id)
                        .filter(|&i| it.roles[i] == Role::Fragment)
                    else {
                        return Err(AppError::invalid(format!(
                            "{} is not a Combined Fragment on diagram {}",
                            fe.name, d.name
                        )));
                    };
                    // A self message needs room for its loop below it.
                    let below = if s.id == t.id { SELF_DROP } else { 0 };
                    room_in_fragment(x, &it, &ys, f, spec.operand.unwrap_or(0), false, below)?
                }
                (_, None, None) => append_y(&it, &ys, false, &[]),
            };
            let it = Interaction::read(x, d)?;
            let rect = |e: ElementId| {
                it.index_of(e)
                    .map_or_else(DiagramRect::default, |i| it.objects[i].rect)
            };
            set_message_line(&mut c, rect(s.id), rect(t.id), y);
            grow_to = Some((y, spec.kind, t.id));
        }
    }
    c.refresh_labels();
    if diagram
        .as_ref()
        .is_some_and(|d| d.diagram_type.as_str() == "Sequence")
    {
        set_label_geometry(x, &mut c);
    }
    let id = x.w.insert_connector(&c)?;
    if !stereotypes.is_empty() {
        let list: Vec<oa_model::codec::Stereotype> = stereotypes
            .iter()
            .map(|n| oa_model::codec::Stereotype::new(n))
            .collect();
        x.w.set_stereotypes(StereotypeOwner::Connector(id), &list)?;
    }
    super::sync_links(x, id)?;
    if let (Some(d), Some((y, kind, target))) = (&diagram, grow_to) {
        let it = Interaction::read(x, d)?;
        // A created lifeline keeps its head at the top margin, where
        // Enterprise Architect stores it; both programs draw the head
        // centred on the create message.
        let _ = (kind, target);
        stretch_lanes(x, &it, y + TAIL)?;
        // Every Message at the height it was given, as Enterprise
        // Architect computes it from the order and the offsets.
        // The new Message is the last in `SeqNo` order.
        let earlier = &it.messages[..it.messages.len().saturating_sub(1)];
        let mut ys = drawn_ys(earlier, it.margin);
        ys.push(y);
        store_ys(x, &it, &ys)?;
    }
    x.created(local, "connector", &c.guid, &c.name)
}

/// Stores the heights of a sequence diagram's Messages (`ys`, in the
/// order of `it.messages`) so that Enterprise Architect draws them there
/// (see [`drawn_ys`]): the Messages are numbered (`SeqNo`) top to bottom,
/// each gets the `SY` offset from where Enterprise Architect would put it
/// otherwise, and the line caches (`PtStartY`, `PtEndY`, ...) it writes
/// when it saves the diagram. A Message drawn 35 px below the one before
/// has no offset, as Enterprise Architect stores it.
fn store_ys(x: &mut Exec<'_>, it: &Interaction, ys: &[i64]) -> AppResult<()> {
    let mut order: Vec<usize> = (0..it.messages.len().min(ys.len())).collect();
    order.sort_by_key(|&m| (ys[m], m));
    let mut numbers: Vec<i64> = order.iter().map(|&m| it.messages[m].sequence).collect();
    numbers.sort_unstable();
    let rect = |e: ElementId| it.index_of(e).map(|i| it.objects[i].rect);
    let mut previous: Option<i64> = None;
    for (k, &m) in order.iter().enumerate() {
        let old = &it.messages[m];
        let y = ys[m];
        let expected = previous.map_or(it.margin + FIRST_MESSAGE, |p| p + PITCH);
        let mut c = old.clone();
        c.sequence = numbers[k];
        let mut geometry = LinkGeometry::parse(&c.default_geometry);
        geometry.set_sequence_offset(expected - y);
        c.default_geometry = geometry.to_string();
        if let (Some(source), Some(target)) = (rect(old.source.element), rect(old.target.element)) {
            set_message_line(&mut c, source, target, y);
        }
        if c != *old {
            x.w.update_connector(&c)?;
        }
        previous = Some(y);
    }
    Ok(())
}

/// The sequence diagram a Message is drawn on, if it is on one.
fn sequence_diagram_of(x: &Exec<'_>, c: &Connector) -> AppResult<Option<Diagram>> {
    if !is_message_type(&c.connector_type) {
        return Ok(None);
    }
    let Some(id) = c.diagram else {
        return Ok(None);
    };
    let d = x.model().diagram(id)?;
    Ok((d.diagram_type.as_str() == "Sequence").then_some(d))
}

/// Deletes a connector; a Message of a sequence diagram takes the room it
/// had with it: what followed moves up as far as it was below the Message
/// before, as Enterprise Architect draws the rest.
pub(crate) fn delete_connector(x: &mut Exec<'_>, c: &Connector) -> AppResult<()> {
    let Some(d) = sequence_diagram_of(x, c)? else {
        return Ok(x.w.delete_connector(c.id)?);
    };
    let it = Interaction::read(x, &d)?;
    let ys = it.message_ys();
    let Some(m) = it.messages.iter().position(|k| k.id == c.id) else {
        return Ok(x.w.delete_connector(c.id)?);
    };
    let prev = m.checked_sub(1).map_or(before_first(&it), |p| ys[p]);
    let moved = push_below(x, &it, &ys, ys[m], (prev - ys[m]).min(0))?;
    x.w.delete_connector(c.id)?;
    let it = Interaction::read(x, &d)?;
    let rest: Vec<i64> = moved
        .iter()
        .enumerate()
        .filter(|&(k, _)| k != m)
        .map(|(_, &y)| y)
        .collect();
    store_ys(x, &it, &rest)
}

/// Moves a Message of a sequence diagram to `y`, or in front of or after
/// another Message (see [`crate::Command::MoveMessage`]).
pub(crate) fn move_message(
    x: &mut Exec<'_>,
    connector: &Ref,
    y: Option<i64>,
    reorder: bool,
    before: Option<&Ref>,
    after: Option<&Ref>,
) -> AppResult<()> {
    let c = x.resolver().connector(connector)?;
    let Some(d) = sequence_diagram_of(x, &c)? else {
        return Err(AppError::invalid(format!(
            "{} is not a Message of a sequence diagram; only those move up and down",
            if c.name.is_empty() {
                c.guid.as_str()
            } else {
                c.name.as_str()
            }
        )));
    };
    let it = Interaction::read(x, &d)?;
    let ys = it.message_ys();
    let Some(m) = it.messages.iter().position(|k| k.id == c.id) else {
        return Ok(());
    };
    let prev = m.checked_sub(1).map_or(before_first(&it), |p| ys[p]);
    if let (Some(y), false, None, None) = (y, reorder, before, after) {
        // Dragged, it takes what is below it along and stays below the
        // Message before it, clear of its line.
        let floor = if m == 0 { it.head_bottom() } else { prev };
        let y = y.max(floor + MIN_GAP);
        let mut moved = push_below(x, &it, &ys, ys[m], y - ys[m])?;
        moved[m] = y;
        let bottom = moved.iter().copied().max().unwrap_or(y);
        store_ys(x, &it, &moved)?;
        let it = Interaction::read(x, &d)?;
        return stretch_lanes(x, &it, bottom + TAIL);
    }
    let others: Vec<usize> = (0..it.messages.len()).filter(|&k| k != m).collect();
    let slot = slot_of(x, &it, &d, &others, before, after)?;
    let (slot, target) = match (y, slot) {
        (Some(y), None) => (others.iter().filter(|&&k| ys[k] <= y).count(), Some(y)),
        (None, Some(slot)) => (slot, None),
        _ => {
            return Err(AppError::invalid(
                "give the height `y`, or `before` or `after` another Message",
            ));
        }
    };
    // Taken out, the Message leaves no room: what followed moves up.
    let pull = (prev - ys[m]).min(0);
    let out = push_below(x, &it, &ys, ys[m], pull)?;
    let it = Interaction::read(x, &d)?;
    // Put back, it pushes what follows down.
    let (y, push, at) = if let Some(target) = target {
        let new_prev = slot.checked_sub(1).map(|p| others[p]);
        // Dropped below Messages that have moved up, it moves up with them.
        let y = match new_prev {
            Some(p) if p > m => target + pull,
            _ => target,
        };
        let base = new_prev.map_or(before_first(&it), |p| out[p]);
        let y = y.max(base);
        (y, y - base, y)
    } else {
        let (y, push) = slot_y(&it, &out, &others, slot, message_kind(&c));
        (y, push, y - 1)
    };
    let mut moved = push_below(x, &it, &out, at, push)?;
    moved[m] = y;
    let bottom = moved.iter().copied().max().unwrap_or(y);
    store_ys(x, &it, &moved)?;
    let it = Interaction::read(x, &d)?;
    stretch_lanes(x, &it, bottom + TAIL)
}

/// Height of a Message label's line box as Enterprise Architect caches it.
const LABEL_LINE: i64 = 14;

/// Caches the size of a sequence diagram Message's label in `PDATA5`, the
/// way Enterprise Architect writes it: the eight label slots, the middle top
/// one with the text width in pixels and a 14 px line (an empty slot for a
/// Message without a label), any position offset kept.
pub(crate) fn set_label_geometry(x: &Exec<'_>, c: &mut Connector) {
    let mut g = LinkGeometry::parse(&c.default_geometry).with_label_slots();
    let text = c.message_label();
    let label = (!text.is_empty()).then(|| {
        #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
        let width = label_width(x, &text).round() as i64;
        let mut b = g
            .label(LabelSlot::MiddleTop)
            .unwrap_or_else(|| LabelBox::sized(width, LABEL_LINE));
        b.set_size(width, LABEL_LINE);
        b
    });
    g.set_label(LabelSlot::MiddleTop, label.as_ref());
    c.default_geometry = g.to_string();
}

/// Measures label widths with the renderer's fonts, or estimates them.
fn label_width(x: &Exec<'_>, text: &str) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    match x.renderer {
        Some(r) => {
            let profile = oa_notation::VisualProfile::get(oa_notation::ProfileId::default());
            let style = oa_text::TextStyle::new(profile.font_family, profile.font_size_pt);
            r.fonts().measure(text, &style)
        }
        #[expect(clippy::cast_precision_loss, reason = "short labels")]
        None => text.chars().count() as f64 * 6.5,
    }
}

/// One step of the vertical structure, read from the geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    /// A block (fragment, ref, continuation) starts: object index.
    Open(usize),
    /// An operand divider: object index, divider number.
    Divider(usize, usize),
    /// A message: message index.
    Message(usize),
    /// A block ends.
    Close(usize),
}

/// What the cursor passed last.
#[derive(Debug, Clone, Copy)]
enum Last {
    Heads,
    Message(MessageKind),
    /// A self message: its loop returns `SELF_DROP` lower into a short
    /// nested activation, which the next divider or border must clear.
    SelfMessage,
    Open(Role),
    Divider,
    Close,
}

/// The y of the next event after `last` at `y`.
const fn next_y(last: Last, y: i64, next: Event) -> i64 {
    let gap = match (last, next) {
        (Last::Heads, Event::Message(_)) => FIRST_GAP,
        (Last::Message(k), Event::Message(_)) => pitch_after(k),
        (Last::Message(MessageKind::Delete), Event::Close(_)) => AFTER_DELETE - 15,
        (Last::Message(MessageKind::Create), _) => AFTER_CREATE - 10,
        (Last::Message(_), Event::Divider(..)) => BEFORE_DIVIDER,
        (Last::Message(_), Event::Close(_)) => FRAGMENT_TAIL,
        (Last::SelfMessage, Event::Message(_)) => PITCH,
        (Last::SelfMessage, Event::Divider(..)) => BEFORE_DIVIDER + SELF_DROP,
        (Last::SelfMessage, Event::Close(_)) => FRAGMENT_TAIL + SELF_DROP,
        (Last::SelfMessage, _) => BEFORE_BLOCK + SELF_DROP,
        (Last::Open(Role::Fragment) | Last::Divider | Last::Close, Event::Message(_)) => {
            INSIDE_FIRST
        }
        (Last::Open(Role::Fragment), Event::Close(_)) => INSIDE_FIRST + FRAGMENT_TAIL,
        (Last::Open(Role::Fragment) | Last::Divider, _) => BEFORE_BLOCK + 5,
        (Last::Open(Role::Continuation), _) => CONTINUATION_HEIGHT,
        (Last::Open(_), _) => USE_HEIGHT,
        (Last::Close, Event::Divider(..)) => FRAGMENT_TAIL - 10,
        (Last::Close, Event::Close(_)) => FRAGMENT_PAD,
        (Last::Close, _) => BLOCK_TO_BLOCK,
        (Last::Heads | Last::Message(_), _) => BEFORE_BLOCK,
    };
    y + gap
}

/// Lays a sequence diagram out (see the module documentation).
#[expect(clippy::too_many_lines, reason = "the steps of one layout")]
pub(crate) fn layout(x: &mut Exec<'_>, d: &Diagram) -> AppResult<()> {
    let it = Interaction::read(x, d)?;
    if it.objects.is_empty() {
        return Ok(());
    }
    let ys = it.message_ys();
    let n = it.objects.len();
    let mut parts: HashMap<usize, Vec<StoredPartition>> = HashMap::new();
    for i in 0..n {
        if it.roles[i] == Role::Fragment {
            parts.insert(i, partitions_of(x, &it.elements[i])?);
        }
    }

    // The vertical structure, in the stored order.
    let mut events: Vec<(i64, u8, Event)> = Vec::new();
    for i in 0..n {
        if !it.roles[i].is_block() {
            continue;
        }
        let r = it.objects[i].rect;
        events.push((r.top, 0, Event::Open(i)));
        if let Some(p) = parts.get(&i) {
            for (k, dy) in dividers(p, r.height()).into_iter().enumerate() {
                events.push((r.top + dy, 1, Event::Divider(i, k)));
            }
        }
        events.push((r.bottom, 3, Event::Close(i)));
    }
    for (m, &y) in ys.iter().enumerate() {
        events.push((y, 2, Event::Message(m)));
    }
    // Opens before messages at the same y, closes after; outer blocks open
    // first and close last.
    events.sort_by_key(|&(y, rank, e)| {
        let size = match e {
            Event::Open(i) | Event::Close(i) | Event::Divider(i, _) => it.objects[i].rect.height(),
            Event::Message(m) => i64::try_from(m).unwrap_or(0),
        };
        let order = if matches!(e, Event::Open(_)) {
            -size
        } else {
            size
        };
        (y, rank, order)
    });

    // Created lifelines: those whose first message is a create message.
    let mut first_message: HashMap<ElementId, usize> = HashMap::new();
    for (m, c) in it.messages.iter().enumerate() {
        for e in [c.source.element, c.target.element] {
            first_message.entry(e).or_insert(m);
        }
    }
    let created: HashMap<ElementId, usize> = it
        .messages
        .iter()
        .enumerate()
        .filter(|(m, c)| {
            message_kind(c) == MessageKind::Create
                && first_message.get(&c.target.element) == Some(m)
        })
        .map(|(m, c)| (c.target.element, m))
        .collect();

    // Walk the events and give each a new y.
    let mut new_ys = vec![0i64; ys.len()];
    let mut tops: HashMap<usize, i64> = HashMap::new();
    let mut bottoms: HashMap<usize, i64> = HashMap::new();
    let mut divider_ys: HashMap<(usize, usize), i64> = HashMap::new();
    let mut last = Last::Heads;
    let mut y = it.margin + HEAD;
    let mut open_blocks: Vec<usize> = Vec::new();
    for &(_, _, e) in &events {
        // A ref or continuation is closed by its fixed height.
        if let Event::Close(i) = e
            && matches!(it.roles[i], Role::Use | Role::Continuation)
        {
            let top = tops.get(&i).copied().unwrap_or(y);
            let h = if it.roles[i] == Role::Use {
                USE_HEIGHT
            } else {
                CONTINUATION_HEIGHT
            };
            y = y.max(top + h);
            bottoms.insert(i, y);
            open_blocks.retain(|&b| b != i);
            last = Last::Close;
            continue;
        }
        y = next_y(last, y, e);
        match e {
            Event::Open(i) => {
                tops.insert(i, y);
                open_blocks.push(i);
                last = Last::Open(it.roles[i]);
                if matches!(it.roles[i], Role::Use | Role::Continuation) {
                    // Its close follows with the fixed height.
                }
            }
            Event::Divider(i, k) => {
                divider_ys.insert((i, k), y);
                last = Last::Divider;
            }
            Event::Message(m) => {
                new_ys[m] = y;
                let c = &it.messages[m];
                let kind = message_kind(c);
                last = if c.source.element == c.target.element
                    && matches!(kind, MessageKind::Synchronous | MessageKind::Asynchronous)
                {
                    Last::SelfMessage
                } else {
                    Last::Message(kind)
                };
            }
            Event::Close(i) => {
                bottoms.insert(i, y);
                open_blocks.retain(|&b| b != i);
                last = Last::Close;
            }
        }
    }
    let content_bottom = y;

    // Lifelines left to right in their current order.
    let mut lanes: Vec<usize> = it.lanes().collect();
    lanes.sort_by_key(|&i| (it.objects[i].rect.left + it.objects[i].rect.right, i));
    let lane_pos: HashMap<ElementId, usize> = lanes
        .iter()
        .enumerate()
        .map(|(p, &i)| (it.objects[i].element, p))
        .collect();
    let measured = auto_sizes(x, d, &it.objects)?;
    let widths: Vec<i64> = lanes
        .iter()
        .map(|&i| {
            let stored = it.objects[i].rect.width().max(1);
            let fit = measured.as_ref().map_or(stored, |m| m[i].0);
            let default = x
                .notation
                .type_default_size(it.elements[i].element_type.as_str());
            #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
            let default = default.width.round() as i64;
            let base = lane_width(x, &it.elements[i], default.max(fit));
            if base == default.max(fit) {
                base.max(stored.min(base * 2)).max(fit)
            } else {
                base
            }
        })
        .collect();
    // Gaps between neighbouring centres: the heads apart, and room for
    // the labels of the messages between them.
    let mut gaps: Vec<f64> = (1..lanes.len())
        .map(|p| {
            #[expect(clippy::cast_precision_loss, reason = "pixel sizes are small")]
            let g = (widths[p - 1] + widths[p]) as f64 / 2.0 + LANE_GAP as f64;
            g
        })
        .collect();
    // The messages inside every block.
    let mut members: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();
    for &(_, _, e) in &events {
        match e {
            Event::Open(i) => stack.push(i),
            Event::Close(i) => stack.retain(|&b| b != i),
            Event::Message(m) => {
                for &b in &stack {
                    members.entry(b).or_default().push(m);
                }
            }
            Event::Divider(..) => {}
        }
    }
    // A fragment's tab and guards sit left of the first lifeline it
    // covers, so they need room before that lifeline's stem.
    let mut text_widths: HashMap<usize, f64> = HashMap::new();
    for (&i, p) in &parts {
        let e = &it.elements[i];
        let operator = usize::try_from(e.subtype)
            .ok()
            .and_then(|k| oa_notation::FRAGMENT_OPERATORS.get(k))
            .copied()
            .unwrap_or("alt");
        let tab = label_width(x, &format!("{operator} {}", e.name)) * 1.1 + 20.0;
        let guards = p
            .iter()
            .map(|g| label_width(x, &format!("[{}]", g.name)))
            .fold(0.0, f64::max);
        text_widths.insert(i, tab.max(guards));
    }
    let first_lane = |i: usize| {
        members
            .get(&i)
            .into_iter()
            .flatten()
            .flat_map(|&m| {
                let c = &it.messages[m];
                [c.source.element, c.target.element]
            })
            .filter_map(|e| lane_pos.get(&e).copied())
            .min()
    };
    let mut spans: Vec<(usize, usize, f64)> = Vec::new();
    let mut left_need = 0.0f64;
    for (&i, &w) in &text_widths {
        if let Some(lo) = first_lane(i) {
            let need = w + 30.0;
            if lo == 0 {
                left_need = left_need.max(need);
            } else {
                spans.push((lo - 1, lo, need + 15.0));
            }
        }
    }
    for c in &it.messages {
        let (Some(&a), Some(&b)) = (
            lane_pos.get(&c.source.element),
            lane_pos.get(&c.target.element),
        ) else {
            continue;
        };
        let w = label_width(x, &c.message_label());
        if a == b {
            // A self message: its loop and label sit right of the bar.
            if a + 1 < lanes.len() {
                spans.push((a, a + 1, (w + 8.0).max(45.0) + LABEL_ROOM));
            }
        } else {
            spans.push((a.min(b), a.max(b), w + LABEL_ROOM));
        }
    }
    spans.sort_by_key(|&(a, b, _)| b - a);
    for (a, b, need) in spans {
        let have: f64 = gaps[a..b].iter().sum();
        if have < need {
            gaps[b - 1] += need - have;
        }
    }
    let mut centres: Vec<i64> = Vec::with_capacity(lanes.len());
    #[expect(clippy::cast_precision_loss, reason = "pixel sizes are small")]
    let mut c = (LEFT as f64 + widths.first().copied().unwrap_or(0) as f64 / 2.0)
        .max(LEFT as f64 + left_need);
    for p in 0..lanes.len() {
        if p > 0 {
            c += gaps[p - 1];
        }
        #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
        centres.push(c.round() as i64);
    }
    let lane_bottom = content_bottom + TAIL;
    let mut rects: Vec<DiagramRect> = it.objects.iter().map(|o| o.rect).collect();
    for (p, &i) in lanes.iter().enumerate() {
        let w = widths[p];
        let left = centres[p] - w / 2;
        // Created lifelines too: Enterprise Architect keeps every head at
        // the top margin and draws a created one on its create message.
        let top = it.margin;
        let top_of_stem = created
            .get(&it.objects[i].element)
            .map_or(top, |&m| new_ys[m] - HEAD / 2);
        rects[i] = DiagramRect {
            left,
            top,
            right: left + w,
            bottom: lane_bottom.max(top_of_stem + HEAD + TAIL),
        };
    }
    let extents: Vec<(i64, i64)> = lanes
        .iter()
        .map(|&i| (rects[i].left, rects[i].right))
        .collect();
    let lane_extent = |p: usize| extents[p];

    // Blocks: across the lifelines their messages touch (or that they
    // covered before), wider by a border per nested block inside.
    let depth_inside = |i: usize| -> i64 {
        let (t, b) = (tops.get(&i).copied(), bottoms.get(&i).copied());
        let (Some(t), Some(b)) = (t, b) else { return 0 };
        let mut deepest = 0;
        for j in 0..n {
            if j != i
                && it.roles[j] == Role::Fragment
                && let (Some(tj), Some(bj)) = (tops.get(&j), bottoms.get(&j))
                && *tj > t
                && *bj < b
            {
                deepest = deepest.max(1 + enclosing_depth(&tops, &bottoms, &it.roles, j, i));
            }
        }
        deepest
    };
    for i in 0..n {
        if !it.roles[i].is_block() {
            continue;
        }
        let old = it.objects[i].rect;
        // A fragment spans the lifelines its messages join; a block
        // without messages keeps the lifelines it spans.
        let has_members = members.get(&i).is_some_and(|m| !m.is_empty());
        // Only lifelines that exist at the block's height: not those
        // created below it or destroyed above it.
        let block_top = tops.get(&i).copied().unwrap_or(old.top);
        let alive = |p: usize| {
            let e = it.objects[lanes[p]].element;
            created.get(&e).is_none_or(|&m| new_ys[m] < block_top)
                && !it.messages.iter().enumerate().any(|(m, c)| {
                    c.target.element == e
                        && message_kind(c) == MessageKind::Delete
                        && new_ys[m] < block_top
                })
        };
        let mut covered: Vec<usize> = if has_members {
            Vec::new()
        } else {
            (0..lanes.len())
                .filter(|&p| {
                    let o = it.objects[lanes[p]].rect;
                    let c = i64::midpoint(o.left, o.right);
                    c >= old.left && c <= old.right && alive(p)
                })
                .collect()
        };
        // Self message loops and their labels reach right of their bar.
        let mut reach_right = i64::MIN;
        for &m in members.get(&i).into_iter().flatten() {
            let c = &it.messages[m];
            for e in [c.source.element, c.target.element] {
                if let Some(&p) = lane_pos.get(&e) {
                    covered.push(p);
                }
            }
            if c.source.element == c.target.element
                && let Some(&p) = lane_pos.get(&c.source.element)
            {
                #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
                let reach = HALF_BAR + 50 + label_width(x, &c.message_label()).round() as i64;
                reach_right = reach_right.max(centres[p] + reach);
            }
        }
        if covered.is_empty() {
            covered = (0..lanes.len()).filter(|&p| alive(p)).collect();
        }
        if covered.is_empty() {
            covered = (0..lanes.len()).collect();
        }
        let (Some(&lo), Some(&hi)) = (covered.iter().min(), covered.iter().max()) else {
            continue;
        };
        let pad = FRAGMENT_PAD * (1 + depth_inside(i));
        let top = tops.get(&i).copied().unwrap_or(old.top);
        let bottom = bottoms.get(&i).copied().unwrap_or(old.bottom);
        #[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
        let text_left = text_widths
            .get(&i)
            .filter(|_| has_members)
            .map_or(i64::MAX, |w| centres[lo] - 20 - w.round() as i64 - pad);
        rects[i] = DiagramRect {
            left: (lane_extent(lo).0 - pad).min(text_left),
            top,
            right: lane_extent(hi).1.max(reach_right) + pad,
            bottom: bottom.max(top + 20),
        };
        if let Some(p) = parts.get_mut(&i)
            && !p.is_empty()
        {
            let mut sizes = Vec::new();
            let mut prev = top;
            for k in 0..p.len() - 1 {
                let at = divider_ys.get(&(i, k)).copied().unwrap_or(prev);
                sizes.push(at - prev);
                prev = at;
            }
            sizes.push(rects[i].bottom - prev);
            set_sizes(p, &sizes);
            x.w.set_partitions(it.elements[i].id, p)?;
        }
    }

    // Endpoints beside the interaction at their message's height; notes
    // and the rest to the right, one under the other.
    let right = (0..n)
        .filter(|&i| it.roles[i] != Role::Other && it.roles[i] != Role::Endpoint)
        .map(|i| rects[i].right)
        .max()
        .unwrap_or(LEFT);
    for (m, c) in it.messages.iter().enumerate() {
        for (e, other) in [
            (c.source.element, c.target.element),
            (c.target.element, c.source.element),
        ] {
            if let Some(i) = it.index_of(e)
                && it.roles[i] == Role::Endpoint
            {
                let r = it.objects[i].rect;
                let left = if lane_pos.get(&other).is_some_and(|&p| p == 0) && e == c.source.element
                {
                    LEFT - 20
                } else {
                    right + 30
                };
                rects[i] =
                    DiagramRect::from_xywh(left, new_ys[m] - r.height() / 2, r.width(), r.height());
            }
        }
    }
    let mut next_top = TOP;
    for i in 0..n {
        if it.roles[i] == Role::Other {
            let r = it.objects[i].rect;
            rects[i] = DiagramRect::from_xywh(right + 40, next_top, r.width(), r.height());
            next_top += r.height() + 20;
        }
    }
    for (i, o) in it.objects.iter().enumerate() {
        move_object(x, o, rects[i])?;
    }

    // Messages at their new heights, from activation edge to edge.
    let moved = Interaction::read(x, d)?;
    store_ys(x, &moved, &new_ys)
}

/// How many fragments enclose `j` below `outer` (for the border widths).
fn enclosing_depth(
    tops: &HashMap<usize, i64>,
    bottoms: &HashMap<usize, i64>,
    roles: &[Role],
    j: usize,
    outer: usize,
) -> i64 {
    let (Some(&t), Some(&b)) = (tops.get(&j), bottoms.get(&j)) else {
        return 0;
    };
    let _ = outer;
    let mut deepest = 0;
    for (k, role) in roles.iter().enumerate() {
        if k != j
            && *role == Role::Fragment
            && let (Some(&tk), Some(&bk)) = (tops.get(&k), bottoms.get(&k))
            && tk > t
            && bk < b
        {
            deepest = deepest.max(1 + enclosing_depth(tops, bottoms, roles, k, j));
        }
    }
    deepest
}

#[cfg(test)]
mod tests {
    use super::{dividers, set_sizes};
    use oa_repo::StoredPartition;

    #[test]
    fn dividers_split_the_rest_evenly() {
        let p = |size: Option<f64>| StoredPartition {
            size,
            ..StoredPartition::default()
        };
        assert_eq!(dividers(&[p(Some(60.0)), p(None)], 100), [60]);
        assert_eq!(dividers(&[p(None), p(None)], 100), [50]);
        assert_eq!(dividers(&[p(None)], 100), Vec::<i64>::new());
        let mut parts = vec![p(None), p(None), p(None)];
        set_sizes(&mut parts, &[40, 30, 20]);
        assert_eq!(parts[0].size, Some(40.0));
        assert_eq!(parts[2].size, Some(20.0));
    }
}
