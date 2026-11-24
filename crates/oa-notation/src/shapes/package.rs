//! Package with tab (FR-VIS-137, FR-VIS-156 to FR-VIS-158).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, gradient_paint,
    layout_lines, lines_height, lines_width, stereotype_text,
};
use crate::{CompartmentKind, DrawOp, ElementContent, Paint, Stroke};

/// Left padding of the name in the tab (FR-VIS-156).
const TAB_HPAD: f64 = 6.0;
/// Left offset of a contents icon.
const ICON_X: f64 = 6.0;
/// Left offset of contents text.
const CONTENT_X: f64 = 24.0;
/// Extra pitch of contents lines beyond the text line.
const CONTENT_EXTRA: f64 = 3.0;
/// Top padding of the contents list.
const CONTENT_TOP: f64 = 4.0;

/// The Package shape.
#[derive(Debug)]
pub(crate) struct PackageShape;

impl PackageShape {
    fn tab_lines(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<TextLine> {
        let mut lines = Vec::new();
        if let Some(st) = stereotype_text(ctx, el) {
            lines.push(TextLine::new(
                st,
                ctx.style.font.clone(),
                ctx.style.text,
                Align::Left,
            ));
        }
        lines.push(TextLine::new(
            display_name(ctx, el),
            ctx.name_style(el),
            ctx.style.text,
            Align::Left,
        ));
        lines
    }

    fn tab_size(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Size {
        let lines = Self::tab_lines(ctx, el);
        let text_w = lines_width(ctx.fonts, &lines) + 2.0 * TAB_HPAD;
        let w = text_w
            .max(width * ctx.profile.package_tab_fraction)
            .min(width)
            .ceil();
        let h = (lines_height(ctx.fonts, &lines) + ctx.profile.package_tab_padding).ceil();
        Size::new(w, h)
    }

    fn contents(el: &ElementContent) -> Vec<&crate::Feature> {
        el.compartments
            .iter()
            .filter(|c| c.kind == CompartmentKind::Contents)
            .flat_map(|c| c.items.iter())
            .collect()
    }

    fn outline_points(tab: Size, rect: Rect) -> Vec<Point> {
        let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
        vec![
            Point::new(l, t),
            Point::new(l + tab.width, t),
            Point::new(l + tab.width, t + tab.height),
            Point::new(r, t + tab.height),
            Point::new(r, b),
            Point::new(l, b),
        ]
    }
}

impl NativeShape for PackageShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let tab = Self::tab_size(ctx, el, rect.width());
        let tab_rect = Rect::new(rect.left(), rect.top(), tab.width, tab.height);
        let body = Rect::new(
            rect.left(),
            rect.top() + tab.height,
            rect.width(),
            rect.height() - tab.height,
        );
        let mut outline = Path::new();
        outline.polygon(&Self::outline_points(tab, rect));
        if let Some(shadow) = ctx.shadow(&outline) {
            ops.push(shadow);
        }
        let tab_paint = ctx.profile.package_tab.map_or_else(
            || ctx.style.fill_paint(tab_rect),
            |f| gradient_paint(f.start, f.end, ctx.style.gradient, tab_rect),
        );
        for (r, paint) in [(tab_rect, tab_paint), (body, ctx.style.fill_paint(body))] {
            let mut p = Path::new();
            p.rect(r);
            ops.push(DrawOp::Fill { path: p, paint });
        }
        let lw = ctx.style.line_width;
        let border = ctx.style.border();
        let mut tab_border = Path::new();
        tab_border.rect(border_rect(tab_rect, lw));
        let mut body_border = Path::new();
        body_border.rect(border_rect(body, lw));
        ops.push(DrawOp::Stroke {
            path: tab_border,
            stroke: border.clone(),
        });
        // Name in the tab (FR-VIS-156).
        let lines = Self::tab_lines(ctx, el);
        let text_h = lines_height(ctx.fonts, &lines);
        let top = (rect.top() + (tab.height - text_h) / 2.0).round();
        let (text_ops, _) = layout_lines(ctx.fonts, &lines, rect.left() + TAB_HPAD, tab.width, top);
        ops.extend(text_ops);
        // Contents (FR-VIS-137).
        ops.push(DrawOp::PushClip({
            let mut c = Path::new();
            c.rect(body);
            c
        }));
        let lh = ctx.line_height();
        let pitch = lh + CONTENT_EXTRA;
        let mut y = body.top() + CONTENT_TOP;
        for item in Self::contents(el) {
            let m = ctx.fonts.line_metrics(&ctx.style.font);
            let icon = Rect::new(
                body.left() + ICON_X,
                (y + (pitch - 12.0) / 2.0).round(),
                11.0,
                12.0,
            );
            content_icon(icon, &mut ops);
            let text = item.visibility.map_or_else(
                || item.text.clone(),
                |v| format!("{} {}", v.symbol(), item.text),
            );
            ops.push(DrawOp::Text {
                origin: Point::new(
                    body.left() + CONTENT_X,
                    (y + (pitch - lh) / 2.0).round() + m.ascent,
                ),
                text,
                style: ctx.style.font.clone(),
                color: ctx.style.label_text,
            });
            y += pitch;
        }
        ops.push(DrawOp::PopClip);
        ops.push(DrawOp::Stroke {
            path: body_border,
            stroke: border,
        });
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = Self::tab_lines(ctx, el);
        let tab_w = lines_width(ctx.fonts, &lines) + 2.0 * TAB_HPAD;
        let tab = Self::tab_size(ctx, el, tab_w);
        let items = Self::contents(el);
        let pitch = ctx.line_height() + CONTENT_EXTRA;
        let content_w = items
            .iter()
            .map(|i| ctx.measure(&format!("+ {}", i.text), &ctx.style.font))
            .fold(0.0, f64::max)
            + CONTENT_X
            + TAB_HPAD;
        #[expect(clippy::cast_precision_loss, reason = "item counts are small")]
        let body_h = 2.0 * CONTENT_TOP + pitch * items.len() as f64;
        let width = tab_w.max(content_w);
        let width = if ctx.profile.package_tab_fraction > 0.0 {
            width.max(tab_w / ctx.profile.package_tab_fraction)
        } else {
            width
        };
        Size::new(width.ceil(), (tab.height + body_h.max(2.0 * pitch)).ceil())
    }

    fn outline(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        let tab = Self::tab_size(ctx, el, rect.width());
        Outline::Polygon(Self::outline_points(tab, rect))
    }
}

/// A small generic element icon for package contents.
fn content_icon(r: Rect, ops: &mut Vec<DrawOp>) {
    let mut p = Path::new();
    p.rect(r);
    ops.push(DrawOp::Fill {
        path: p,
        paint: Paint::Solid(crate::Color::WHITE),
    });
    // An original element-type glyph: a small class box in blue.
    let stroke = Stroke::solid(crate::Color::hex(0x4A_6FB5), 1.0);
    let mut b = Path::new();
    b.rect(border_rect(r, 1.0));
    let y = r.top() + 3.5;
    b.move_to(Point::new(r.left(), y))
        .line_to(Point::new(r.right(), y));
    let y2 = r.top() + 7.5;
    b.move_to(Point::new(r.left() + 2.0, y2))
        .line_to(Point::new(r.right() - 2.0, y2));
    ops.push(DrawOp::Stroke { path: b, stroke });
}
