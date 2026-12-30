//! Placement and layout of timing diagrams (FR-UML-228 to FR-UML-242):
//! the State and Value Lifelines are bands of one width stacked top
//! down, each sharing its top border with the bottom border of the one
//! above, as Enterprise Architect's example timing diagram stacks them.
//! Enterprise Architect draws the time ruler below the lowest one,
//! outside its rectangle.

use oa_model::codec::DiagramRect;
use oa_model::{Diagram, DiagramObject, Element};

use super::Exec;
use crate::command::Placement;
use crate::error::AppResult;
use crate::timing::{
    DEFAULT_HEIGHT, axis, axis_end, is_timeline, is_value_lifeline, latest_time, lifeline_width,
    set_axis_end,
};

/// Left and top margin of a laid out timing diagram.
const MARGIN: i64 = 20;
/// Distance between two states of a laid out State Lifeline: Enterprise
/// Architect spreads the states evenly, `height / (states + 1)` apart.
const STATE_PITCH: i64 = 30;

/// The height of a lifeline: a new lifeline's height, taller when a
/// State Lifeline's states need more room.
fn band_height(x: &Exec<'_>, e: &Element) -> AppResult<i64> {
    if is_value_lifeline(e) {
        return Ok(DEFAULT_HEIGHT);
    }
    let states = crate::timing::timeline(x.model(), e)?.states.len();
    let states = i64::try_from(states).unwrap_or(i64::MAX / STATE_PITCH - 1);
    Ok(DEFAULT_HEIGHT.max(STATE_PITCH * (states + 1)))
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

/// Fits the axis of `d` to its times: when they run past its end, or
/// when it still has the default range, the end becomes a little after
/// the latest time.
fn fit_axis(x: &mut Exec<'_>, d: &Diagram) -> AppResult<Diagram> {
    let mut d = d.clone();
    let Some(last) = latest_time(x.model(), &d)? else {
        return Ok(d);
    };
    let current = axis(&d);
    let untouched = current.start == 0.0 && (current.end - 100.0).abs() < f64::EPSILON;
    if last > current.start && (last > current.end || untouched) {
        let end = axis_end(last - current.start) + current.start;
        if (end - current.end).abs() > f64::EPSILON {
            set_axis_end(&mut d, end);
            x.w.update_diagram(&d)?;
        }
    }
    Ok(d)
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
    let Some((last, _)) = lines.last() else {
        let d = fit_axis(x, d)?;
        return Ok(Some(DiagramRect::from_xywh(
            placement.x.unwrap_or(MARGIN),
            placement.y.unwrap_or(MARGIN),
            lifeline_width(&axis(&d)),
            height,
        )));
    };
    // Bands share their borders.
    Ok(Some(DiagramRect::from_xywh(
        last.rect.left,
        last.rect.bottom - 1,
        last.rect.width(),
        height,
    )))
}

/// Lays a timing diagram out: the axis fitted to the times, the
/// lifelines in their order top down, one width wide enough for the
/// axis, each as tall as its states need.
pub(crate) fn layout(x: &mut Exec<'_>, d: &Diagram) -> AppResult<()> {
    let d = fit_axis(x, d)?;
    let lines = lifelines(x, &d)?;
    let width = lifeline_width(&axis(&d));
    let mut top = MARGIN;
    for (o, e) in &lines {
        let h = band_height(x, e)?;
        let rect = DiagramRect::from_xywh(MARGIN, top, width, h);
        if o.rect != rect {
            let mut moved = o.clone();
            moved.rect = rect;
            x.w.update_diagram_object(&moved)?;
        }
        top += h - 1;
    }
    // The messages leave from the borders that now face each other.
    let mut seen = std::collections::HashSet::new();
    for (_, e) in &lines {
        for c in x.model().element_connectors(e.id)? {
            if c.diagram != Some(d.id)
                || c.connector_type != oa_model::ConnectorType::Sequence
                || !seen.insert(c.id)
            {
                continue;
            }
            let mut finished = c.clone();
            crate::timing::finish_message(x.model(), &d, &mut finished)?;
            if finished != c {
                x.w.update_connector(&finished)?;
            }
        }
    }
    Ok(())
}
