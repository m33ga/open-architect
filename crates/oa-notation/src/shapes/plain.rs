//! Note, Constraint, Text and System Boundary (FR-VIS-189 to FR-VIS-192,
//! FR-VIS-201).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, layout_lines, lines_height,
    lines_width, wrapped,
};
use oa_text::TextStyle;

use crate::{Color, DrawOp, ElementContent, ElementKind, NoteStyle, Paint, RichParagraph, Stroke};

/// Size of the folded corner of a Note (FR-VIS-189).
pub(crate) const NOTE_FOLD: f64 = 11.0;
/// Text padding inside a Note.
const NOTE_PAD: f64 = 6.0;
/// Top padding of a boundary name.
const BOUNDARY_TOP: f64 = 4.0;
/// Where list items' text starts in formatted notes, from the text's left
/// edge, whatever the list level (Enterprise Architect 17.2: 30 px at 100
/// percent, also after "10.").
const LIST_TEXT: f64 = 30.0;
/// How far each nested list level moves its bullet or number in (11 px).
const LIST_NEST: f64 = 11.0;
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
/// a list item's bullet or number starts at the left edge (moved in by
/// level) and its text at one column for every level, words wrap at spaces
/// across differently styled runs and are never broken. Returns the lines
/// of runs.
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
        let indent = if p.depth > 0 { LIST_TEXT } else { 0.0 };
        let mut line: Vec<Run> = Vec::new();
        if let Some(marker) = &p.marker {
            line.push(Run {
                x: f64::from(p.depth.saturating_sub(1)) * LIST_NEST,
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

    fn points(el: &ElementContent, rect: Rect) -> Vec<Point> {
        let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
        if el.note_style != NoteStyle::Folded {
            return vec![
                Point::new(l, t),
                Point::new(r, t),
                Point::new(r, b),
                Point::new(l, b),
            ];
        }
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
        outline.polygon(&Self::points(el, rect));
        if let Some(s) = ctx.shadow(&outline) {
            ops.push(s);
        }
        ops.push(DrawOp::Fill {
            path: outline,
            paint: ctx.style.fill_paint(rect),
        });
        ops.push(DrawOp::PushClip({
            let mut c = Path::new();
            c.polygon(&Self::points(el, rect));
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
            // Enterprise Architect starts it at the top, lower under a pin,
            // a band or a clip.
            Some([_, top]) => rect.top() + top + note_text_drop(el.note_style),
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
        if el.note_style != NoteStyle::Folded {
            if el.note_style == NoteStyle::Banded {
                ops.insert(ops.len() - 1, band(rect));
            }
            let mut border = Path::new();
            border.rect(inner);
            ops.push(DrawOp::Stroke {
                path: border,
                stroke: ctx.style.border(),
            });
            match el.note_style {
                NoteStyle::Pinned => ops.extend(pin(rect)),
                NoteStyle::Clipped => ops.push(clip(rect)),
                _ => {}
            }
            return ops;
        }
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

    fn outline(&self, _ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        Outline::Polygon(Self::points(el, rect))
    }
}

/// How much lower than on a folded Note the text of a Note starts
/// (Enterprise Architect 17.2 at 100 percent: 3 px under a pin, 8 px
/// under a band or a clip).
fn note_text_drop(style: NoteStyle) -> f64 {
    match style {
        NoteStyle::Folded => 0.0,
        NoteStyle::Pinned => 3.0,
        NoteStyle::Banded | NoteStyle::Clipped => 8.0,
    }
}

/// The shaded band under the top edge of a banded Note (`NS=4`): from
/// #E9DEE9 2 px below the top edge to the note colour 12 px lower.
fn band(rect: Rect) -> DrawOp {
    let top = rect.top() + 2.0;
    let mut p = Path::new();
    p.rect(Rect::new(rect.left(), top, rect.width(), 12.0));
    DrawOp::Fill {
        path: p,
        paint: Paint::LinearGradient {
            start: Point::new(rect.left(), top),
            end: Point::new(rect.left(), top + 12.0),
            stops: vec![
                crate::GradientStop {
                    offset: 0.0,
                    color: Color::rgb(0xE9, 0xDE, 0xE9),
                },
                crate::GradientStop {
                    offset: 1.0,
                    color: Color::rgb(0xF7, 0xF3, 0xF7),
                },
            ],
        },
    }
}

/// The pin of a pinned Note (`NS=3`), as Enterprise Architect 17.2 draws
/// it at 100 percent: a 19 px disc centred on the top edge's middle 5 px
/// below it, #C0C0C0 with a #6C6C6C rim, a lighter #E3E3E3 disc and a
/// white highlight up and left of its centre.
fn pin(rect: Rect) -> Vec<DrawOp> {
    let c = Point::new(rect.center().x, rect.top() + 5.0);
    let disc = |center: Point, r: f64| {
        let mut p = Path::new();
        p.ellipse(Rect::new(center.x - r, center.y - r, 2.0 * r, 2.0 * r));
        p
    };
    let solid = |center: Point, r: f64, color: Color| DrawOp::Fill {
        path: disc(center, r),
        paint: Paint::Solid(color),
    };
    vec![
        solid(c, 9.5, Color::rgb(0xC0, 0xC0, 0xC0)),
        solid(
            Point::new(c.x - 1.0, c.y - 0.5),
            6.5,
            Color::rgb(0xE3, 0xE3, 0xE3),
        ),
        solid(
            Point::new(c.x - 2.0, c.y - 2.0),
            5.0,
            Color::rgb(0xF4, 0xF4, 0xF4),
        ),
        solid(Point::new(c.x - 2.0, c.y - 2.0), 4.0, Color::WHITE),
        DrawOp::Stroke {
            path: disc(c, 9.5),
            stroke: Stroke::solid(Color::rgb(0x6C, 0x6C, 0x6C), 1.0),
        },
    ]
}

/// The paper clip of a clipped Note (`NS=5`), traced from Enterprise
/// Architect 17.2's drawing at 100 percent: a wire loop over the top left
/// edge, 12 to 30 px from the left.
fn clip(rect: Rect) -> DrawOp {
    // Pixel centres relative to the note's top left corner.
    const POINTS: [(f64, f64); 16] = [
        (22.5, -0.5),
        (21.5, -1.5),
        (19.5, -2.5),
        (16.5, -2.0),
        (14.0, -0.5),
        (12.8, 1.5),
        (12.8, 3.5),
        (14.0, 5.0),
        (22.5, 13.5),
        (24.5, 14.5),
        (26.5, 14.3),
        (28.3, 12.8),
        (29.0, 11.0),
        (28.5, 10.0),
        (26.0, 7.0),
        (24.5, 5.5),
    ];
    let mut p = Path::new();
    let pts: Vec<Point> = POINTS
        .iter()
        .map(|&(x, y)| Point::new(rect.left() + x, rect.top() + y))
        .collect();
    p.polyline(&pts);
    DrawOp::Stroke {
        path: p,
        stroke: Stroke::solid(Color::rgb(0x89, 0x8B, 0x8D), 1.0),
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
