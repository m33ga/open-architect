//! State notation: simple and composite States with internal behaviours,
//! regions and the submachine sign (FR-VIS-177, Table VIS-T4), and the
//! region subdivision shared with fragments and structured activities.

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::activity::name_block;
use super::classifier::{COMPARTMENT_PADDING, PLAIN_X};
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, layout_lines, lines_height,
    lines_width,
};
use crate::{CompartmentKind, DrawOp, ElementContent, Stroke};

/// Corner radius of a State (`d-state.png`: about 16 px on 120 x 60).
const STATE_RADIUS: f64 = 16.0;
/// Size of the submachine sign (UML 2.5.1 figure 14.14).
const SUBMACHINE_SIGN: f64 = 16.0;
/// Dash pattern of region dividers.
const DIVIDER_DASH: [f64; 2] = [5.0, 3.0];

/// The rectangles of the regions of `el` inside `area`: stacked from the
/// top, or side by side when `el.vertical`. A region's stored size is its
/// extent across the division; the last region and regions without a size
/// share what is left.
pub(crate) fn region_rects(el: &ElementContent, area: Rect) -> Vec<Rect> {
    let n = el.regions.len();
    if n == 0 {
        return Vec::new();
    }
    let total = if el.vertical {
        area.width()
    } else {
        area.height()
    };
    let fixed: f64 = el.regions[..n - 1]
        .iter()
        .filter_map(|r| r.size)
        .map(|s| s.max(0.0))
        .sum();
    let flexible = el.regions[..n - 1]
        .iter()
        .filter(|r| r.size.is_none())
        .count()
        + 1;
    #[expect(clippy::cast_precision_loss, reason = "region counts are small")]
    let share = ((total - fixed) / flexible as f64).max(0.0);
    let mut rects = Vec::with_capacity(n);
    let mut at = 0.0;
    for (i, r) in el.regions.iter().enumerate() {
        let extent = if i + 1 == n {
            (total - at).max(0.0)
        } else {
            r.size
                .map_or(share, |s| s.max(0.0))
                .min((total - at).max(0.0))
        };
        rects.push(if el.vertical {
            Rect::new(area.left() + at, area.top(), extent, area.height())
        } else {
            Rect::new(area.left(), area.top() + at, area.width(), extent)
        });
        at += extent;
    }
    rects
}

/// Dashed dividers between the regions of `el` below `top`, with each
/// region's label at its top left (in brackets when `brackets`, for
/// operand guards, FR-VIS-183).
pub(crate) fn region_ops(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    area: Rect,
    dash: &[f64],
    brackets: bool,
) -> Vec<DrawOp> {
    let mut ops = Vec::new();
    let rects = region_rects(el, area);
    let lw = ctx.style.line_width;
    let mut p = Path::new();
    for (i, (r, region)) in rects.iter().zip(&el.regions).enumerate() {
        if i > 0 {
            if el.vertical {
                let x = r.left().round() + lw / 2.0;
                p.move_to(Point::new(x, r.top()))
                    .line_to(Point::new(x, r.bottom()));
            } else {
                let y = r.top().round() + lw / 2.0;
                p.move_to(Point::new(r.left(), y))
                    .line_to(Point::new(r.right(), y));
            }
        }
        if !region.label.is_empty() {
            let text = if brackets && !region.label.starts_with('[') {
                format!("[{}]", region.label)
            } else {
                region.label.clone()
            };
            let line = TextLine::new(text, ctx.style.font.clone(), ctx.style.text, Align::Left);
            ops.extend(
                layout_lines(
                    ctx.fonts,
                    std::slice::from_ref(&line),
                    r.left() + PLAIN_X,
                    r.width(),
                    r.top() + COMPARTMENT_PADDING,
                )
                .0,
            );
        }
    }
    if !p.is_empty() {
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(ctx.style.line, lw).dashed(dash),
        });
    }
    ops
}

/// [`region_ops`] for the area of `rect` below `top`.
pub(crate) fn region_dividers(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    rect: Rect,
    top: f64,
    dash: &[f64],
) -> Vec<DrawOp> {
    let area = Rect::new(
        rect.left(),
        top,
        rect.width(),
        (rect.bottom() - top).max(0.0),
    );
    region_ops(ctx, el, area, dash, false)
}

/// State, composite State and State Machine.
#[derive(Debug)]
pub(crate) struct StateShape;

impl StateShape {
    fn radius(rect: Rect) -> f64 {
        STATE_RADIUS
            .min(rect.height() / 2.0)
            .min(rect.width() / 2.0)
    }

    /// Internal behaviour lines, left aligned (FR-VIS-177).
    fn behaviours(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<TextLine> {
        el.compartments
            .iter()
            .filter(|c| c.kind == CompartmentKind::Behaviors)
            .flat_map(|c| c.items.iter())
            .map(|f| {
                TextLine::new(
                    f.text.clone(),
                    ctx.style.font.clone(),
                    ctx.style.label_text,
                    Align::Left,
                )
            })
            .collect()
    }
}

impl NativeShape for StateShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let r = Self::radius(rect);
        let mut outline = Path::new();
        outline.rounded_rect(rect, r);
        if let Some(s) = ctx.shadow(&outline) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: outline.clone(),
            paint: ctx.style.fill_paint(rect),
        });
        ops.push(DrawOp::PushClip(outline));
        let pad = ctx.profile.name_padding;
        let name = name_block(ctx, el, None, rect.width() - 2.0 * PLAIN_X);
        let name_h = lines_height(ctx.fonts, &name);
        let behaviours = Self::behaviours(ctx, el);
        let divided = !behaviours.is_empty() || ctx.options.state_compartment;
        let simple = !divided && el.regions.is_empty();
        let name_top = if simple && ctx.profile.name_at_top {
            // Enterprise Architect 17.2 starts it 3 px below the top.
            rect.top() + 3.0
        } else if simple {
            // A simple State centres its name (`d-state.png`).
            (rect.top() + (rect.height() - name_h) / 2.0)
                .round()
                .max(rect.top() + pad / 2.0)
        } else {
            rect.top() + pad / 2.0
        };
        ops.extend(
            layout_lines(
                ctx.fonts,
                &name,
                rect.left() + PLAIN_X,
                rect.width() - 2.0 * PLAIN_X,
                name_top,
            )
            .0,
        );
        let lw = ctx.style.line_width;
        // The divider runs right under the name, without padding below it:
        // `exampleofastatemachineorstatechart.png` draws it 16 px below
        // the top of a State with a 13 px Tahoma name starting 3 px down.
        let mut y = (name_top + name_h).floor();
        if divided {
            let mut d = Path::new();
            d.move_to(Point::new(rect.left(), y + lw / 2.0))
                .line_to(Point::new(rect.right(), y + lw / 2.0));
            ops.push(DrawOp::Stroke {
                path: d,
                stroke: Stroke::solid(ctx.style.divider, lw),
            });
            let (text, h) = layout_lines(
                ctx.fonts,
                &behaviours,
                rect.left() + PLAIN_X,
                rect.width() - 2.0 * PLAIN_X,
                y + COMPARTMENT_PADDING,
            );
            ops.extend(text);
            y += h + 2.0 * COMPARTMENT_PADDING;
        }
        if !el.regions.is_empty() {
            if !divided {
                let mut d = Path::new();
                d.move_to(Point::new(rect.left(), y + lw / 2.0))
                    .line_to(Point::new(rect.right(), y + lw / 2.0));
                ops.push(DrawOp::Stroke {
                    path: d,
                    stroke: Stroke::solid(ctx.style.divider, lw),
                });
            }
            ops.extend(region_dividers(ctx, el, rect, y, &DIVIDER_DASH));
        }
        ops.push(DrawOp::PopClip);
        let mut border = Path::new();
        border.rounded_rect(border_rect(rect, lw), r);
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: ctx.style.border(),
        });
        if el.composite {
            ops.push(submachine_sign(ctx, rect));
        }
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let name = name_block(ctx, el, None, f64::INFINITY);
        let behaviours = Self::behaviours(ctx, el);
        let pad = ctx.profile.name_padding;
        let w =
            lines_width(ctx.fonts, &name).max(lines_width(ctx.fonts, &behaviours)) + 2.0 * PLAIN_X;
        let mut h = lines_height(ctx.fonts, &name) + pad;
        if !behaviours.is_empty() {
            h += lines_height(ctx.fonts, &behaviours) + 2.0 * COMPARTMENT_PADDING;
        }
        Size::new(w.ceil(), h.ceil())
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::RoundedRect {
            rect,
            radius: Self::radius(rect),
        }
    }
}

/// The submachine (composite) sign: two small rounded boxes joined by a
/// line, in the bottom right corner.
fn submachine_sign(ctx: &ShapeContext<'_>, rect: Rect) -> DrawOp {
    let w = SUBMACHINE_SIGN;
    let x = (rect.right() - STATE_RADIUS / 2.0 - w - 2.0).round() + 0.5;
    let y = (rect.bottom() - 10.0).round() + 0.5;
    let mut p = Path::new();
    p.rounded_rect(Rect::new(x, y - 2.0, 5.0, 4.0), 1.5);
    p.rounded_rect(Rect::new(x + w - 5.0, y - 2.0, 5.0, 4.0), 1.5);
    p.move_to(Point::new(x + 5.0, y))
        .line_to(Point::new(x + w - 5.0, y));
    DrawOp::Stroke {
        path: p,
        stroke: Stroke::solid(ctx.style.line, 1.0),
    }
}
