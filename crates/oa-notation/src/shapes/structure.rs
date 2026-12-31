//! Composite structure and component notation: Ports and Pins on their
//! owner's border, exposed interfaces as ball and socket, Collaborations
//! and Collaboration Uses (FR-VIS-161 to FR-VIS-164, FR-VIS-203,
//! Table VIS-T4).

use std::f64::consts::{FRAC_PI_2, PI};

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::activity::name_block;
use super::icons::circle;
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, layout_lines,
    lines_height, lines_width, stereotype_text,
};
use crate::{DrawOp, ElementContent, ElementKind, Side, Stroke};

/// Gap between an embedded element and its label (FR-VIS-203).
const LABEL_GAP: f64 = 2.0;
/// How far a left side label reaches past the element's left end.
const SIDE_LABEL_INSET: f64 = 5.0;
/// How far a right side label starts past the element's middle.
const SIDE_LABEL_START: f64 = 4.0;
/// Gap between a side label and the top of its element.
const SIDE_LABEL_GAP: f64 = 5.0;
/// How far the label of a Port on the left or right side reaches past
/// the Port's middle, and of an exposed interface past its owner's edge
/// (Enterprise Architect 17.2 at 100 percent: 3 and 4 px).
const PORT_LABEL_SHIFT: f64 = 3.0;
const INTERFACE_LABEL_SHIFT: f64 = 4.0;
/// Gap between a Port and its label below.
const PORT_LABEL_GAP: f64 = 3.0;
/// Gap between an exposed interface on the top side and its label above.
const TOP_INTERFACE_LABEL_GAP: f64 = 1.0;
/// How far the label of a Port on the top side starts past the Port, and
/// how far its line starts above the Port's top.
const TOP_PORT_LABEL_X: f64 = 3.0;
const TOP_PORT_LABEL_RISE: f64 = 8.0;
/// Share of a Collaboration's width its name may fill before it wraps.
const COLLABORATION_TEXT_WIDTH: f64 = 0.8;
/// Where the name's first line starts below a Collaboration's top
/// (Enterprise Architect 17.2 at 100 percent: 14 px in ellipses 50 and
/// 90 px tall).
const COLLABORATION_TEXT_TOP: f64 = 14.0;
/// Dash pattern of Collaboration ellipses: 7 px dashes and 4 px gaps along
/// the top of `d-collaboration.png` and `collaborationarrangement.png`.
const COLLABORATION_DASH: [f64; 2] = [7.0, 4.0];

/// The label lines of an embedded element: stereotype and `name : Type`,
/// regular weight.
fn label_lines(ctx: &ShapeContext<'_>, el: &ElementContent, align: Align) -> Vec<TextLine> {
    let mut lines = Vec::new();
    if let Some(st) = stereotype_text(ctx, el) {
        lines.push(TextLine::new(
            st,
            ctx.style.font.clone(),
            ctx.style.text,
            align,
        ));
    }
    let name = display_name(ctx, el);
    if !name.is_empty() {
        lines.push(TextLine::new(
            name,
            ctx.style.font.clone(),
            ctx.style.text,
            align,
        ));
    }
    lines
}

/// The label of an embedded element, outside its owner next to the element
/// (FR-VIS-203). On the left and right sides the label sits above the
/// element and reaches away from the owner (`simpleactivitydiagram.png`:
/// "Parameter 1" ends just inside the node's left end, "Output Parameter"
/// starts at the node's middle); on the top side above, otherwise below,
/// centred.
pub(crate) fn outside_label(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    rect: Rect,
) -> Vec<DrawOp> {
    let align = match el.side {
        Some(Side::Left) => Align::Right,
        Some(Side::Right) => Align::Left,
        _ => Align::Center,
    };
    let lines = label_lines(ctx, el, align);
    if lines.is_empty() {
        return Vec::new();
    }
    let w = lines_width(ctx.fonts, &lines);
    let h = lines_height(ctx.fonts, &lines);
    let left = match align {
        Align::Right => rect.left() + SIDE_LABEL_INSET - w,
        Align::Left => rect.center().x + SIDE_LABEL_START,
        Align::Center => rect.center().x - w / 2.0,
    };
    let above = matches!(el.side, Some(Side::Top | Side::Left | Side::Right));
    let side = matches!(el.side, Some(Side::Left | Side::Right));
    let top = if above {
        rect.top() - if side { SIDE_LABEL_GAP } else { LABEL_GAP } - h
    } else {
        rect.bottom() + LABEL_GAP
    };
    super::stored_label(el, layout_lines(ctx.fonts, &lines, left, w, top).0)
}

/// The label of a Port or exposed interface as Enterprise Architect 17.2
/// places it by default (FR-VIS-161, FR-VIS-162): on the left and right
/// sides below the element, reaching away from the owner from just past
/// the Port's middle or the owner's edge; on the top side a Port's label
/// stands above and right of it and an interface's label above it,
/// centred; on the bottom side below, centred.
fn structure_label(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    rect: Rect,
    port: bool,
) -> Vec<DrawOp> {
    let align = match el.side {
        Some(Side::Left) => Align::Right,
        Some(Side::Right) => Align::Left,
        _ => Align::Center,
    };
    let lines = label_lines(ctx, el, align);
    if lines.is_empty() {
        return Vec::new();
    }
    let w = lines_width(ctx.fonts, &lines);
    let h = lines_height(ctx.fonts, &lines);
    let (left, top) = match el.side {
        Some(Side::Left) => {
            let right = if port {
                rect.center().x - PORT_LABEL_SHIFT
            } else {
                rect.right() - INTERFACE_LABEL_SHIFT
            };
            let gap = if port { PORT_LABEL_GAP } else { LABEL_GAP };
            (right - w, rect.bottom() + gap)
        }
        Some(Side::Right) => {
            let left = if port {
                rect.center().x + PORT_LABEL_SHIFT
            } else {
                rect.left() + INTERFACE_LABEL_SHIFT
            };
            let gap = if port { PORT_LABEL_GAP } else { LABEL_GAP };
            (left, rect.bottom() + gap)
        }
        Some(Side::Top) if port => (
            rect.right() + TOP_PORT_LABEL_X,
            rect.top() - TOP_PORT_LABEL_RISE,
        ),
        Some(Side::Top) => (
            rect.center().x - w / 2.0,
            rect.top() - TOP_INTERFACE_LABEL_GAP - h,
        ),
        _ if port => (rect.center().x - w / 2.0, rect.bottom() + PORT_LABEL_GAP),
        _ => (rect.center().x - w / 2.0, rect.bottom() + LABEL_GAP),
    };
    super::stored_label(el, layout_lines(ctx.fonts, &lines, left, w, top).0)
}

/// Port, Action Pin and Activity Parameter: a small filled square on the
/// owner's border with its label outside (FR-VIS-161).
#[derive(Debug)]
pub(crate) struct BorderSquareShape;

impl NativeShape for BorderSquareShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let mut p = Path::new();
        p.rect(rect);
        if let Some(s) = ctx.shadow(&p) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: p,
            paint: ctx.style.fill_paint(rect),
        });
        let mut b = Path::new();
        b.rect(border_rect(rect, ctx.style.line_width));
        ops.push(DrawOp::Stroke {
            path: b,
            stroke: ctx.style.border(),
        });
        if el.kind == ElementKind::Port {
            ops.extend(structure_label(ctx, el, rect, true));
        } else {
            ops.extend(outside_label(ctx, el, rect));
        }
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        Size::new(6.0, 6.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}

/// An exposed interface: the provided ball or the required socket, a half
/// circle opening away from the owner (FR-VIS-162, FR-VIS-164), at the far
/// end of its bounds as Enterprise Architect 17.2 draws them (a 13 px
/// symbol at the end of a 40 x 13 px box). The stem joining it to the
/// owner is drawn by the renderer, which knows where the owner is.
#[derive(Debug)]
pub(crate) struct ExposedInterfaceShape {
    /// `true` for the required socket.
    pub(crate) required: bool,
}

impl ExposedInterfaceShape {
    fn disc(rect: Rect, side: Option<Side>) -> Rect {
        far_disc(rect, side)
    }
}

/// The disc of an exposed interface: as wide as its bounds' short side,
/// at the end away from the owner, centred without one.
fn far_disc(rect: Rect, side: Option<Side>) -> Rect {
    let d = rect.width().min(rect.height());
    let c = rect.center();
    let (x, y) = match side {
        Some(Side::Left) => (rect.left(), c.y - d / 2.0),
        Some(Side::Right) => (rect.right() - d, c.y - d / 2.0),
        Some(Side::Top) => (c.x - d / 2.0, rect.top()),
        Some(Side::Bottom) => (c.x - d / 2.0, rect.bottom() - d),
        None => (c.x - d / 2.0, c.y - d / 2.0),
    };
    Rect::new(x, y, d, d)
}

impl NativeShape for ExposedInterfaceShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let disc = Self::disc(rect, el.side);
        let lw = ctx.style.line_width;
        if self.required {
            // The socket opens away from the owner; without an owner it
            // opens to the right.
            let (ox, oy) = el.side.unwrap_or(Side::Right).outward();
            let away = oy.atan2(ox);
            let c = disc.center();
            let r = (disc.width() - lw) / 2.0;
            let mut p = Path::new();
            p.arc(c, r, r, away + FRAC_PI_2, PI);
            ops.push(DrawOp::Stroke {
                path: p,
                stroke: ctx.style.border(),
            });
        } else {
            let path = circle(disc);
            if let Some(s) = ctx.shadow(&path) {
                ops.push(s);
            }
            ops.push(DrawOp::Fill {
                path,
                paint: ctx.style.fill_paint(disc),
            });
            ops.push(DrawOp::Stroke {
                path: circle(border_rect(disc, lw)),
                stroke: ctx.style.border(),
            });
        }
        ops.extend(match el.side {
            Some(_) => structure_label(ctx, el, rect, false),
            None => outside_label(ctx, el, disc),
        });
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        Size::new(8.0, 8.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        Outline::Ellipse(Self::disc(rect, el.side))
    }
}

/// Collaboration and Collaboration Use: a dashed ellipse with the name
/// near its top (`d-collaboration.png`; Enterprise Architect 17.2).
#[derive(Debug)]
pub(crate) struct CollaborationShape;

impl NativeShape for CollaborationShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let path = circle(rect);
        if let Some(s) = ctx.shadow(&path) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path,
            paint: ctx.style.fill_paint(rect),
        });
        let width = rect.width() * COLLABORATION_TEXT_WIDTH;
        let lines = name_block(ctx, el, None, width);
        let top = (rect.top() + COLLABORATION_TEXT_TOP).round();
        ops.extend(layout_lines(ctx.fonts, &lines, rect.center().x - width / 2.0, width, top).0);
        ops.push(DrawOp::Stroke {
            path: circle(border_rect(rect, ctx.style.line_width)),
            stroke: Stroke::solid(ctx.style.line, ctx.style.line_width).dashed(&COLLABORATION_DASH),
        });
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = name_block(ctx, el, None, f64::INFINITY);
        Size::new(
            (lines_width(ctx.fonts, &lines) / COLLABORATION_TEXT_WIDTH).ceil(),
            (lines_height(ctx.fonts, &lines) * std::f64::consts::SQRT_2 + 8.0).ceil(),
        )
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Ellipse(rect)
    }
}

/// The centre of the stem end of an exposed interface or Port facing its
/// owner, for the renderer's stem line.
pub fn stem_point(rect: Rect, side: Side) -> Point {
    let disc = far_disc(rect, Some(side));
    let d = disc.width();
    let c = disc.center();
    let (ox, oy) = side.outward();
    Point::new(c.x - ox * d / 2.0, c.y - oy * d / 2.0)
}
