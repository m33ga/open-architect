//! Elements placed inside other elements: use cases in a System Boundary,
//! actions in a Partition, Parts in a Class, States in a composite State,
//! and elements embedded on their owner's border (Ports, Pins, parameters,
//! entry and exit points; FR-VIS-203).
//!
//! Containment on a diagram is geometric, as in the baseline: an element
//! lies inside a container because its rectangle lies inside the
//! container's. A placement `inside` a container takes the next free spot
//! in it and grows the container to fit; the layout ([`super::layout`])
//! lays a container's content out first and sizes the container around
//! it.

use oa_model::codec::DiagramRect;
use oa_model::{Diagram, DiagramObject, Element};
use oa_notation::ElementKind;

use super::Exec;
use crate::command::Placement;
use crate::error::{AppError, AppResult};

/// Space between a container's border and its content.
pub(crate) const PAD: i64 = 20;
/// Room for a container's name above its content.
pub(crate) const HEADER: i64 = 30;
/// Space between neighbours inside a container.
const GAP: i64 = 30;
/// Space between embedded elements along their owner's border.
const BORDER_GAP: i64 = 15;

/// Kinds that sit on their owner's border (FR-VIS-203).
pub(crate) const fn on_border(kind: ElementKind) -> bool {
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

/// Kinds that contain other elements on a diagram without owning them
/// in the model.
pub(crate) const fn visual_container(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Boundary
            | ElementKind::Partition
            | ElementKind::ActivityRegion
            | ElementKind::CombinedFragment
    )
}

pub(crate) fn kind_of(x: &Exec<'_>, e: &Element) -> ElementKind {
    x.notation
        .metamodel()
        .element_kind_for(e.element_type.as_str(), e.subtype)
}

/// Where an element placed `inside` a container, or on its owner's
/// border, goes; `None` when neither applies.
pub(crate) fn placement_rect(
    x: &mut Exec<'_>,
    d: &Diagram,
    placement: &Placement,
    (width, height): (i64, i64),
) -> AppResult<Option<DiagramRect>> {
    if placement.x.is_some() && placement.y.is_some() {
        return Ok(None);
    }
    let element = x.resolver().element(&placement.element)?;
    let objects = x.model().diagram_objects(d.id)?;
    let kind = kind_of(x, &element);
    if on_border(kind)
        && let Some(parent) = element.parent
        && let Some(owner) = objects.iter().find(|o| o.element == parent)
    {
        return Ok(Some(border_rect(
            x,
            &objects,
            owner,
            kind,
            (width, height),
        )?));
    }
    let Some(inside) = &placement.inside else {
        return Ok(None);
    };
    let container = x.resolver().element(inside)?;
    let Some(owner) = objects.iter().find(|o| o.element == container.id) else {
        return Err(AppError::invalid(format!(
            "{} is not on diagram {}; place the container first",
            container.name, d.name
        )));
    };
    let r = owner.rect;
    // Next free spot: right of the last element in the container's first
    // row, or below everything in it.
    let content: Vec<DiagramRect> = objects
        .iter()
        .filter(|o| o.id != owner.id && inside_rect(r, o.rect))
        .map(|o| o.rect)
        .collect();
    let (left, top) = match content.iter().map(|c| c.bottom).max() {
        None => (r.left + PAD, r.top + HEADER),
        Some(bottom) => (r.left + PAD, bottom + GAP),
    };
    let rect = DiagramRect::from_xywh(
        placement.x.unwrap_or(left),
        placement.y.unwrap_or(top),
        width,
        height,
    );
    grow_to_hold(x, &objects, owner, rect)?;
    Ok(Some(rect))
}

/// `true` when `inner` lies within `outer`.
pub(crate) const fn inside_rect(outer: DiagramRect, inner: DiagramRect) -> bool {
    inner.left >= outer.left
        && inner.top >= outer.top
        && inner.right <= outer.right
        && inner.bottom <= outer.bottom
}

/// Grows `owner` (and whatever contains it) to hold `rect` with padding.
fn grow_to_hold(
    x: &mut Exec<'_>,
    objects: &[DiagramObject],
    owner: &DiagramObject,
    rect: DiagramRect,
) -> AppResult<()> {
    let mut r = owner.rect;
    let before = r;
    r.right = r.right.max(rect.right + PAD);
    r.bottom = r.bottom.max(rect.bottom + PAD);
    if r != before {
        let outers: Vec<&DiagramObject> = objects
            .iter()
            .filter(|o| o.id != owner.id && inside_rect(o.rect, before))
            .collect();
        let mut moved = owner.clone();
        moved.rect = r;
        x.w.update_diagram_object(&moved)?;
        for o in outers {
            grow_to_hold(x, objects, o, r)?;
        }
    }
    Ok(())
}

/// The side an embedded element of `kind` starts on.
const fn default_side(kind: ElementKind) -> u8 {
    match kind {
        // Entry points on the left, exit points and Ports on the right,
        // parameters and Pins on the left (inputs first).
        ElementKind::ExitPoint | ElementKind::Port => 1,
        _ => 0,
    }
}

/// A rectangle on `owner`'s border, after the embedded elements already
/// on that side.
fn border_rect(
    x: &Exec<'_>,
    objects: &[DiagramObject],
    owner: &DiagramObject,
    kind: ElementKind,
    (width, height): (i64, i64),
) -> AppResult<DiagramRect> {
    let r = owner.rect;
    let side = default_side(kind);
    let edge_x = if side == 0 { r.left } else { r.right };
    let mut taken_bottom = r.top + BORDER_GAP / 2;
    for o in objects {
        if o.id == owner.id {
            continue;
        }
        let cx = i64::midpoint(o.rect.left, o.rect.right);
        let e = x.model().element(o.element)?;
        if on_border(kind_of(x, &e)) && (cx - edge_x).abs() <= 2 && o.rect.top >= r.top {
            taken_bottom = taken_bottom.max(o.rect.bottom);
        }
    }
    let top = taken_bottom + BORDER_GAP;
    Ok(DiagramRect::from_xywh(
        edge_x - width / 2,
        top,
        width,
        height,
    ))
}
