//! Moving, hiding and showing one connector label on a diagram
//! (FR-DGM-525, FR-DGM-526, FR-VIS-259).
//!
//! A label's place is stored in its slot of the link geometry as an offset
//! from the default position (y down, see `scene::LABEL_OFFSET_Y`), so a
//! moved label follows its line when the line changes.

use oa_model::codec::{LabelBox, LabelSlot};

use super::Exec;
use crate::error::{AppError, AppResult};
use crate::refs::Ref;

pub(super) fn run(
    x: &mut Exec<'_>,
    diagram: &Ref,
    connector: &Ref,
    slot: LabelSlot,
    moved_by: Option<(i64, i64)>,
    reset: bool,
    hidden: Option<bool>,
) -> AppResult<()> {
    let d = x.resolver().diagram(diagram)?;
    let c = x.resolver().connector(connector)?;
    let mut link = x
        .model()
        .diagram_links(d.id)?
        .into_iter()
        .find(|l| l.connector == c.id)
        .ok_or_else(|| {
            AppError::invalid(format!("the connector is not shown on diagram {}", d.name))
        })?;
    let mut label = link
        .geometry
        .label(slot)
        .unwrap_or_else(|| LabelBox::parse(""));
    if reset {
        label.set_offset(0, 0);
    }
    if let Some((dx, dy)) = moved_by {
        let (ox, oy) = label.offset();
        label.set_offset(ox + dx, oy + dy);
    }
    if let Some(h) = hidden {
        label.set_hidden(h);
    }
    link.geometry.set_label(slot, Some(&label));
    Ok(x.w.update_diagram_link(&link)?)
}
