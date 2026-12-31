//! Pasting copied elements onto a diagram (FR-DGM-389 to FR-DGM-394).
//!
//! As links the elements themselves are placed, and every connector to an
//! element the diagram already shows appears (FR-MCP-063). As new, each
//! element is copied with its features, stereotypes, tagged values and
//! constraints into the target diagram's package, nesting among the copied
//! elements is kept, and the connectors whose both ends are copied are
//! copied as well. Packages are never copied as structures; they are
//! pasted as links (FR-DGM-393).

use std::collections::{BTreeSet, HashMap};

use oa_model::codec::{DiagramRect, ObjectStyle};
use oa_model::{ConnectorId, Diagram, DiagramObject, ElementId, Guid, StereotypeOwner, TagOwner};

use super::Exec;
use super::diagrams::{copy_decorations, copy_element, sync_links};
use crate::command::PastedElement;
use crate::error::{AppError, AppResult};
use crate::refs::Ref;

/// A pasted element: what was asked, the original, and what the diagram
/// shows for it (the original, or its copy).
type Pasted<'p> = (&'p PastedElement, ElementId, ElementId);

pub(super) fn run(
    x: &mut Exec<'_>,
    diagram: &Ref,
    source: Option<&Ref>,
    elements: &[PastedElement],
    as_new: bool,
    include_connectors: bool,
) -> AppResult<()> {
    if elements.is_empty() {
        return Err(AppError::invalid("there is nothing to paste"));
    }
    let target = x.resolver().diagram(diagram)?;
    let source_objects = match source {
        Some(s) => {
            let from = x.resolver().diagram(s)?;
            x.model().diagram_objects(from.id)?
        }
        None => Vec::new(),
    };
    let (placed, map) = resolve(x, &target, elements, as_new)?;
    if as_new {
        keep_nesting(x, &placed, &map)?;
    }
    place(x, &target, &placed, &source_objects)?;
    let mut connectors = if as_new && include_connectors {
        copy_connectors(x, &placed, &map)?
    } else {
        BTreeSet::new()
    };
    for &(_, _, shown) in &placed {
        for c in x.model().element_connectors(shown)? {
            connectors.insert(c.id);
        }
    }
    for connector in connectors {
        sync_links(x, connector)?;
    }
    Ok(())
}

/// FR-DGM-402: copies an element under a package or element, naming the
/// copy `<name> - Copy`, `<name> - Copy1` ... when the name is taken there.
pub(super) fn duplicate(
    x: &mut Exec<'_>,
    element: &Ref,
    owner: &Ref,
    local: Option<&String>,
) -> AppResult<()> {
    let original = x.resolver().element(element)?;
    Exec::not_twin(&original, "copy it")?;
    let owner = x.resolver().owner(owner)?;
    let siblings: BTreeSet<String> = match owner.element() {
        Some(parent) => x.model().child_elements(parent)?,
        None => x.model().package_elements(owner.package())?,
    }
    .into_iter()
    .map(|e| e.name)
    .collect();
    let mut name = original.name.clone();
    let mut n = 0;
    while siblings.contains(&name) {
        name = if n == 0 {
            format!("{} - Copy", original.name)
        } else {
            format!("{} - Copy{n}", original.name)
        };
        n += 1;
    }
    let id = copy_element(x, original.id, owner.package(), &HashMap::new())?;
    let mut copy = x.model().element(id)?;
    copy.name.clone_from(&name);
    copy.parent = owner.element();
    x.w.update_element(&copy)?;
    x.created(local, "element", &copy.guid, &name)
}

/// The elements to place: the originals, or copies of them in the target
/// diagram's package, and the map from each original to what is placed.
fn resolve<'p>(
    x: &mut Exec<'_>,
    target: &Diagram,
    elements: &'p [PastedElement],
    as_new: bool,
) -> AppResult<(Vec<Pasted<'p>>, HashMap<ElementId, ElementId>)> {
    let shown: BTreeSet<ElementId> = x
        .model()
        .diagram_objects(target.id)?
        .iter()
        .map(|o| o.element)
        .collect();
    let mut map: HashMap<ElementId, ElementId> = HashMap::new();
    let mut placed = Vec::new();
    for p in elements {
        let original = x.resolver().element(&p.element)?;
        if map.contains_key(&original.id) {
            continue;
        }
        let pasted = if as_new && original.twin_package().is_none() {
            let id = copy_element(x, original.id, target.package, &map)?;
            let mut copy = x.model().element(id)?;
            if let Some(name) = p.name.as_deref().map(str::trim) {
                if name.is_empty() {
                    return Err(AppError::invalid("a pasted element needs a non-empty name"));
                }
                name.clone_into(&mut copy.name);
                x.w.update_element(&copy)?;
            }
            x.created(p.local.as_ref(), "element", &copy.guid, &copy.name)?;
            id
        } else {
            if shown.contains(&original.id) {
                return Err(AppError::invalid(format!(
                    "{} is already on diagram {}; paste it as new to show a copy",
                    original.name, target.name
                )));
            }
            if let Some(alias) = &p.local {
                x.aliases.insert(alias.clone(), original.guid.clone());
            }
            original.id
        };
        map.insert(original.id, pasted);
        placed.push((p, original.id, pasted));
    }
    Ok((placed, map))
}

/// Nested copies stay nested in the copy of their owner.
fn keep_nesting(
    x: &mut Exec<'_>,
    placed: &[Pasted<'_>],
    map: &HashMap<ElementId, ElementId>,
) -> AppResult<()> {
    for &(_, original, copy) in placed {
        let e = x.model().element(original)?;
        if let Some(parent) = e.parent
            && let Some(&new_parent) = map.get(&parent)
            && new_parent != parent
        {
            let mut moved = x.model().element(copy)?;
            moved.parent = Some(new_parent);
            x.w.update_element(&moved)?;
        }
    }
    Ok(())
}

/// Places the pasted elements, with the size and local appearance they
/// have on the source diagram, in front of everything as Enterprise
/// Architect places new elements, in the order they have there.
fn place(
    x: &mut Exec<'_>,
    target: &Diagram,
    placed: &[Pasted<'_>],
    source_objects: &[DiagramObject],
) -> AppResult<()> {
    let existing = x.model().diagram_objects(target.id)?;
    let mut z = existing.iter().map(|o| o.z_order).min().unwrap_or(1).min(1);
    let count = i64::try_from(placed.len()).unwrap_or(i64::MAX);
    for o in &existing {
        let mut back = o.clone();
        back.z_order += count;
        x.w.update_diagram_object(&back)?;
    }
    let source_z = |original: ElementId| {
        source_objects
            .iter()
            .find(|o| o.element == original)
            .map_or(i64::MAX, |o| o.z_order)
    };
    let mut ordered = placed.to_vec();
    ordered.sort_by_key(|&(_, original, _)| source_z(original));
    for (p, original, shown) in ordered {
        let from = source_objects.iter().find(|o| o.element == original);
        let size = x
            .notation
            .type_default_size(x.model().element(shown)?.element_type.as_str());
        #[expect(clippy::cast_possible_truncation, reason = "whole pixel sizes")]
        let (width, height) = from.map_or(
            (size.width.round() as i64, size.height.round() as i64),
            |o| (o.rect.width(), o.rect.height()),
        );
        let mut object = DiagramObject::new(
            target.id,
            shown,
            DiagramRect::from_xywh(p.x, p.y, width.max(1), height.max(1)),
        );
        if let Some(from) = from {
            // The placement gets its own identity.
            let mut style = ObjectStyle(from.style.0.clone());
            style.0.set("DUID", oa_model::new_duid());
            object.style = style;
        }
        object.z_order = z;
        z += 1;
        x.w.insert_diagram_object(&object)?;
    }
    Ok(())
}

/// Copies the connectors whose both ends were copied; returns the copies.
fn copy_connectors(
    x: &mut Exec<'_>,
    placed: &[Pasted<'_>],
    map: &HashMap<ElementId, ElementId>,
) -> AppResult<BTreeSet<ConnectorId>> {
    let mut seen = BTreeSet::new();
    let mut created = BTreeSet::new();
    for &(_, original, _) in placed {
        for c in x.model().element_connectors(original)? {
            if !seen.insert(c.id) {
                continue;
            }
            let (Some(&from), Some(&to)) = (map.get(&c.source.element), map.get(&c.target.element))
            else {
                continue;
            };
            if from == c.source.element && to == c.target.element {
                continue;
            }
            let mut copied = c.clone();
            copied.guid = Guid::new_random();
            copied.source.element = from;
            copied.target.element = to;
            copied.diagram = None;
            let id = x.w.insert_connector(&copied)?;
            copy_decorations(
                x,
                (StereotypeOwner::Connector(c.id), &TagOwner::Connector(c.id)),
                (StereotypeOwner::Connector(id), &TagOwner::Connector(id)),
            )?;
            created.insert(id);
        }
    }
    Ok(created)
}
