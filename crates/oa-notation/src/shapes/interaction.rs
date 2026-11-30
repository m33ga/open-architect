//! Interaction notation: Combined Fragments, Interaction Uses, Diagram and
//! Interaction frames (FR-VIS-183, FR-VIS-184, FR-VIS-193) and State
//! Invariants and Continuations (Table VIS-T4).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::activity::{boxed, name_block};
use super::classifier::PLAIN_X;
use super::state::region_rects;
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, layout_lines, lines_height,
    lines_width,
};
use crate::{DrawOp, ElementContent, Stroke};

/// Padding left and right of the tab text.
const TAB_PAD: f64 = 5.0;
/// Height of the vertical part of the tab's right side; the rest is the
/// 45 degree chamfer (`d-fragment.png`).
const TAB_VERTICAL: f64 = 5.0;
/// Gap between an operand divider and its guard.
const GUARD_GAP: f64 = 3.0;

/// A frame with a title tab in the top left corner and a transparent body:
/// Combined Fragment (operator keyword and name, operands with guards),
/// Interaction Use (`ref` and the referenced name centred) and Diagram
/// Frame (`sd` and the name).
#[derive(Debug)]
pub(crate) struct FrameShape {
    /// Keyword used when the element has none.
    pub(crate) keyword: Option<&'static str>,
    /// Show the name centred in the body instead of in the tab.
    pub(crate) centred_name: bool,
}

impl FrameShape {
    fn tab_text(&self, el: &ElementContent) -> String {
        let keyword = el.keyword.as_deref().or(self.keyword).unwrap_or_default();
        if self.centred_name || el.name.is_empty() {
            keyword.to_owned()
        } else if keyword.is_empty() {
            el.name.clone()
        } else {
            format!("{keyword} {}", el.name)
        }
    }

    /// Size of the tab and the points of its outline.
    fn tab(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> (Size, Vec<Point>) {
        let style = ctx.style.font.clone().with_bold(true);
        let text_w = ctx.measure(&self.tab_text(el), &style);
        let h = (ctx.line_height() + 4.0).ceil();
        let chamfer = h - TAB_VERTICAL;
        let w = (TAB_PAD + text_w + TAB_PAD + chamfer)
            .ceil()
            .min(rect.width());
        let (l, t) = (rect.left(), rect.top());
        (
            Size::new(w, h),
            vec![
                Point::new(l, t),
                Point::new(l + w, t),
                Point::new(l + w, t + TAB_VERTICAL),
                Point::new(l + w - chamfer, t + h),
                Point::new(l, t + h),
            ],
        )
    }
}

impl NativeShape for FrameShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let lw = ctx.style.line_width;
        let (tab, points) = self.tab(ctx, el, rect);
        let mut tab_path = Path::new();
        tab_path.polygon(&points);
        let tab_rect = Rect::new(rect.left(), rect.top(), tab.width, tab.height);
        if self.centred_name {
            // An Interaction Use is filled like other elements
            // (`exampleofaninteractionoverviewdiagram.png`: the `ref` frames
            // carry the classic gradient across the whole body).
            let mut body = Path::new();
            body.rect(rect);
            ops.push(DrawOp::Fill {
                path: body,
                paint: ctx.style.fill_paint(rect),
            });
        } else {
            // FR-VIS-184: a fragment's body stays transparent, only the tab
            // is filled.
            ops.push(DrawOp::Fill {
                path: tab_path,
                paint: ctx.style.fill_paint(tab_rect),
            });
        }
        let i = border_rect(rect, lw);
        let off = lw / 2.0;
        let mut p = Path::new();
        p.rect(i);
        p.move_to(Point::new(points[1].x - off, i.top()))
            .line_to(Point::new(points[2].x - off, points[2].y))
            .line_to(Point::new(points[3].x - off, points[3].y - off))
            .line_to(Point::new(i.left(), points[4].y - off));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: ctx.style.border(),
        });
        let style = ctx.style.font.clone().with_bold(true);
        let m = ctx.fonts.line_metrics(&style);
        ops.push(DrawOp::Text {
            origin: Point::new(
                rect.left() + TAB_PAD,
                rect.top() + ((tab.height - m.height) / 2.0).round() + m.ascent,
            ),
            text: self.tab_text(el),
            style,
            color: ctx.style.text,
        });
        if self.centred_name && !el.name.is_empty() {
            let lines = name_block(ctx, el, None, rect.width() - 2.0 * PLAIN_X);
            let h = lines_height(ctx.fonts, &lines);
            let top = (rect.top() + (rect.height() - h) / 2.0)
                .round()
                .max(rect.top() + tab.height);
            ops.extend(
                layout_lines(
                    ctx.fonts,
                    &lines,
                    rect.left() + PLAIN_X,
                    rect.width() - 2.0 * PLAIN_X,
                    top,
                )
                .0,
            );
        }
        ops.extend(operands(ctx, el, rect, tab.height));
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let (tab, _) = self.tab(ctx, el, Rect::new(0.0, 0.0, f64::INFINITY, f64::INFINITY));
        Size::new(tab.width + 10.0, tab.height + 10.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}

/// Operand dividers and guards of a Combined Fragment (FR-VIS-183): dashed
/// lines across the frame, each guard in brackets at the top left of its
/// operand, the first one below the tab.
fn operands(ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect, tab_h: f64) -> Vec<DrawOp> {
    let mut ops = Vec::new();
    let lw = ctx.style.line_width;
    let mut p = Path::new();
    for (i, (r, operand)) in region_rects(el, rect).iter().zip(&el.regions).enumerate() {
        let mut label_top = r.top() + GUARD_GAP;
        if i == 0 {
            label_top = rect.top() + tab_h + GUARD_GAP;
        } else {
            let y = r.top().round() + lw / 2.0;
            p.move_to(Point::new(rect.left(), y))
                .line_to(Point::new(rect.right(), y));
        }
        if !operand.label.is_empty() {
            let text = if operand.label.starts_with('[') {
                operand.label.clone()
            } else {
                format!("[{}]", operand.label)
            };
            let line = TextLine::new(text, ctx.style.font.clone(), ctx.style.text, Align::Left);
            ops.extend(
                layout_lines(
                    ctx.fonts,
                    std::slice::from_ref(&line),
                    rect.left() + PLAIN_X,
                    rect.width(),
                    label_top,
                )
                .0,
            );
        }
    }
    if !p.is_empty() {
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(ctx.style.line, lw).dashed(&ctx.profile.dash),
        });
    }
    ops
}

/// State Invariant and Continuation: a box with fully rounded ends and the
/// name centred (`d-statecontinuation.png`).
#[derive(Debug)]
pub(crate) struct ContinuationShape;

impl ContinuationShape {
    fn radius(rect: Rect) -> f64 {
        (rect.height() / 2.0).min(rect.width() / 2.0)
    }
}

impl NativeShape for ContinuationShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let r = Self::radius(rect);
        let mut outline = Path::new();
        outline.rounded_rect(rect, r);
        let mut border = Path::new();
        border.rounded_rect(border_rect(rect, ctx.style.line_width), r);
        let area = rect.inflate(-3.0);
        let lines = name_block(ctx, el, None, (area.width() - r).max(1.0));
        boxed(ctx, &outline, &border, area, &lines, None)
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = name_block(ctx, el, None, f64::INFINITY);
        let h = (lines_height(ctx.fonts, &lines) + 8.0).ceil();
        Size::new((lines_width(ctx.fonts, &lines) + h).ceil(), h)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::RoundedRect {
            rect,
            radius: Self::radius(rect),
        }
    }
}
