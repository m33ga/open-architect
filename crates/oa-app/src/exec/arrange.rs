//! Z-order, alignment, diagram display options, connector appearance and
//! package order: the editing commands of SRS chapter 6 sections 8 to 11,
//! 35, 37 and 51.

use oa_model::codec::DiagramRect;
use oa_model::{DiagramObject, ElementId};

use super::Exec;
use crate::command::Command;
use crate::edit::{Arrangement, DiagramOptionsPatch, LinkAppearance, ZOrder};
use crate::error::{AppError, AppResult};
use crate::refs::Ref;

/// The placed objects of `elements` on a diagram, in the order given.
fn objects_of(
    objects: &[DiagramObject],
    x: &Exec<'_>,
    elements: &[Ref],
    diagram: &str,
) -> AppResult<Vec<ElementId>> {
    let mut out = Vec::new();
    for r in elements {
        let e = x.resolver().element(r)?;
        if !objects.iter().any(|o| o.element == e.id) {
            return Err(AppError::invalid(format!(
                "{} is not on diagram {diagram}",
                e.name
            )));
        }
        if !out.contains(&e.id) {
            out.push(e.id);
        }
    }
    Ok(out)
}

/// The new front-to-back order of the objects after a z-order change.
/// `order` lists element ids front first; `moved` are the selected ones.
pub(crate) fn reorder(order: &[ElementId], moved: &[ElementId], change: ZOrder) -> Vec<ElementId> {
    let is_moved = |id: &ElementId| moved.contains(id);
    match change {
        ZOrder::BringToTop => order
            .iter()
            .filter(|id| is_moved(id))
            .chain(order.iter().filter(|id| !is_moved(id)))
            .copied()
            .collect(),
        ZOrder::SendToBottom => order
            .iter()
            .filter(|id| !is_moved(id))
            .chain(order.iter().filter(|id| is_moved(id)))
            .copied()
            .collect(),
        ZOrder::BringForward => {
            let mut list = order.to_vec();
            for i in 1..list.len() {
                if is_moved(&list[i]) && !is_moved(&list[i - 1]) {
                    list.swap(i, i - 1);
                }
            }
            list
        }
        ZOrder::SendBackward => {
            let mut list = order.to_vec();
            for i in (0..list.len().saturating_sub(1)).rev() {
                if is_moved(&list[i]) && !is_moved(&list[i + 1]) {
                    list.swap(i, i + 1);
                }
            }
            list
        }
    }
}

/// The rectangle of `rect` arranged like `context`.
pub(crate) fn arranged(rect: DiagramRect, context: DiagramRect, how: Arrangement) -> DiagramRect {
    let (w, h) = (rect.width(), rect.height());
    let (cw, ch) = (context.width(), context.height());
    let cx = i64::midpoint(context.left, context.right);
    let cy = i64::midpoint(context.top, context.bottom);
    let at = |left: i64, top: i64| DiagramRect::from_xywh(left, top, w, h);
    match how {
        Arrangement::AlignLeft => at(context.left, rect.top),
        Arrangement::AlignRight => at(context.right - w, rect.top),
        Arrangement::AlignTop => at(rect.left, context.top),
        Arrangement::AlignBottom => at(rect.left, context.bottom - h),
        Arrangement::AlignCentersVertically => at(cx - w / 2, rect.top),
        Arrangement::AlignCentersHorizontally => at(rect.left, cy - h / 2),
        Arrangement::SameWidth => DiagramRect::from_xywh(rect.left, rect.top, cw, h),
        Arrangement::SameHeight => DiagramRect::from_xywh(rect.left, rect.top, w, ch),
        Arrangement::SameSize => DiagramRect::from_xywh(rect.left, rect.top, cw, ch),
    }
}

/// Rectangles spaced evenly between the outermost two (FR-DGM-369): in the
/// order of their left (or top) edges, the first and last stay, and the
/// ones between move so that every gap between neighbours is the same.
/// Sizes never change; a remainder of the division goes to the first gaps.
pub(crate) fn spaced(rects: &[DiagramRect], horizontal: bool) -> Vec<DiagramRect> {
    let start = |r: &DiagramRect| if horizontal { r.left } else { r.top };
    let extent = |r: &DiagramRect| if horizontal { r.width() } else { r.height() };
    let mut order: Vec<usize> = (0..rects.len()).collect();
    order.sort_by_key(|&i| (start(&rects[i]), i));
    let mut out = rects.to_vec();
    let (Some(&first), Some(&last)) = (order.first(), order.last()) else {
        return out;
    };
    if order.len() < 3 {
        return out;
    }
    let span = start(&rects[last]) + extent(&rects[last]) - start(&rects[first]);
    let total: i64 = order.iter().map(|&i| extent(&rects[i])).sum();
    let gaps = i64::try_from(order.len() - 1).unwrap_or(1);
    let free = span - total;
    let (gap, mut extra) = (free.div_euclid(gaps), free.rem_euclid(gaps));
    let mut at = start(&rects[first]);
    for &i in &order {
        let r = rects[i];
        out[i] = if horizontal {
            DiagramRect::from_xywh(at, r.top, r.width(), r.height())
        } else {
            DiagramRect::from_xywh(r.left, at, r.width(), r.height())
        };
        at += extent(&r) + gap;
        if extra > 0 {
            at += 1;
            extra -= 1;
        }
    }
    out
}

/// FR-DGM-369: spaces three or more placed elements evenly.
pub(super) fn space_evenly(
    x: &mut Exec<'_>,
    diagram: &Ref,
    elements: &[Ref],
    horizontal: bool,
) -> AppResult<()> {
    let d = x.resolver().diagram(diagram)?;
    let objects = x.model().diagram_objects(d.id)?;
    let chosen = objects_of(&objects, x, elements, &d.name)?;
    if chosen.len() < 3 {
        return Err(AppError::invalid(
            "select three or more elements to space them evenly",
        ));
    }
    let mut picked: Vec<DiagramObject> = objects
        .into_iter()
        .filter(|o| chosen.contains(&o.element))
        .collect();
    let rects: Vec<DiagramRect> = picked.iter().map(|o| o.rect).collect();
    for (o, rect) in picked.iter_mut().zip(spaced(&rects, horizontal)) {
        if o.rect != rect {
            o.rect = rect;
            x.w.update_diagram_object(o)?;
        }
    }
    Ok(())
}

/// FR-DGM-361: sizes placed elements to fit their content, keeping their
/// top left corner; without a renderer, the type's default size.
pub(super) fn autosize(x: &mut Exec<'_>, diagram: &Ref, elements: &[Ref]) -> AppResult<()> {
    let d = x.resolver().diagram(diagram)?;
    let objects = x.model().diagram_objects(d.id)?;
    let chosen = objects_of(&objects, x, elements, &d.name)?;
    let mut picked: Vec<DiagramObject> = objects
        .into_iter()
        .filter(|o| chosen.contains(&o.element))
        .collect();
    let sizes = if let Some(sizes) = super::diagrams::auto_sizes(x, &d, &picked)? {
        sizes
    } else {
        let mut sizes = Vec::new();
        for o in &picked {
            let size = x
                .notation
                .type_default_size(x.model().element(o.element)?.element_type.as_str());
            #[expect(clippy::cast_possible_truncation, reason = "whole pixel sizes")]
            sizes.push((size.width.round() as i64, size.height.round() as i64));
        }
        sizes
    };
    for (o, (w, h)) in picked.iter_mut().zip(sizes) {
        let rect = DiagramRect::from_xywh(o.rect.left, o.rect.top, w.max(1), h.max(1));
        if o.rect != rect {
            o.rect = rect;
            x.w.update_diagram_object(o)?;
        }
    }
    Ok(())
}

fn set_flag(list: &mut oa_model::codec::KvList, key: &str, value: Option<bool>) {
    if let Some(v) = value {
        list.set(key, if v { "1" } else { "0" });
    }
}

fn apply_options(d: &mut oa_model::Diagram, o: &DiagramOptionsPatch) {
    let inv = |v: Option<bool>| v.map(|v| !v);
    set_flag(&mut d.options, "UseAlias", o.use_alias);
    set_flag(
        &mut d.options,
        "HideEStereo",
        inv(o.show_element_stereotypes),
    );
    set_flag(&mut d.options, "HideAtts", inv(o.show_attributes));
    set_flag(&mut d.options, "HideOps", inv(o.show_operations));
    set_flag(&mut d.style_ex, "ShowNotes", o.show_notes);
    set_flag(&mut d.options, "ShowTags", o.show_tags);
    set_flag(&mut d.options, "ShowCons", o.show_constraints);
    if let Some(v) = o.show_package_contents {
        d.show_package_contents = v;
    }
    if let Some(v) = o.show_foreign {
        d.show_foreign = v;
    }
    set_flag(&mut d.style_ex, "HideQuals", inv(o.show_qualifiers));
    set_flag(
        &mut d.options,
        "HideStereo",
        inv(o.show_feature_stereotypes),
    );
    set_flag(&mut d.style_ex, "ShowOpRetType", o.show_return_type);
    set_flag(&mut d.options, "HideProps", inv(o.show_property_string));
    set_flag(&mut d.style_ex, "SuppressBrackets", o.suppress_brackets);
    if let Some(v) = o.show_public {
        d.show_public = v;
    }
    if let Some(v) = o.show_protected {
        d.show_protected = v;
    }
    if let Some(v) = o.show_private {
        d.show_private = v;
    }
    set_flag(&mut d.style_ex, "AttPkg", o.show_package);
    if let Some(types) = o.attribute_types {
        d.style_ex
            .set("VisibleAttributeDetail", if types { "0" } else { "1" });
    }
    if let Some(p) = o.parameters {
        d.options.set("OpParams", p.code().to_string());
    }
    set_flag(
        &mut d.style_ex,
        "SuppConnectorLabels",
        o.suppress_connector_labels,
    );
}

fn set_link_appearance(link: &mut oa_model::DiagramLink, a: LinkAppearance) -> AppResult<()> {
    match a.color {
        Some(c) => link.style.set_color(c),
        None => {
            link.style.0.remove("Color");
        }
    }
    match a.width {
        Some(w) if (1..=5).contains(&w) => link.style.set_width(w),
        Some(_) => {
            return Err(AppError::invalid("a connector line width is 1 to 5 pixels"));
        }
        None => {
            link.style.0.remove("LWidth");
        }
    }
    Ok(())
}

pub(super) fn run(x: &mut Exec<'_>, command: &Command) -> AppResult<()> {
    match command {
        Command::SetZOrder {
            diagram,
            elements,
            order,
        } => {
            let d = x.resolver().diagram(diagram)?;
            let mut objects = x.model().diagram_objects(d.id)?;
            let moved = objects_of(&objects, x, elements, &d.name)?;
            // Front first: z-order 1 is in front.
            objects.sort_by_key(|o| o.z_order);
            let current: Vec<ElementId> = objects.iter().map(|o| o.element).collect();
            let next = reorder(&current, &moved, *order);
            for (index, element) in next.iter().enumerate() {
                let z = i64::try_from(index).unwrap_or(i64::MAX - 1) + 1;
                if let Some(o) = objects.iter_mut().find(|o| o.element == *element)
                    && o.z_order != z
                {
                    o.z_order = z;
                    x.w.update_diagram_object(o)?;
                }
            }
            Ok(())
        }
        Command::ArrangeObjects {
            diagram,
            elements,
            context,
            arrangement,
        } => {
            let d = x.resolver().diagram(diagram)?;
            let objects = x.model().diagram_objects(d.id)?;
            let changed = objects_of(&objects, x, elements, &d.name)?;
            let context = objects_of(&objects, x, std::slice::from_ref(context), &d.name)?;
            let context_rect = objects
                .iter()
                .find(|o| Some(&o.element) == context.first())
                .map(|o| o.rect)
                .ok_or_else(|| AppError::invalid("the context element is not on the diagram"))?;
            for mut o in objects {
                if !changed.contains(&o.element) || Some(&o.element) == context.first() {
                    continue;
                }
                let rect = arranged(o.rect, context_rect, *arrangement);
                if rect != o.rect {
                    o.rect = rect;
                    x.w.update_diagram_object(&o)?;
                }
            }
            Ok(())
        }
        Command::SetDiagramOptions { diagram, options } => {
            let mut d = x.resolver().diagram(diagram)?;
            apply_options(&mut d, options);
            Ok(x.w.update_diagram(&d)?)
        }
        Command::SetLinkAppearance {
            diagram,
            connector,
            appearance,
        } => {
            let d = x.resolver().diagram(diagram)?;
            let c = x.resolver().connector(connector)?;
            let mut link = x
                .model()
                .diagram_links(d.id)?
                .into_iter()
                .find(|l| l.connector == c.id)
                .ok_or_else(|| {
                    AppError::invalid(format!("the connector is not shown on {}", d.name))
                })?;
            set_link_appearance(&mut link, *appearance)?;
            Ok(x.w.update_diagram_link(&link)?)
        }
        Command::ReorderPackage { package, position } => {
            let p = x.resolver().package(package)?;
            let mut siblings = match p.parent {
                Some(parent) => x.model().child_packages(parent)?,
                None => x.model().root_packages()?,
            };
            siblings.retain(|s| s.id != p.id);
            let at = usize::try_from((*position).max(0))
                .unwrap_or(usize::MAX)
                .min(siblings.len());
            siblings.insert(at, p);
            for (index, mut sibling) in siblings.into_iter().enumerate() {
                let wanted = Some(i64::try_from(index).unwrap_or(i64::MAX));
                if sibling.position != wanted {
                    sibling.position = wanted;
                    x.w.update_package(&sibling)?;
                }
            }
            Ok(())
        }
        _ => Err(AppError::invalid("command routed to the wrong executor")),
    }
}

#[cfg(test)]
mod tests {
    use oa_model::ElementId;
    use oa_model::codec::DiagramRect;

    use super::{arranged, reorder, spaced};
    use crate::edit::{Arrangement, ZOrder};

    /// FR-DGM-369: equal gaps between the outermost two, sizes kept.
    #[test]
    fn spacing_evens_the_gaps() {
        let rects = [
            DiagramRect::from_xywh(0, 0, 10, 10),
            DiagramRect::from_xywh(100, 5, 30, 10),
            DiagramRect::from_xywh(15, 9, 20, 10),
        ];
        let out = spaced(&rects, true);
        // Span 0..130, sizes 60, so two gaps of 35.
        assert_eq!(out[0], rects[0]);
        assert_eq!(out[1], rects[1]);
        assert_eq!(out[2], DiagramRect::from_xywh(45, 9, 20, 10));
        let column = [
            DiagramRect::from_xywh(0, 0, 10, 10),
            DiagramRect::from_xywh(0, 11, 10, 20),
            DiagramRect::from_xywh(0, 91, 10, 10),
        ];
        // Span 0..101, sizes 40, so gaps of 31 and 30.
        assert_eq!(
            spaced(&column, false)[1],
            DiagramRect::from_xywh(0, 41, 10, 20)
        );
        assert_eq!(spaced(&rects[..2], true), rects[..2].to_vec());
    }

    fn ids(list: &[i64]) -> Vec<ElementId> {
        list.iter().map(|i| ElementId(*i)).collect()
    }

    /// FR-DGM-382: the four z-order changes, front first.
    #[test]
    fn z_order_changes() {
        let order = ids(&[1, 2, 3, 4]);
        let moved = ids(&[3]);
        assert_eq!(
            reorder(&order, &moved, ZOrder::BringToTop),
            ids(&[3, 1, 2, 4])
        );
        assert_eq!(
            reorder(&order, &moved, ZOrder::SendToBottom),
            ids(&[1, 2, 4, 3])
        );
        assert_eq!(
            reorder(&order, &moved, ZOrder::BringForward),
            ids(&[1, 3, 2, 4])
        );
        assert_eq!(
            reorder(&order, &moved, ZOrder::SendBackward),
            ids(&[1, 2, 4, 3])
        );
        let both = ids(&[2, 3]);
        assert_eq!(
            reorder(&order, &both, ZOrder::BringForward),
            ids(&[2, 3, 1, 4])
        );
        assert_eq!(
            reorder(&order, &both, ZOrder::BringToTop),
            ids(&[2, 3, 1, 4])
        );
        assert_eq!(
            reorder(&ids(&[1]), &ids(&[1]), ZOrder::SendBackward),
            ids(&[1])
        );
    }

    /// FR-DGM-367, FR-DGM-368, FR-DGM-363.
    #[test]
    fn arrangements_follow_the_context() {
        let context = DiagramRect::from_xywh(100, 100, 90, 70);
        let r = DiagramRect::from_xywh(300, 220, 60, 40);
        let xywh = |r: DiagramRect| (r.left, r.top, r.width(), r.height());
        assert_eq!(
            xywh(arranged(r, context, Arrangement::AlignLeft)),
            (100, 220, 60, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::AlignRight)),
            (130, 220, 60, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::AlignTop)),
            (300, 100, 60, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::AlignBottom)),
            (300, 130, 60, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::AlignCentersVertically)),
            (115, 220, 60, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::AlignCentersHorizontally)),
            (300, 115, 60, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::SameWidth)),
            (300, 220, 90, 40)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::SameHeight)),
            (300, 220, 60, 70)
        );
        assert_eq!(
            xywh(arranged(r, context, Arrangement::SameSize)),
            (300, 220, 90, 70)
        );
    }
}
