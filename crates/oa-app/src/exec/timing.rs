//! Placement and layout of timing diagrams (FR-UML-228 to FR-UML-242):
//! the State and Value Lifelines are bands of one width stacked top
//! down, as `exampleofatimingdiagram.png` shows them; the lowest one
//! carries the time ruler.

use oa_model::codec::DiagramRect;
use oa_model::{Diagram, DiagramObject, Element};
use oa_notation::TimeAxis;

use super::Exec;
use crate::command::Placement;
use crate::error::AppResult;
use crate::timing::{axis, is_timeline, lifeline_width};

/// Left and top margin of a laid out timing diagram.
const MARGIN: i64 = 20;

#[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
fn band_height(x: &Exec<'_>, e: &Element) -> AppResult<i64> {
    // A Value Lifeline writes its values on one band.
    let states = if crate::timing::is_value_lifeline(e) {
        0
    } else {
        oa_repo::timeline(&x.model().cross_references(&e.guid)?).map_or(0, |t| t.states.len())
    };
    Ok(oa_notation::timeline_height(states).round() as i64)
}

#[expect(clippy::cast_possible_truncation, reason = "whole pixels")]
const fn ruler() -> i64 {
    TimeAxis::RULER as i64
}

/// The timing lifelines placed on `d`, top down.
fn lifelines(x: &Exec<'_>, d: &Diagram) -> AppResult<Vec<(DiagramObject, Element)>> {
    let mut out = Vec::new();
    for o in x.model().diagram_objects(d.id)? {
        let e = x.model().element(o.element)?;
        if is_timeline(&e) {
            out.push((o, e));
        }
    }
    out.sort_by_key(|(o, _)| (o.rect.top, o.rect.left));
    Ok(out)
}

/// Where a new lifeline goes on a timing diagram: below the others, as
/// wide as they are, wherever it was dropped; the first one where it was
/// dropped. `None` for other elements and other diagrams.
pub(crate) fn placement_rect(
    x: &mut Exec<'_>,
    d: &Diagram,
    element: &Element,
    placement: &Placement,
) -> AppResult<Option<DiagramRect>> {
    if d.diagram_type.as_str() != "Timing" || !is_timeline(element) {
        return Ok(None);
    }
    let lines = lifelines(x, d)?;
    let height = band_height(x, element)?;
    let width = lifeline_width(&axis(x.model(), d)?);
    let Some((last, _)) = lines.last() else {
        return Ok(Some(DiagramRect::from_xywh(
            placement.x.unwrap_or(MARGIN),
            placement.y.unwrap_or(MARGIN),
            width,
            height + ruler(),
        )));
    };
    // The lowest lifeline hands the ruler on to the new one; bands share
    // their borders.
    let mut moved = last.clone();
    moved.rect.bottom -= ruler();
    x.w.update_diagram_object(&moved)?;
    Ok(Some(DiagramRect::from_xywh(
        last.rect.left,
        moved.rect.bottom - 1,
        last.rect.width(),
        height + ruler() + 1,
    )))
}

/// Lays a timing diagram out: the lifelines in their order top down, one
/// width wide enough for the time axis, each as tall as its states need.
pub(crate) fn layout(x: &mut Exec<'_>, d: &Diagram) -> AppResult<()> {
    let lines = lifelines(x, d)?;
    let width = lifeline_width(&axis(x.model(), d)?);
    let mut top = MARGIN;
    let n = lines.len();
    for (k, (o, e)) in lines.iter().enumerate() {
        let mut h = band_height(x, e)?;
        if k + 1 == n {
            h += ruler();
        }
        let rect = DiagramRect::from_xywh(MARGIN, top, width, h + 1);
        if o.rect != rect {
            let mut moved = o.clone();
            moved.rect = rect;
            x.w.update_diagram_object(&moved)?;
        }
        top += h;
    }
    Ok(())
}
