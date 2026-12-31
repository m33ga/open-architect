//! Package with tab (FR-VIS-137, FR-VIS-156 to FR-VIS-158).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::type_icons::{content_icon, subsystem_icon};
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, gradient_paint,
    layout_lines, lines_height, lines_width,
};
use crate::{CompartmentKind, DrawOp, ElementContent, Paint};

/// Space after the widest contents line (FR-VIS-137).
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
/// Space Enterprise Architect leaves after the widest contents line when
/// it widens a Package.
const CONTENT_END: f64 = 3.0;
/// How much wider than its tab Enterprise Architect draws a Package body
/// at the least.
const BODY_PAST_TAB: f64 = 10.0;
/// Height of a tab showing the «subsystem» icon, and where the icon
/// starts: 28 px before the tab's right line (29 px before the right of
/// its drawn bounds), a pixel below its top.
const SUBSYSTEM_TAB_HEIGHT: f64 = 25.0;
const SUBSYSTEM_ICON_X: f64 = 29.0;
const SUBSYSTEM_ICON_Y: f64 = 1.0;
/// The keyword Enterprise Architect shows as an icon in the tab.
const SUBSYSTEM: &str = "subsystem";

/// The Package shape.
#[derive(Debug)]
pub(crate) struct PackageShape;

impl PackageShape {
    /// Whether the tab shows the «subsystem» icon in place of the keyword.
    fn subsystem_icon(ctx: &ShapeContext<'_>, el: &ElementContent) -> bool {
        ctx.profile.package.subsystem_icon
            && ctx.options.show_stereotypes
            && el
                .stereotypes
                .iter()
                .any(|s| s.eq_ignore_ascii_case(SUBSYSTEM))
    }

    fn tab_lines(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<TextLine> {
        let mut lines = Vec::new();
        let icon = Self::subsystem_icon(ctx, el);
        let keywords: Vec<&str> = el
            .stereotypes
            .iter()
            .map(String::as_str)
            .filter(|s| !(icon && s.eq_ignore_ascii_case(SUBSYSTEM)))
            .collect();
        if ctx.options.show_stereotypes && !keywords.is_empty() {
            lines.push(TextLine::new(
                ctx.options.guillemet(&keywords.join(",")),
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
        (lines_width(ctx.fonts, lines)
            + ctx.profile.package.text_x
            + ctx.profile.package.end_padding)
            .max(ctx.profile.package.min_width)
    }

    fn tab_size(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Size {
        let lines = Self::tab_lines(ctx, el);
        let w = Self::tab_width(ctx, &lines)
            .max(width * ctx.profile.package_tab_fraction)
            .min(width)
            .ceil();
        let text_h = lines_height(ctx.fonts, &lines);
        let mut h = match Self::tab_insets(ctx, &lines) {
            Some([above, below]) => text_h + above + below,
            None => text_h + ctx.profile.package_tab_padding,
        };
        if Self::subsystem_icon(ctx, el) {
            h = h.max(SUBSYSTEM_TAB_HEIGHT);
        }
        Size::new(w, h.ceil())
    }

    /// The bounds the Package is drawn in and its tab's size: in
    /// Enterprise Architect's look the right and bottom lines, the tab's
    /// right line among them, lie a pixel outside the stored bounds.
    fn drawn_bounds(ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> (Rect, Size) {
        let tab = Self::tab_size(ctx, el, rect.width());
        if ctx.profile.package.outer_edges {
            (
                Rect::new(
                    rect.left(),
                    rect.top(),
                    rect.width() + 1.0,
                    rect.height() + 1.0,
                ),
                Size::new(tab.width + 1.0, tab.height),
            )
        } else {
            (rect, tab)
        }
    }

    /// The least body width Enterprise Architect draws: the tab plus 10 px,
    /// or the widest contents line.
    fn least_width(ctx: &ShapeContext<'_>, el: &ElementContent) -> f64 {
        let lines = Self::tab_lines(ctx, el);
        let tab_w = Self::tab_width(ctx, &lines);
        let content_w = Self::contents(el)
            .iter()
            .map(|i| ctx.measure(&Self::content_text(i), &ctx.style.font))
            .fold(0.0, f64::max)
            + CONTENT_X
            + CONTENT_END;
        (tab_w.ceil() + BODY_PAST_TAB).max(content_w.ceil())
    }

    /// The text of a contents line: visibility and name.
    fn content_text(item: &crate::Feature) -> String {
        item.visibility.map_or_else(
            || item.text.clone(),
            |v| format!("{} {}", v.symbol(), item.text),
        )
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
        let (rect, tab) = Self::drawn_bounds(ctx, el, rect);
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
        let (text_ops, _) = layout_lines(
            ctx.fonts,
            &lines,
            rect.left() + ctx.profile.package.text_x,
            tab.width,
            top,
        );
        ops.extend(text_ops);
        if Self::subsystem_icon(ctx, el) {
            subsystem_icon(
                Point::new(
                    (tab_rect.right() - SUBSYSTEM_ICON_X).round(),
                    rect.top() + SUBSYSTEM_ICON_Y,
                ),
                &mut ops,
            );
        }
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
            content_icon(item.kind).draw(Point::new(body.left() + ICON_X, y - 1.0), &mut ops);
            let text = Self::content_text(item);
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

    fn drawn_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent, stored: Size) -> Size {
        if ctx.profile.package.min_width > 0.0 {
            Size::new(stored.width.max(Self::least_width(ctx, el)), stored.height)
        } else {
            stored
        }
    }

    fn outline(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        let (rect, tab) = Self::drawn_bounds(ctx, el, rect);
        Outline::Polygon(Self::outline_points(tab, rect))
    }
}
