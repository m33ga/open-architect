//! Activity notation: Actions and Activities, Send Signal and Accept Event
//! Actions, Expansion Nodes, Partitions and the dashed regions
//! (FR-VIS-186, FR-VIS-188, Table VIS-T4).

use std::f64::consts::FRAC_PI_2;

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::icons::{polygon, rotated_text};
use super::interaction::{FRAME_LINE_SHIFT, FRAME_LINE_WIDTH};
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, layout_lines,
    lines_height, lines_width, stereotype_text, wrapped,
};
use crate::{DrawOp, ElementContent, ProfileId, Stroke};

/// Corner radius of Actions and Activities (Table VIS-T4: about 10 px).
pub(crate) const ACTION_RADIUS: f64 = 10.0;
/// Horizontal text padding inside an Action.
const TEXT_PAD: f64 = 6.0;
/// Activities taller than this show their name at the top, as containers
/// do (`activitydiagram-activitypartition.png`) [inferred threshold].
const ACTIVITY_NAME_TOP_HEIGHT: f64 = 90.0;
/// Enterprise Architect 17.2 rounds Activities by 15 px whatever their size
/// and always shows their name at the top, 8 px down (probe activities of
/// 120 x 70 and 200 x 120 at 100 percent: caps 12 px below the top).
const EA_ACTIVITY_RADIUS: f64 = 15.0;
const EA_ACTIVITY_NAME_TOP: f64 = 8.0;
/// Size of the call behaviour rake (UML 2.5.1 figure 16.4).
const RAKE: Size = Size::new(10.0, 10.0);
/// Inset of the rake from the bottom right corner.
const RAKE_INSET: f64 = 6.0;
/// Dash pattern of region borders (`d-region.png`).
pub(crate) const REGION_DASH: [f64; 2] = [5.0, 3.0];

/// Stereotype, keyword and wrapped name lines, centred.
pub(crate) fn name_block(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    keyword: Option<&str>,
    width: f64,
) -> Vec<TextLine> {
    let mut lines = Vec::new();
    if let Some(st) = stereotype_text(ctx, el) {
        lines.extend(wrapped(
            ctx.fonts,
            &st,
            &ctx.style.font,
            ctx.style.text,
            Align::Center,
            width,
        ));
    }
    if let Some(k) = el.keyword.as_deref().or(keyword) {
        lines.push(TextLine::new(
            ctx.options.guillemet(k),
            ctx.style.font.clone(),
            ctx.style.text,
            Align::Center,
        ));
    }
    let name = display_name(ctx, el);
    if !name.is_empty() {
        lines.extend(wrapped(
            ctx.fonts,
            &name,
            &ctx.name_style(el),
            ctx.style.text,
            Align::Center,
            width,
        ));
    }
    lines
}

/// Fill, clip, centred text and border of a closed outline: the common
/// drawing of Actions, signal pentagons and similar boxes.
pub(crate) fn boxed(
    ctx: &ShapeContext<'_>,
    outline: &Path,
    border: &Path,
    text_area: Rect,
    lines: &[TextLine],
    text_top: Option<f64>,
) -> Vec<DrawOp> {
    let mut ops = Vec::new();
    if let Some(s) = ctx.shadow(outline) {
        ops.push(s);
    }
    let bounds = outline.bounds().unwrap_or(text_area);
    ops.push(DrawOp::Fill {
        path: outline.clone(),
        paint: ctx.style.fill_paint(bounds),
    });
    ops.push(DrawOp::PushClip(outline.clone()));
    let h = lines_height(ctx.fonts, lines);
    let top = text_top.unwrap_or_else(|| {
        (text_area.top() + (text_area.height() - h) / 2.0)
            .round()
            .max(text_area.top())
    });
    ops.extend(layout_lines(ctx.fonts, lines, text_area.left(), text_area.width(), top).0);
    ops.push(DrawOp::PopClip);
    ops.push(DrawOp::Stroke {
        path: border.clone(),
        stroke: ctx.style.border(),
    });
    ops
}

/// Action and Activity: a rounded rectangle (Table VIS-T4).
#[derive(Debug)]
pub(crate) struct ActionShape {
    /// Activities show their name at the top when they are large.
    pub(crate) activity: bool,
    /// Keyword shown above the name.
    pub(crate) keyword: Option<&'static str>,
}

impl ActionShape {
    fn radius(&self, ctx: &ShapeContext<'_>, rect: Rect) -> f64 {
        let r = if self.activity && ctx.profile.id == ProfileId::Standard {
            EA_ACTIVITY_RADIUS
        } else {
            ACTION_RADIUS
        };
        r.min(rect.height() / 2.0).min(rect.width() / 2.0)
    }
}

impl NativeShape for ActionShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let r = self.radius(ctx, rect);
        let mut outline = Path::new();
        outline.rounded_rect(rect, r);
        let mut border = Path::new();
        border.rounded_rect(border_rect(rect, ctx.style.line_width), r);
        let area = rect.inflate(-TEXT_PAD);
        let lines = name_block(ctx, el, self.keyword, area.width());
        let top = if self.activity && ctx.profile.id == ProfileId::Standard {
            Some(rect.top() + EA_ACTIVITY_NAME_TOP)
        } else {
            (self.activity && rect.height() > ACTIVITY_NAME_TOP_HEIGHT)
                .then(|| rect.top() + ctx.profile.name_padding)
        };
        let mut ops = boxed(ctx, &outline, &border, area, &lines, top);
        if el.composite {
            ops.push(rake(ctx, rect));
        }
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = name_block(ctx, el, self.keyword, f64::INFINITY);
        Size::new(
            (lines_width(ctx.fonts, &lines) + 2.0 * TEXT_PAD).ceil(),
            (lines_height(ctx.fonts, &lines) + 2.0 * TEXT_PAD).ceil(),
        )
    }

    fn outline(&self, ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::RoundedRect {
            rect,
            radius: self.radius(ctx, rect),
        }
    }
}

/// The call behaviour rake in the bottom right corner: a stem, a bar and
/// three prongs.
fn rake(ctx: &ShapeContext<'_>, rect: Rect) -> DrawOp {
    let r = Rect::new(
        (rect.right() - RAKE_INSET - RAKE.width).round() + 0.5,
        (rect.bottom() - RAKE_INSET - RAKE.height).round() + 0.5,
        RAKE.width - 1.0,
        RAKE.height - 1.0,
    );
    let mid = (r.top() + r.height() / 2.0).round() - 0.5;
    let cx = r.center().x.round() - 0.5;
    let mut p = Path::new();
    p.move_to(Point::new(cx, r.top()))
        .line_to(Point::new(cx, r.bottom()))
        .move_to(Point::new(r.left(), r.bottom()))
        .line_to(Point::new(r.left(), mid))
        .line_to(Point::new(r.right(), mid))
        .line_to(Point::new(r.right(), r.bottom()));
    DrawOp::Stroke {
        path: p,
        stroke: Stroke::solid(ctx.style.line, 1.0),
    }
}

/// Send Signal Action (a pentagon pointing right) and Accept Event Action
/// (a pentagon notched on the left), Table VIS-T4.
#[derive(Debug)]
pub(crate) struct PentagonShape {
    /// `true` for Send Signal, `false` for Accept Event.
    pub(crate) send: bool,
}

impl PentagonShape {
    fn depth(rect: Rect) -> f64 {
        (rect.height() / 2.0).min(rect.width() / 3.0)
    }

    fn points(&self, rect: Rect) -> Vec<Point> {
        let d = Self::depth(rect);
        let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
        let cy = rect.center().y;
        if self.send {
            vec![
                Point::new(l, t),
                Point::new(r - d, t),
                Point::new(r, cy),
                Point::new(r - d, b),
                Point::new(l, b),
            ]
        } else {
            vec![
                Point::new(l, t),
                Point::new(r, t),
                Point::new(r, b),
                Point::new(l, b),
                Point::new(l + d, cy),
            ]
        }
    }

    fn text_area(&self, ctx: &ShapeContext<'_>, rect: Rect) -> Rect {
        let d = Self::depth(rect);
        let inner = if self.send {
            Rect::new(rect.left(), rect.top(), rect.width() - d, rect.height())
        } else {
            Rect::new(rect.left() + d, rect.top(), rect.width() - d, rect.height())
        };
        let area = inner.inflate(-3.0);
        if ctx.profile.id == ProfileId::Standard {
            // Enterprise Architect 17.2 centres the name 2 px right of the
            // middle of the part left of the point (or right of the notch)
            // and 1 px higher (probe Sig and Acc at 100 percent).
            area.translate(2.0, -1.0)
        } else {
            area
        }
    }
}

impl NativeShape for PentagonShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        // Enterprise Architect strokes the pentagon through its corners
        // as a polygon, its right and bottom lines in the pixels of the
        // right and bottom edges (a rectangle's are one pixel inside).
        let (outline, border) = if ctx.profile.id == ProfileId::Standard {
            let half = ctx.style.line_width / 2.0;
            let shifted = Rect::new(
                rect.left() + half,
                rect.top() + half,
                rect.width(),
                rect.height(),
            );
            (
                polygon(&self.points(shifted)),
                polygon(&self.points(shifted)),
            )
        } else {
            (
                polygon(&self.points(rect)),
                polygon(&self.points(border_rect(rect, ctx.style.line_width))),
            )
        };
        let area = self.text_area(ctx, rect);
        let lines = name_block(ctx, el, None, area.width());
        boxed(ctx, &outline, &border, area, &lines, None)
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = name_block(ctx, el, None, f64::INFINITY);
        let h = (lines_height(ctx.fonts, &lines) + 8.0).ceil();
        Size::new((lines_width(ctx.fonts, &lines) + 6.0 + h / 2.0).ceil(), h)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Polygon(self.points(rect))
    }
}

/// Expansion Node: three adjoining squares, in a row when the bounds are
/// wider than tall (`expansion-region-6262.png`).
#[derive(Debug)]
pub(crate) struct ExpansionNodeShape;

impl NativeShape for ExpansionNodeShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let mut outline = Path::new();
        outline.rect(rect);
        if let Some(s) = ctx.shadow(&outline) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: outline,
            paint: ctx.style.fill_paint(rect),
        });
        let lw = ctx.style.line_width;
        let inner = border_rect(rect, lw);
        let mut p = Path::new();
        p.rect(inner);
        let row = rect.width() >= rect.height();
        for k in 1..3 {
            let f = f64::from(k) / 3.0;
            if row {
                let x = (inner.left() + inner.width() * f).round() + 0.5;
                p.move_to(Point::new(x, inner.top()))
                    .line_to(Point::new(x, inner.bottom()));
            } else {
                let y = (inner.top() + inner.height() * f).round() + 0.5;
                p.move_to(Point::new(inner.left(), y))
                    .line_to(Point::new(inner.right(), y));
            }
        }
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: ctx.style.border(),
        });
        ops.extend(super::structure::outside_label(ctx, el, rect));
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        Size::new(15.0, 5.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}

/// Activity Partition (swimlane): a name band along the left edge with the
/// name turned to read upwards for a horizontal lane, or along the top for
/// a vertical lane; the lane is open at its far end (`d-partition.png`,
/// `activity-partitions.png`, FR-VIS-186).
#[derive(Debug)]
pub(crate) struct PartitionShape;

/// Padding around the name in the band.
const BAND_PAD: f64 = 3.0;
/// Enterprise Architect 17.2's name band is 1 px wider: 20 px for one
/// line of 8 point Calibri (probe lanes at 100 percent).
const EA_BAND_EXTRA: f64 = 1.0;

impl PartitionShape {
    fn lines(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<TextLine> {
        let mut lines = Vec::new();
        if let Some(st) = stereotype_text(ctx, el) {
            lines.push(TextLine::new(
                st,
                ctx.style.font.clone(),
                ctx.style.text,
                Align::Center,
            ));
        }
        lines.push(TextLine::new(
            display_name(ctx, el),
            ctx.style.font.clone(),
            ctx.style.text,
            Align::Center,
        ));
        lines
    }

    /// Thickness of the name band.
    fn band(ctx: &ShapeContext<'_>, el: &ElementContent) -> f64 {
        let lines = Self::lines(ctx, el);
        // Horizontal lanes write stereotype and name on one line.
        let text_h = if el.vertical {
            lines_height(ctx.fonts, &lines)
        } else {
            ctx.line_height()
        };
        (text_h + 2.0 * BAND_PAD).ceil()
    }
}

impl NativeShape for PartitionShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let lw = ctx.style.line_width;
        let ea = ctx.profile.id == ProfileId::Standard;
        // Enterprise Architect draws a lane's lines with the frame pen on
        // its edges, so adjoining lanes share one line (probe lanes at 100
        // percent: x 574 grey and 575 black for both the right edge of one
        // lane and the left edge of the next).
        let (i, pen) = if ea {
            let shift = FRAME_LINE_SHIFT * lw;
            (
                Rect::new(
                    rect.left() + shift,
                    rect.top() + shift,
                    rect.width(),
                    rect.height(),
                ),
                Stroke::solid(ctx.style.line, FRAME_LINE_WIDTH * lw),
            )
        } else {
            (border_rect(rect, lw), ctx.style.border())
        };
        let band = Self::band(ctx, el) + if ea { EA_BAND_EXTRA } else { 0.0 };
        let mut lines = Self::lines(ctx, el);
        let mut p = Path::new();
        if el.vertical {
            let y = if ea {
                (rect.top() + band).round() + FRAME_LINE_SHIFT * lw
            } else {
                (i.top() + band).round() + 0.5
            };
            if ea {
                // The name of a vertical lane is bold.
                for l in &mut lines {
                    l.style = l.style.clone().with_bold(true);
                }
            }
            p.move_to(Point::new(i.left(), i.bottom()))
                .line_to(Point::new(i.left(), i.top()))
                .line_to(Point::new(i.right(), i.top()))
                .line_to(Point::new(i.right(), i.bottom()))
                .move_to(Point::new(i.left(), y))
                .line_to(Point::new(i.right(), y));
            ops.extend(
                layout_lines(
                    ctx.fonts,
                    &lines,
                    rect.left(),
                    rect.width(),
                    rect.top() + BAND_PAD,
                )
                .0,
            );
        } else {
            let x = if ea {
                (rect.left() + band).round() + FRAME_LINE_SHIFT * lw
            } else {
                (i.left() + band).round() + 0.5
            };
            p.move_to(Point::new(i.right(), i.top()))
                .line_to(Point::new(i.left(), i.top()))
                .line_to(Point::new(i.left(), i.bottom()))
                .line_to(Point::new(i.right(), i.bottom()))
                .move_to(Point::new(x, i.top()))
                .line_to(Point::new(x, i.bottom()));
            let text: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
            let text = text.join(" ");
            let style = ctx.style.font.clone();
            let m = ctx.fonts.line_metrics(&style);
            let w = ctx.fonts.measure(&text, &style);
            // Read from bottom to top, centred along the band.
            let origin = Point::new(
                (rect.left() + BAND_PAD + m.ascent).round(),
                (rect.center().y + w / 2.0).round(),
            );
            ops.extend(rotated_text(
                ctx,
                &text,
                &style,
                ctx.style.text,
                origin,
                -FRAC_PI_2,
            ));
        }
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: pen,
        });
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = Self::lines(ctx, el);
        let w = lines_width(ctx.fonts, &lines) + 2.0 * BAND_PAD;
        let band = Self::band(ctx, el);
        if el.vertical {
            Size::new(w.ceil(), band + 10.0)
        } else {
            Size::new(band + 10.0, w.ceil())
        }
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}

/// Expansion Region, Interruptible Activity Region, Structured Activity,
/// Loop and Conditional Nodes: a dashed rounded rectangle without fill,
/// with the keyword at the top left and the name centred at the top
/// (FR-VIS-188, `d-region.png`, `expansion-region-6262.png`). Partitions of
/// Loop and Conditional Nodes are separated by dashed lines.
#[derive(Debug)]
pub(crate) struct ActivityRegionShape;

/// Text inset from the region border.
const REGION_PAD: f64 = 6.0;

impl NativeShape for ActivityRegionShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let r = ACTION_RADIUS
            .min(rect.height() / 2.0)
            .min(rect.width() / 2.0);
        let mut border = Path::new();
        border.rounded_rect(border_rect(rect, ctx.style.line_width), r);
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: ctx.style.border().dashed(&REGION_DASH),
        });
        let mut y = rect.top() + REGION_PAD;
        let lh = ctx.line_height();
        if let Some(k) = el.keyword.as_deref() {
            // The keyword sits alone at the top left; a name goes below it.
            let line = TextLine::new(
                ctx.options.guillemet(k),
                ctx.style.font.clone(),
                ctx.style.text,
                Align::Left,
            );
            ops.extend(
                layout_lines(
                    ctx.fonts,
                    std::slice::from_ref(&line),
                    rect.left() + REGION_PAD + r / 2.0,
                    rect.width(),
                    y,
                )
                .0,
            );
            y += lh;
        }
        let name = display_name(ctx, el);
        if !name.is_empty() {
            let line = TextLine::new(name, ctx.name_style(el), ctx.style.text, Align::Center);
            ops.extend(
                layout_lines(
                    ctx.fonts,
                    std::slice::from_ref(&line),
                    rect.left(),
                    rect.width(),
                    y,
                )
                .0,
            );
            y += lh;
        }
        ops.extend(super::state::region_dividers(
            ctx,
            el,
            rect,
            y,
            &REGION_DASH,
        ));
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let w = ctx.measure(&display_name(ctx, el), &ctx.name_style(el));
        Size::new(
            (w + 2.0 * REGION_PAD).ceil(),
            (ctx.line_height() + 2.0 * REGION_PAD).ceil(),
        )
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::RoundedRect {
            rect,
            radius: ACTION_RADIUS
                .min(rect.height() / 2.0)
                .min(rect.width() / 2.0),
        }
    }
}
