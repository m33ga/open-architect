//! Note, Constraint, Text and System Boundary (FR-VIS-189 to FR-VIS-192,
//! FR-VIS-201).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, layout_lines, lines_height,
    lines_width, wrapped,
};
use crate::{DrawOp, ElementContent, ElementKind};

/// Size of the folded corner of a Note (FR-VIS-189).
pub(crate) const NOTE_FOLD: f64 = 11.0;
/// Text padding inside a Note.
const NOTE_PAD: f64 = 6.0;
/// Top padding of a boundary name.
const BOUNDARY_TOP: f64 = 4.0;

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
        let style = ctx.style.font.clone().with_italic(ctx.options.italic_notes);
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
        let width = rect.width() - 2.0 * NOTE_PAD;
        let lines = Self::lines(ctx, el, width);
        // Text that fits is centred vertically, as in the baseline's notes.
        let text_h = lines_height(ctx.fonts, &lines);
        let top = (rect.top() + (rect.height() - text_h) / 2.0)
            .round()
            .max(rect.top() + NOTE_PAD);
        let (text, _) = layout_lines(ctx.fonts, &lines, rect.left() + NOTE_PAD, width, top);
        ops.extend(text);
        ops.push(DrawOp::PopClip);
        let inner = border_rect(rect, ctx.style.line_width);
        let (l, t, r, b) = (inner.left(), inner.top(), inner.right(), inner.bottom());
        let fold = NOTE_FOLD;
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
