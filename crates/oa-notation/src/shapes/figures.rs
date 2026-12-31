//! Icon notation shapes: Actor, Use Case and Interface in circle notation
//! (FR-VIS-153, FR-VIS-154, FR-VIS-165, FR-VIS-173, FR-VIS-174).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, layout_lines,
    lines_height, lines_width, stereotype_text, wrapped,
};
use crate::{CompartmentKind, DrawOp, ElementContent, Stroke};

/// Gap between an icon and its label below.
const LABEL_GAP: f64 = 3.0;
/// Proportions of a stick figure, as fractions of its height.
#[derive(Debug, Clone, Copy)]
struct Figure {
    /// Width.
    width: f64,
    /// Head diameter.
    head: f64,
    /// Height of the arms below the top.
    arms: f64,
    /// Height of the hip, where the legs start, below the top.
    hip: f64,
}

/// The Actor figure (FR-VIS-153, FR-VIS-173): `d-actor.png` measures a
/// figure 31 px wide and 75 px tall with a 22 px head, the arms 28 px and
/// the hip 44 px below the top.
const ACTOR: Figure = Figure {
    width: 31.0 / 75.0,
    head: 22.0 / 75.0,
    arms: 28.0 / 75.0,
    hip: 44.0 / 75.0,
};

/// The smaller figure of an Actor heading a sequence lifeline
/// (`exampleofasequencediagram.png`: 11 x 31 px, a 10 px head, the arms
/// 15 px and the hip 20 px below the top), at most `HEAD_ACTOR_HEIGHT`.
const HEAD_ACTOR: Figure = Figure {
    width: 11.0 / 31.0,
    head: 10.0 / 31.0,
    arms: 15.0 / 31.0,
    hip: 20.0 / 31.0,
};

/// Height of the figure of an Actor heading a lifeline.
const HEAD_ACTOR_HEIGHT: f64 = 31.0;

/// Name label lines drawn under an icon shape (FR-VIS-154).
fn label_lines(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<TextLine> {
    let mut lines = Vec::new();
    if let Some(st) = stereotype_text(ctx, el) {
        lines.push(TextLine::new(
            st,
            ctx.style.font.clone(),
            ctx.style.text,
            Align::Center,
        ));
    }
    // Interface balls carry a bold name like other elements (FR-VIS-165).
    lines.push(TextLine::new(
        display_name(ctx, el),
        ctx.name_style(el),
        ctx.style.text,
        Align::Center,
    ));
    lines
}

fn label_below(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    rect: Rect,
    gap: f64,
    ops: &mut Vec<DrawOp>,
) {
    let lines = label_lines(ctx, el);
    let w = lines_width(ctx.fonts, &lines);
    let cx = rect.center().x;
    let (text, _) = layout_lines(ctx.fonts, &lines, cx - w / 2.0, w, rect.bottom() + gap);
    ops.extend(text);
}

/// The Actor stick figure (FR-VIS-173).
#[derive(Debug)]
pub(crate) struct ActorShape;

impl ActorShape {
    fn proportions(el: &ElementContent) -> Figure {
        if el.head { HEAD_ACTOR } else { ACTOR }
    }

    /// The figure box: the largest box of the figure's aspect ratio centred
    /// horizontally in the bounds (FR-VIS-153); a lifeline head's figure is
    /// at most 31 px tall.
    fn figure(el: &ElementContent, rect: Rect) -> Rect {
        let p = Self::proportions(el);
        let max_h = if el.head {
            rect.height().min(HEAD_ACTOR_HEIGHT)
        } else {
            rect.height()
        };
        let w = rect.width().min(max_h * p.width);
        let h = w / p.width;
        Rect::new(rect.center().x - w / 2.0, rect.top(), w, h.min(max_h))
    }
}

impl NativeShape for ActorShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let p = Self::proportions(el);
        let f = Self::figure(el, rect);
        let h = f.height();
        let cx = f.center().x.round() + 0.5;
        let head_d = (h * p.head).round();
        let head = Rect::new(cx - head_d / 2.0, f.top() + 0.5, head_d, head_d);
        let arms_y = (f.top() + h * p.arms).round() + 0.5;
        let hip_y = (f.top() + h * p.hip).round() + 0.5;
        let mut head_path = Path::new();
        head_path.ellipse(head);
        if let Some(s) = ctx.shadow(&head_path) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: head_path.clone(),
            paint: ctx.style.fill_paint(head),
        });
        let mut body = Path::new();
        body.move_to(Point::new(cx, head.bottom()))
            .line_to(Point::new(cx, hip_y))
            .move_to(Point::new(f.left() + 0.5, arms_y))
            .line_to(Point::new(f.right() - 0.5, arms_y))
            .move_to(Point::new(f.left() + 0.5, f.bottom() - 0.5))
            .line_to(Point::new(cx, hip_y))
            .line_to(Point::new(f.right() - 0.5, f.bottom() - 0.5));
        let stroke = ctx.style.border();
        ops.push(DrawOp::Stroke {
            path: head_path,
            stroke: stroke.clone(),
        });
        ops.push(DrawOp::Stroke { path: body, stroke });
        // A lifeline head carries its name under the figure.
        let label_rect = if el.head { f } else { rect };
        label_below(ctx, el, label_rect, LABEL_GAP, &mut ops);
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        Size::new(10.0, 20.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(Self::figure(el, rect))
    }
}

/// The Use Case ellipse (FR-VIS-174).
#[derive(Debug)]
pub(crate) struct UseCaseShape;

/// Fraction of the ellipse width available to the name:
/// `exampleofausecasediagram.png` keeps 115 px of "Browse Book Catalogue" on
/// one line in a 133 px ellipse and wraps "Locate Book by Title or" (111 px)
/// before "Author", so at least 0.865 and less than 1.
const USE_CASE_TEXT_WIDTH: f64 = 0.9;

impl UseCaseShape {
    fn name_lines(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Vec<TextLine> {
        let mut lines = Vec::new();
        if let Some(st) = stereotype_text(ctx, el) {
            lines.push(TextLine::new(
                st,
                ctx.style.font.clone(),
                ctx.style.text,
                Align::Center,
            ));
        }
        lines.extend(wrapped(
            ctx.fonts,
            &display_name(ctx, el),
            &ctx.name_style(el),
            ctx.style.text,
            Align::Center,
            width,
        ));
        lines
    }

    fn extension_lines(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<TextLine> {
        let mut lines = Vec::new();
        for c in el
            .compartments
            .iter()
            .filter(|c| c.kind == CompartmentKind::ExtensionPoints)
        {
            if let Some(h) = c.heading_text() {
                lines.push(TextLine::new(
                    h,
                    ctx.style.font.clone().with_italic(true),
                    ctx.style.label_text,
                    Align::Center,
                ));
            }
            for item in &c.items {
                lines.push(TextLine::new(
                    item.text.clone(),
                    ctx.style.font.clone(),
                    ctx.style.label_text,
                    Align::Center,
                ));
            }
        }
        lines
    }
}

impl NativeShape for UseCaseShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let mut outline = Path::new();
        outline.ellipse(rect);
        if let Some(s) = ctx.shadow(&outline) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: outline,
            paint: ctx.style.fill_paint(rect),
        });
        let width = rect.width() * USE_CASE_TEXT_WIDTH;
        let left = rect.center().x - width / 2.0;
        let name = Self::name_lines(ctx, el, width);
        let ext = Self::extension_lines(ctx, el);
        let name_h = lines_height(ctx.fonts, &name);
        if ext.is_empty() {
            let top = (rect.center().y - name_h / 2.0).round();
            ops.extend(layout_lines(ctx.fonts, &name, left, width, top).0);
        } else {
            let ext_h = lines_height(ctx.fonts, &ext);
            let top = (rect.center().y - (name_h + ext_h + 4.0) / 2.0).round();
            ops.extend(layout_lines(ctx.fonts, &name, left, width, top).0);
            let y = top + name_h + 2.0;
            // Divider across the ellipse at y (FR-VIS-174).
            let c = rect.center();
            let (rx, ry) = (rect.width() / 2.0, rect.height() / 2.0);
            let dy = ((y - c.y) / ry).clamp(-1.0, 1.0);
            let half = rx * (1.0 - dy * dy).sqrt();
            let mut d = Path::new();
            d.move_to(Point::new(c.x - half, y.round() + 0.5))
                .line_to(Point::new(c.x + half, y.round() + 0.5));
            ops.push(DrawOp::Stroke {
                path: d,
                stroke: Stroke::solid(ctx.style.divider, ctx.style.line_width),
            });
            ops.extend(layout_lines(ctx.fonts, &ext, left, width, y + 2.0).0);
        }
        let mut border = Path::new();
        border.ellipse(border_rect(rect, ctx.style.line_width));
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: ctx.style.border(),
        });
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let name = Self::name_lines(ctx, el, f64::INFINITY);
        let ext = Self::extension_lines(ctx, el);
        let w = lines_width(ctx.fonts, &name).max(lines_width(ctx.fonts, &ext));
        let h = lines_height(ctx.fonts, &name) + lines_height(ctx.fonts, &ext);
        // The text box must fit inside the ellipse: scale by sqrt(2).
        Size::new(
            (w / USE_CASE_TEXT_WIDTH).ceil(),
            (h * std::f64::consts::SQRT_2 + 8.0).ceil(),
        )
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Ellipse(rect)
    }
}

/// Interface in circle notation (FR-VIS-165).
#[derive(Debug)]
pub(crate) struct InterfaceCircleShape;

/// Height of the name line under an Interface drawn as a circle: the ball
/// fills the bounds above it (Enterprise Architect 17.2 at 100 percent: a
/// 26 px ball in a 100 x 40 px Interface, 6 px in a 40 x 20 px one, its
/// name right under it).
const LOLLIPOP_NAME_BAND: f64 = 14.0;
/// The smallest ball of an Interface drawn as a circle.
const LOLLIPOP_MIN: f64 = 4.0;

impl InterfaceCircleShape {
    fn circle(rect: Rect) -> Rect {
        let d = rect
            .width()
            .min(rect.height() - LOLLIPOP_NAME_BAND)
            .max(LOLLIPOP_MIN);
        // Like Enterprise Architect's other outlines the ball covers one
        // pixel more than its size: its outline runs through the pixels
        // `d` apart.
        Rect::new(rect.center().x - d / 2.0, rect.top(), d + 1.0, d + 1.0)
    }
}

impl NativeShape for InterfaceCircleShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let c = Self::circle(rect);
        let mut p = Path::new();
        p.ellipse(c);
        if let Some(s) = ctx.shadow(&p) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: p,
            paint: ctx.style.fill_paint(c),
        });
        let mut b = Path::new();
        b.ellipse(border_rect(c, ctx.style.line_width));
        ops.push(DrawOp::Stroke {
            path: b,
            stroke: ctx.style.border(),
        });
        label_below(ctx, el, c, 0.0, &mut ops);
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        Size::new(10.0, 10.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Ellipse(Self::circle(rect))
    }
}
