//! Note, Constraint, Text and System Boundary (FR-VIS-189 to FR-VIS-192,
//! FR-VIS-201).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, layout_lines, lines_height,
    lines_width, wrapped,
};
use oa_text::TextStyle;

use crate::{Color, DrawOp, ElementContent, ElementKind, Paint, RichParagraph};

/// Size of the folded corner of a Note (FR-VIS-189).
pub(crate) const NOTE_FOLD: f64 = 11.0;
/// Text padding inside a Note.
const NOTE_PAD: f64 = 6.0;
/// Top padding of a boundary name.
const BOUNDARY_TOP: f64 = 4.0;
/// Indent of each list level of formatted notes [inferred].
const LIST_INDENT: f64 = 16.0;
/// Size of superscript and subscript text relative to the font [inferred].
const SCRIPT_SCALE: f64 = 0.7;

/// One placed run of formatted text.
struct Run {
    x: f64,
    text: String,
    style: TextStyle,
    color: Color,
    /// Baseline shift, negative upwards.
    rise: f64,
}

/// Lays out formatted notes (FR-VIS-189): every paragraph starts a line,
/// list items are indented by level with their bullet or number in the
/// indent, words wrap at spaces across differently styled runs and are
/// never broken. Returns the lines of runs.
fn rich_lines(
    ctx: &ShapeContext<'_>,
    paragraphs: &[RichParagraph],
    base: &TextStyle,
    color: Color,
    width: f64,
) -> Vec<Vec<Run>> {
    let ascent = ctx.fonts.line_metrics(base).ascent;
    let mut lines = Vec::new();
    for p in paragraphs {
        let indent = f64::from(p.depth) * LIST_INDENT;
        let mut line: Vec<Run> = Vec::new();
        if let Some(marker) = &p.marker {
            line.push(Run {
                x: indent - LIST_INDENT + 4.0,
                text: marker.clone(),
                style: base.clone(),
                color,
                rise: 0.0,
            });
        }
        let mut x = indent;
        let mut empty = true;
        for span in &p.spans {
            let mut style = base
                .clone()
                .with_bold(base.bold || span.bold)
                .with_italic(base.italic || span.italic)
                .with_underline(span.underline);
            let mut rise = 0.0;
            if span.shift != 0 {
                style.size_pt = (style.size_pt * SCRIPT_SCALE).round().max(1.0);
                rise = if span.shift > 0 {
                    -(ascent * 0.35).round()
                } else {
                    (ascent * 0.15).round()
                };
            }
            let c = span.color.unwrap_or(color);
            // Words keep the spaces that follow them.
            for word in span.text.split_inclusive(' ') {
                let w = ctx.fonts.measure(word, &style);
                let ink = ctx.fonts.measure(word.trim_end(), &style);
                if !empty && x + ink > width + 1e-9 {
                    lines.push(std::mem::take(&mut line));
                    x = indent;
                    empty = true;
                }
                if empty && word.trim().is_empty() {
                    continue;
                }
                line.push(Run {
                    x,
                    text: word.to_owned(),
                    style: style.clone(),
                    color: c,
                    rise,
                });
                x += w;
                empty = false;
            }
        }
        lines.push(line);
    }
    lines
}

/// Draws formatted lines from `top`; returns the operations.
fn rich_ops(lines: Vec<Vec<Run>>, left: f64, top: f64, pitch: f64, ascent: f64) -> Vec<DrawOp> {
    let mut ops = Vec::new();
    for (i, line) in lines.into_iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "few lines")]
        let baseline = top + i as f64 * pitch + ascent;
        for run in line {
            ops.push(DrawOp::Text {
                origin: Point::new(left + run.x, baseline + run.rise),
                text: run.text,
                style: run.style,
                color: run.color,
            });
        }
    }
    ops
}

fn note_text(el: &ElementContent) -> String {
    let text = if el.notes.is_empty() {
        &el.name
    } else {
        &el.notes
    };
    if el.kind == ElementKind::Constraint && !text.starts_with('{') {
        format!("{{{text}}}")
    } else {
        text.clone()
    }
}

/// Note and Constraint: a rectangle with a folded top right corner.
#[derive(Debug)]
pub(crate) struct NoteShape;

impl NoteShape {
    fn lines(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Vec<TextLine> {
        let style = ctx
            .style
            .font
            .clone()
            .with_italic(ctx.options.italic_notes || ctx.profile.note_italic);
        wrapped(
            ctx.fonts,
            &note_text(el),
            &style,
            ctx.style.text,
            Align::Left,
            width,
        )
    }

    fn points(rect: Rect) -> Vec<Point> {
        let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
        vec![
            Point::new(l, t),
            Point::new(r - NOTE_FOLD, t),
            Point::new(r, t + NOTE_FOLD),
            Point::new(r, b),
            Point::new(l, b),
        ]
    }
}

impl NativeShape for NoteShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let mut outline = Path::new();
        outline.polygon(&Self::points(rect));
        if let Some(s) = ctx.shadow(&outline) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: outline,
            paint: ctx.style.fill_paint(rect),
        });
        ops.push(DrawOp::PushClip({
            let mut c = Path::new();
            c.polygon(&Self::points(rect));
            c
        }));
        let inset = ctx.profile.note_inset;
        let pad = inset.map_or(NOTE_PAD, |[left, _]| left);
        let width = rect.width() - 2.0 * pad;
        let base = ctx
            .style
            .font
            .clone()
            .with_italic(ctx.options.italic_notes || ctx.profile.note_italic);
        let metrics = ctx.fonts.line_metrics(&base);
        let centred = |text_h: f64| match inset {
            // Enterprise Architect starts it at the top.
            Some([_, top]) => rect.top() + top,
            // Text that fits is centred vertically, as in the
            // documentation's notes.
            None => (rect.top() + (rect.height() - text_h) / 2.0)
                .round()
                .max(rect.top() + NOTE_PAD),
        };
        if el.notes_rich.is_empty() {
            let lines = Self::lines(ctx, el, width);
            let top = centred(lines_height(ctx.fonts, &lines));
            let (text, _) = layout_lines(ctx.fonts, &lines, rect.left() + pad, width, top);
            ops.extend(text);
        } else {
            let lines = rich_lines(ctx, &el.notes_rich, &base, ctx.style.text, width);
            #[expect(clippy::cast_precision_loss, reason = "few lines")]
            let top = centred(lines.len() as f64 * metrics.height);
            ops.extend(rich_ops(
                lines,
                rect.left() + pad,
                top,
                metrics.height,
                metrics.ascent,
            ));
        }
        ops.push(DrawOp::PopClip);
        let inner = border_rect(rect, ctx.style.line_width);
        let (l, t, r, b) = (inner.left(), inner.top(), inner.right(), inner.bottom());
        let fold = NOTE_FOLD;
        if let Some(fill) = ctx.profile.note_fold {
            let mut corner = Path::new();
            corner.polygon(&[
                Point::new(r - fold, t),
                Point::new(r - fold, t + fold),
                Point::new(r, t + fold),
            ]);
            ops.push(DrawOp::Fill {
                path: corner,
                paint: Paint::Solid(fill),
            });
        }
        let mut border = Path::new();
        border.polygon(&[
            Point::new(l, t),
            Point::new(r - fold, t),
            Point::new(r, t + fold),
            Point::new(r, b),
            Point::new(l, b),
        ]);
        border
            .move_to(Point::new(r - fold, t))
            .line_to(Point::new(r - fold, t + fold))
            .line_to(Point::new(r, t + fold));
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: ctx.style.border(),
        });
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = Self::lines(ctx, el, f64::INFINITY);
        Size::new(
            (lines_width(ctx.fonts, &lines) + 2.0 * NOTE_PAD + NOTE_FOLD).ceil(),
            (lines_height(ctx.fonts, &lines) + 2.0 * NOTE_PAD).ceil(),
        )
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Polygon(Self::points(rect))
    }
}

/// Text element: only text (FR-VIS-201).
#[derive(Debug)]
pub(crate) struct TextShape;

impl TextShape {
    fn lines(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Vec<TextLine> {
        let text = if el.notes.is_empty() {
            &el.name
        } else {
            &el.notes
        };
        wrapped(
            ctx.fonts,
            text,
            &ctx.style.font,
            ctx.style.text,
            Align::Left,
            width,
        )
    }
}

impl NativeShape for TextShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let (ops, _) = layout_lines(
            ctx.fonts,
            &Self::lines(ctx, el, rect.width()),
            rect.left(),
            rect.width(),
            rect.top(),
        );
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = Self::lines(ctx, el, f64::INFINITY);
        Size::new(
            lines_width(ctx.fonts, &lines).ceil(),
            lines_height(ctx.fonts, &lines).ceil(),
        )
    }
}

/// System Boundary: a rectangle with the name at the top, behind its
/// contents (FR-VIS-192).
#[derive(Debug)]
pub(crate) struct BoundaryShape;

impl BoundaryShape {
    fn lines(ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Vec<TextLine> {
        let mut lines = Vec::new();
        if let Some(st) = super::stereotype_text(ctx, el) {
            lines.push(TextLine::new(
                st,
                ctx.style.font.clone(),
                ctx.style.text,
                Align::Center,
            ));
        }
        lines.extend(wrapped(
            ctx.fonts,
            &el.name,
            &ctx.style.font,
            ctx.style.text,
            Align::Center,
            width,
        ));
        lines
    }
}

impl NativeShape for BoundaryShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let mut p = Path::new();
        p.rect(rect);
        ops.push(DrawOp::Fill {
            path: p,
            paint: ctx.style.fill_paint(rect),
        });
        let (text, _) = layout_lines(
            ctx.fonts,
            &Self::lines(ctx, el, rect.width() - 8.0),
            rect.left() + 4.0,
            rect.width() - 8.0,
            rect.top() + BOUNDARY_TOP,
        );
        ops.extend(text);
        let mut b = Path::new();
        b.rect(border_rect(rect, ctx.style.line_width));
        ops.push(DrawOp::Stroke {
            path: b,
            stroke: ctx.style.border(),
        });
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let lines = Self::lines(ctx, el, f64::INFINITY);
        Size::new(
            (lines_width(ctx.fonts, &lines) + 8.0).ceil(),
            (lines_height(ctx.fonts, &lines) + 2.0 * BOUNDARY_TOP).ceil(),
        )
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        Outline::Rect(rect)
    }
}
