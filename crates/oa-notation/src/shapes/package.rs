//! Package with tab (FR-VIS-137, FR-VIS-156 to FR-VIS-158).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::icons::circle;
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, gradient_paint,
    layout_lines, lines_height, lines_width, stereotype_text,
};
use crate::{Color, CompartmentKind, DrawOp, ElementContent, ElementKind, Paint, Stroke};

/// Left padding of the name in the tab (FR-VIS-156).
const TAB_HPAD: f64 = 6.0;
/// Left offset of the 16 px contents icon cell.
const ICON_X: f64 = 2.0;
/// Left offset of contents text: 23 px in Enterprise Architect 17.2 at
/// 100 percent.
const CONTENT_X: f64 = 23.0;
/// Extra pitch of contents lines beyond the text line.
const CONTENT_EXTRA: f64 = 3.0;
/// Top padding of the contents list.
const CONTENT_TOP: f64 = 4.0;
/// How much wider than its tab Enterprise Architect draws a Package body
/// at the least.
const BODY_PAST_TAB: f64 = 10.0;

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

    /// Space above and below the tab's text: the profile's insets, the
    /// second pair when a stereotype line stands above the name; `None`
    /// to centre the text in the tab padding.
    fn tab_insets(ctx: &ShapeContext<'_>, lines: &[TextLine]) -> Option<[f64; 2]> {
        ctx.profile
            .package
            .insets
            .map(|[plain, stereotyped]| if lines.len() > 1 { stereotyped } else { plain })
    }

    /// The width the tab asks for: the profile's least width or its text.
    fn tab_width(ctx: &ShapeContext<'_>, lines: &[TextLine]) -> f64 {
        (lines_width(ctx.fonts, lines) + TAB_HPAD + ctx.profile.package.end_padding)
            .max(ctx.profile.package.min_width)
    }

    fn tab_size(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Size {
        let lines = Self::tab_lines(ctx, el);
        let w = Self::tab_width(ctx, &lines)
            .max(width * ctx.profile.package_tab_fraction)
            .min(width)
            .ceil();
        let text_h = lines_height(ctx.fonts, &lines);
        let h = match Self::tab_insets(ctx, &lines) {
            Some([above, below]) => text_h + above + below,
            None => text_h + ctx.profile.package_tab_padding,
        };
        Size::new(w, h.ceil())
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
        // Enterprise Architect 17.2 fills the body with the plain element
        // colour and only the tab with the gradient.
        let body_paint = if ctx.profile.package.body_flat {
            Paint::Solid(ctx.style.fill_start)
        } else {
            ctx.style.fill_paint(body)
        };
        for (r, paint) in [(tab_rect, tab_paint), (body, body_paint)] {
            let mut p = Path::new();
            p.rect(r);
            ops.push(DrawOp::Fill { path: p, paint });
        }
        let lw = ctx.style.line_width;
        let border = ctx.style.border();
        // The tab's bottom line is the body's top line.
        let mut tab_border = Path::new();
        tab_border.rect(border_rect(
            Rect::new(
                tab_rect.left(),
                tab_rect.top(),
                tab_rect.width(),
                tab.height + lw,
            ),
            lw,
        ));
        let mut body_border = Path::new();
        body_border.rect(border_rect(body, lw));
        ops.push(DrawOp::Stroke {
            path: tab_border,
            stroke: border.clone(),
        });
        // Name in the tab (FR-VIS-156).
        let lines = Self::tab_lines(ctx, el);
        let text_h = lines_height(ctx.fonts, &lines);
        let top = match Self::tab_insets(ctx, &lines) {
            Some([above, _]) => rect.top() + above,
            None => (rect.top() + (tab.height - text_h) / 2.0).round(),
        };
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
            // The icon's 16 px cell starts a pixel above the line.
            content_icon(
                item.kind,
                Point::new(body.left() + ICON_X, y - 1.0),
                &mut ops,
            );
            let text = item.visibility.map_or_else(
                || item.text.clone(),
                |v| format!("{} {}", v.symbol(), item.text),
            );
            ops.push(DrawOp::Text {
                origin: Point::new(
                    body.left() + CONTENT_X,
                    (y + (pitch - lh) / 2.0).floor() + m.ascent,
                ),
                text,
                style: ctx.style.font.clone().with_italic(item.is_abstract),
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
        let tab_w = Self::tab_width(ctx, &lines);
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
        let mut width = tab_w.max(content_w);
        if ctx.profile.package.min_width > 0.0 {
            width = width.max(tab_w + BODY_PAST_TAB);
        }
        if ctx.profile.package_tab_fraction > 0.0 {
            width = width.max(tab_w / ctx.profile.package_tab_fraction);
        }
        Size::new(width.ceil(), (tab.height + body_h.max(2.0 * pitch)).ceil())
    }

    fn outline(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        let tab = Self::tab_size(ctx, el, rect.width());
        Outline::Polygon(Self::outline_points(tab, rect))
    }
}

/// Fills the pixels from `(x0, y0)` to `(x1, y1)` inclusive of the 16 px
/// icon cell at `o`.
fn pixels(ops: &mut Vec<DrawOp>, o: Point, (x0, y0): (f64, f64), (x1, y1): (f64, f64), hex: u32) {
    let mut p = Path::new();
    p.rect(Rect::new(o.x + x0, o.y + y0, x1 - x0 + 1.0, y1 - y0 + 1.0));
    ops.push(DrawOp::Fill {
        path: p,
        paint: Paint::Solid(Color::hex(hex)),
    });
}

/// A small disc of the icon cell at `o`, centred on `(cx, cy)`.
fn disc(ops: &mut Vec<DrawOp>, o: Point, (cx, cy): (f64, f64), r: f64, fill: u32, line: u32) {
    let rect = Rect::new(o.x + cx - r, o.y + cy - r, 2.0 * r, 2.0 * r);
    ops.push(DrawOp::Fill {
        path: circle(rect),
        paint: Paint::Solid(Color::hex(fill)),
    });
    ops.push(DrawOp::Stroke {
        path: circle(border_rect(rect, 1.0)),
        stroke: Stroke::solid(Color::hex(line), 1.0),
    });
}

/// Frame colour of the class and component icons.
const ICON_BLUE: u32 = 0x57_7AC1;

/// The element type icon of a contents line in its 16 px cell at `o`, as
/// Enterprise Architect 17.2 draws them at 100 percent (FR-VIS-137): a
/// class box for classes and other classifiers, a component, a lollipop
/// for interfaces and a folder for packages.
fn content_icon(kind: Option<ElementKind>, o: Point, ops: &mut Vec<DrawOp>) {
    match kind {
        Some(ElementKind::Component) => {
            pixels(ops, o, (5.0, 1.0), (14.0, 13.0), ICON_BLUE);
            pixels(ops, o, (6.0, 2.0), (13.0, 12.0), 0xFE_E5E5);
            for top in [3.0, 7.0] {
                pixels(ops, o, (3.0, top), (7.0, top + 2.0), ICON_BLUE);
                pixels(ops, o, (4.0, top + 1.0), (6.0, top + 1.0), 0xFE_E5E5);
            }
        }
        Some(ElementKind::Interface) => {
            disc(ops, o, (4.0, 7.0), 3.0, 0xFF_FFFF, 0x7E_7D7C);
            pixels(ops, o, (6.0, 7.0), (8.0, 7.0), 0x4D_4D4D);
            disc(ops, o, (12.0, 7.0), 4.0, 0xF0_E8FE, 0x58_5858);
        }
        Some(ElementKind::Package) => {
            let (line, fill) = (0xB0_7F40, 0xFD_F2ED);
            pixels(ops, o, (3.0, 1.0), (9.0, 3.0), line);
            pixels(ops, o, (4.0, 2.0), (8.0, 3.0), fill);
            pixels(ops, o, (2.0, 4.0), (14.0, 12.0), line);
            pixels(ops, o, (3.0, 5.0), (13.0, 11.0), fill);
        }
        _ => {
            pixels(ops, o, (3.0, 1.0), (13.0, 14.0), ICON_BLUE);
            pixels(ops, o, (4.0, 2.0), (12.0, 3.0), 0xFF_FFFF);
            pixels(ops, o, (4.0, 5.0), (12.0, 7.0), 0xFF_FAF5);
            pixels(ops, o, (4.0, 9.0), (12.0, 13.0), 0xFF_FAF5);
            let row = |ops: &mut Vec<DrawOp>, y: f64, core: u32, edge: u32| {
                pixels(ops, o, (5.0, y), (9.0, y), edge);
                pixels(ops, o, (6.0, y), (8.0, y), core);
                pixels(ops, o, (11.0, y), (12.0, y), edge);
            };
            row(ops, 6.0, 0xEF_8585, 0xF7_BFBD);
            row(ops, 10.0, 0x4D_4D4D, 0xA6_A3A1);
            row(ops, 12.0, 0x4D_4D4D, 0xA6_A3A1);
        }
    }
}
