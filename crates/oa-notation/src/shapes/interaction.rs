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
use crate::{Color, DrawOp, ElementContent, Paint, ProfileId, Stroke};

/// How a frame's title tab, guards and dividers are measured.
#[derive(Debug, Clone, Copy)]
struct FrameMetrics {
    /// Padding left of the tab text.
    pad_left: f64,
    /// Padding right of the tab text, before the chamfer.
    pad_right: f64,
    /// Tab height beyond the line height.
    tab_extra: f64,
    /// Height of the vertical part of the tab's right side.
    vertical: f64,
    /// Horizontal run of the chamfer; 45 degrees when absent.
    run: Option<f64>,
    /// How far above the tab's middle its text is centred.
    text_raise: f64,
    /// Gap between the tab and the first guard.
    first_guard: f64,
    /// Gap between an operand divider and its guard.
    guard_gap: f64,
    /// Left of the guards.
    guard_x: f64,
    /// Dash of the operand dividers; the profile's when absent.
    divider_dash: Option<[f64; 2]>,
}

impl FrameMetrics {
    fn of(ctx: &ShapeContext<'_>) -> Self {
        if ctx.profile.id == ProfileId::Standard {
            // Enterprise Architect 17.2 at 100 percent
            // (`docs/research/vis-measurements.md`, "Fragments"): the tab's
            // bottom line 20 px below its top line, its right side 7 px down
            // and then 12 px left to the bottom; the first guard 2 px below
            // the tab, the others 5 px below their divider, 5 px from the
            // left; dividers dashed 4 px on, 3 off.
            Self {
                pad_left: 5.0,
                pad_right: 4.0,
                tab_extra: 8.0,
                vertical: 7.0,
                run: Some(12.0),
                text_raise: 1.0,
                first_guard: 2.0,
                guard_gap: 5.0,
                guard_x: 5.0,
                divider_dash: Some([4.0, 3.0]),
            }
        } else {
            // `d-fragment.png`: the right side 5 px down and then a 45
            // degree chamfer.
            Self {
                pad_left: 5.0,
                pad_right: 5.0,
                tab_extra: 4.0,
                vertical: 5.0,
                run: None,
                text_raise: 0.0,
                first_guard: 3.0,
                guard_gap: 3.0,
                guard_x: PLAIN_X,
                divider_dash: None,
            }
        }
    }
}

/// Colour of the one pixel shadow Enterprise Architect draws right of and
/// below a Combined Fragment.
const FRAGMENT_SHADOW: Color = Color::hex(0x5D_5D5D);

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
        let m = FrameMetrics::of(ctx);
        let style = ctx.style.font.clone().with_bold(true);
        let text_w = ctx.measure(&self.tab_text(el), &style);
        let h = (ctx.line_height() + m.tab_extra).ceil();
        let run = m.run.unwrap_or(h - m.vertical);
        let w = (m.pad_left + text_w + m.pad_right + run)
            .ceil()
            .min(rect.width());
        let (l, t) = (rect.left(), rect.top());
        (
            Size::new(w, h),
            vec![
                Point::new(l, t),
                Point::new(l + w, t),
                Point::new(l + w, t + m.vertical),
                Point::new(l + w - run, t + h),
                Point::new(l, t + h),
            ],
        )
    }
}

impl NativeShape for FrameShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let lw = ctx.style.line_width;
        let metrics = FrameMetrics::of(ctx);
        let ea = ctx.profile.id == ProfileId::Standard;
        let (tab, points) = self.tab(ctx, el, rect);
        let mut tab_path = Path::new();
        tab_path.polygon(&points);
        let tab_rect = Rect::new(rect.left(), rect.top(), tab.width, tab.height);
        if self.centred_name {
            // An Interaction Use is filled like other elements
            // (`exampleofaninteractionoverviewdiagram.png`: the `ref` frames
            // carry the classic gradient across the whole body); Enterprise
            // Architect fills it flat and casts the element shadow.
            let mut body = Path::new();
            body.rect(rect);
            if let Some(s) = ctx.shadow(&body) {
                ops.push(s);
            }
            ops.push(DrawOp::Fill {
                path: body,
                paint: if ea {
                    Paint::Solid(ctx.style.fill_start)
                } else {
                    ctx.style.fill_paint(rect)
                },
            });
        } else {
            if ctx.style.shadow.is_some() {
                // Enterprise Architect's fragment shadow: one dark pixel
                // right of the right edge from 2 px below the top and below
                // the bottom edge from 2 px right of the left.
                let (r, b) = (rect.right() + 0.5, rect.bottom() + 0.5);
                let mut p = Path::new();
                p.move_to(Point::new(r, rect.top() + 2.0))
                    .line_to(Point::new(r, b))
                    .line_to(Point::new(rect.left() + 2.0, b));
                ops.push(DrawOp::Stroke {
                    path: p,
                    stroke: Stroke::solid(FRAGMENT_SHADOW, 1.0),
                });
            }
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
                rect.left() + metrics.pad_left,
                rect.top()
                    + ((tab.height - 2.0 * metrics.text_raise - m.height) / 2.0).round()
                    + m.ascent,
            ),
            text: self.tab_text(el),
            style,
            color: ctx.style.text,
        });
        if self.centred_name && !el.name.is_empty() {
            let lines = name_block(ctx, el, None, rect.width() - 2.0 * PLAIN_X);
            let h = lines_height(ctx.fonts, &lines);
            let top = if ea {
                // Enterprise Architect puts the name about 3/10 of the way
                // down, over the tab's height when the frame is low
                // (probe refs 30, 50 and 80 px high).
                (rect.top() + 0.3 * rect.height() + 1.0).round()
            } else {
                (rect.top() + (rect.height() - h) / 2.0)
                    .round()
                    .max(rect.top() + tab.height)
            };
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
        ops.extend(operands(ctx, el, rect, tab.height, metrics));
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
fn operands(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    rect: Rect,
    tab_h: f64,
    m: FrameMetrics,
) -> Vec<DrawOp> {
    let mut ops = Vec::new();
    let lw = ctx.style.line_width;
    let mut p = Path::new();
    for (i, (r, operand)) in region_rects(el, rect).iter().zip(&el.regions).enumerate() {
        let mut label_top = r.top() + m.guard_gap;
        if i == 0 {
            label_top = rect.top() + tab_h + m.first_guard;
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
                    rect.left() + m.guard_x,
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
            stroke: Stroke::solid(ctx.style.line, lw)
                .dashed(&m.divider_dash.unwrap_or(ctx.profile.dash)),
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

/// The frame of a diagram drawn by its owner (`StyleEx` `SF=1`): the
/// owner placed on its own diagram becomes a transparent frame with a
/// title tab showing the diagram kind and name, and its regions below the
/// tab with their names in brackets (`docs/research/vis-measurements.md`,
/// "Diagram frames").
#[derive(Debug)]
pub(crate) struct OwnerFrameShape;

/// Enterprise Architect 17.2 at 100 percent: the tab's bottom line 20 px
/// below the top line, its right side 6 px down and then a 45 degree
/// chamfer; the title 7 px right of the frame line and its line box 3 px
/// below the top line, the tab's right side 20 px after the title's
/// advance from the frame line; the first region 3 px below the tab.
const OWNER_TAB_HEIGHT: f64 = 20.0;
const OWNER_TAB_VERTICAL: f64 = 6.0;
const OWNER_TITLE_LEFT: f64 = 7.0;
const OWNER_TITLE_TOP: f64 = 3.0;
const OWNER_TAB_AFTER_TITLE: f64 = 20.0;
/// The frame's line: 1.3 line widths wide, its middle 0.35 line widths
/// right of and below the frame's edges (at 100 percent a 30 percent grey
/// pixel outside the left and top edges, inside the right and bottom
/// ones, then a black one).
const OWNER_LINE_WIDTH: f64 = 1.3;
const OWNER_LINE_SHIFT: f64 = 0.35;
const OWNER_FIRST_REGION: f64 = 3.0;
/// Fill of the owner frame's tab (Enterprise Architect's frame colour).
const OWNER_TAB_FILL: Color = Color::hex(0xF7_F3F7);
/// Region dividers: dashed 4 px on, 3 off, as fragment operands.
const OWNER_DIVIDER_DASH: [f64; 2] = [4.0, 3.0];

impl OwnerFrameShape {
    fn title(el: &ElementContent) -> String {
        match (el.keyword.as_deref().unwrap_or_default(), el.name.as_str()) {
            (k, "") => k.to_owned(),
            ("", n) => n.to_owned(),
            (k, n) => format!("{k} {n}"),
        }
    }

    fn title_style(ctx: &ShapeContext<'_>) -> oa_text::TextStyle {
        ctx.style.font.clone().with_bold(false)
    }

    /// The width of the tab, the chamfer included.
    fn tab_width(ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> f64 {
        let w = ctx
            .measure(&Self::title(el), &Self::title_style(ctx))
            .round();
        (w + OWNER_TAB_AFTER_TITLE).min(rect.width())
    }
}

impl NativeShape for OwnerFrameShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let lw = ctx.style.line_width;
        let (l, t) = (rect.left(), rect.top());
        let w = Self::tab_width(ctx, el, rect);
        let h = OWNER_TAB_HEIGHT.min(rect.height());
        let chamfer = h - OWNER_TAB_VERTICAL;
        let mut tab = Path::new();
        tab.polygon(&[
            Point::new(l, t),
            Point::new(l + w, t),
            Point::new(l + w, t + OWNER_TAB_VERTICAL),
            Point::new(l + w - chamfer, t + h),
            Point::new(l, t + h),
        ]);
        let fill = if ctx.profile.id == ProfileId::Standard {
            OWNER_TAB_FILL
        } else {
            ctx.profile.frame.tab_fill.unwrap_or(ctx.profile.paper)
        };
        ops.push(DrawOp::Fill {
            path: tab,
            paint: Paint::Solid(fill),
        });
        // The frame's lines are a little wider than other lines and run
        // just right of and below its edges; the tab's run through the
        // pixels right of and below its own.
        let mut frame = Path::new();
        let shift = OWNER_LINE_SHIFT * lw;
        frame.rect(Rect::new(l + shift, t + shift, rect.width(), rect.height()));
        ops.push(DrawOp::Stroke {
            path: frame,
            stroke: Stroke::solid(ctx.style.line, OWNER_LINE_WIDTH * lw),
        });
        let off = lw / 2.0;
        let mut p = Path::new();
        p.move_to(Point::new(l + w + off, t + off))
            .line_to(Point::new(l + w + off, t + OWNER_TAB_VERTICAL + off))
            .line_to(Point::new(l + w + off - chamfer, t + h + off))
            .line_to(Point::new(l + off, t + h + off));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(ctx.style.line, lw),
        });
        let style = Self::title_style(ctx);
        let m = ctx.fonts.line_metrics(&style);
        ops.push(DrawOp::Text {
            origin: Point::new(l + OWNER_TITLE_LEFT, t + OWNER_TITLE_TOP + m.ascent),
            text: Self::title(el),
            style,
            color: ctx.style.text,
        });
        let top = t + h + OWNER_FIRST_REGION;
        let area = Rect::new(l, top, rect.width(), (rect.bottom() - top).max(0.0));
        ops.extend(super::state::region_ops(
            ctx,
            el,
            area,
            &OWNER_DIVIDER_DASH,
            true,
        ));
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let w = Self::tab_width(ctx, el, Rect::new(0.0, 0.0, f64::INFINITY, f64::INFINITY));
        Size::new(w + 10.0, OWNER_TAB_HEIGHT + 10.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}
