//! Shapes drawn as a fixed figure with a movable label outside it
//! (FR-VIS-153 to FR-VIS-155): activity control nodes, state machine
//! pseudostates, the Accept Time Event hourglass, Message Endpoints, Gates,
//! the n-ary Association diamond and the analysis stereotype icons
//! (FR-VIS-166, FR-VIS-175, FR-VIS-176, Table VIS-T4).

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use oa_geom::{Affine, Outline, Path, Point, Rect, Size};
use oa_text::TextStyle;

use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, layout_lines,
    lines_height, lines_width, stereotype_text,
};
use crate::{Color, DrawOp, ElementContent, Paint, ProfileId};

/// Gap between a figure and its label.
const LABEL_GAP: f64 = 3.0;
/// Distance of a Decision label from the diamond's right vertex
/// (`d-decision.png`, FR-VIS-155).
const DECISION_LABEL_GAP: f64 = 5.0;
/// Enterprise Architect 17.2: from a Decision's name's last baseline up to
/// the diamond's top corner (probe Dec, Dec30, Mrg at 100 percent: ink
/// bottom 5 px above the top corner).
const DECISION_LABEL_RAISE: f64 = 4.0;
/// Enterprise Architect 17.2 draws Fork and Join bars 6 px thick at the
/// top or left of their bounds whatever their stored thickness (probe
/// bars stored 6 and 10 px thick).
const BAR_THICKNESS: f64 = 6.0;

/// The figure an [`IconShape`] draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconFigure {
    /// A filled circle in the line colour (Initial, FR-VIS-175).
    Initial,
    /// A ring with a concentric dot (Activity Final, Final State).
    Final,
    /// A circle with a cross from rim to rim (Flow Final, Exit Point).
    CircleCross,
    /// A diamond touching the mid-points of the bounds (Decision, Merge,
    /// Choice, n-ary Association).
    Diamond,
    /// A solid bar filling the bounds (Fork/Join).
    Bar,
    /// Two triangles meeting at their tips (Accept Time Event).
    Hourglass,
    /// A small filled circle (Junction, Message Endpoint).
    Dot,
    /// A circle with a letter: `H` (shallow) or `H*` (deep History).
    History {
        /// Deep history.
        deep: bool,
    },
    /// An empty circle (Entry Point).
    Circle,
    /// A cross from corner to corner (Terminate).
    Cross,
    /// A circle with an asterisk (State Synch).
    Synch,
    /// A small square (Diagram Gate).
    Square,
    /// A circle with a vertical bar on its left (analysis «boundary»).
    Boundary,
    /// A circle with an arrowhead on its top (analysis «control»).
    Control,
    /// A circle resting on a horizontal line (analysis «entity»).
    Entity,
}

impl IconFigure {
    /// Width to height ratio of the figure box; `None` fills the bounds.
    fn aspect(self) -> Option<f64> {
        match self {
            Self::Diamond | Self::Bar | Self::Hourglass | Self::Cross | Self::Square => None,
            // `exampleofasequencediagram.png`: a 42 px circle and the bar
            // 5 px to its left, 47 x 42 px without the shadow.
            Self::Boundary => Some(47.0 / 42.0),
            // `d-control2.png`: the arrowhead rises above the circle.
            Self::Control => Some(1.0 / 1.1),
            _ => Some(1.0),
        }
    }

    /// `true` when the label carries the element name style (bold), as for
    /// classifier icons; control nodes and pseudostates have regular labels.
    fn named_classifier(self) -> bool {
        matches!(self, Self::Boundary | Self::Control | Self::Entity)
    }
}

/// A figure with its label outside.
#[derive(Debug)]
pub(crate) struct IconShape {
    pub(crate) figure: IconFigure,
}

/// The largest box of `aspect` (width / height) inside `rect`, centred
/// horizontally and at the top (FR-VIS-153).
pub(crate) fn fit_box(rect: Rect, aspect: f64) -> Rect {
    let w = rect.width().min(rect.height() * aspect);
    let h = w / aspect;
    Rect::new(rect.center().x - w / 2.0, rect.top(), w, h)
}

/// A circle path inscribed in the square `r`.
pub(crate) fn circle(r: Rect) -> Path {
    let mut p = Path::new();
    p.ellipse(r);
    p
}

/// A closed polygon path.
pub(crate) fn polygon(points: &[Point]) -> Path {
    let mut p = Path::new();
    p.polygon(points);
    p
}

/// The label lines of an icon: stereotype and name.
fn label_lines(ctx: &ShapeContext<'_>, el: &ElementContent, named: bool) -> Vec<TextLine> {
    let mut lines = Vec::new();
    if let Some(st) = stereotype_text(ctx, el) {
        lines.push(TextLine::new(
            st,
            ctx.style.font.clone(),
            ctx.style.text,
            Align::Center,
        ));
    }
    let name = display_name(ctx, el);
    if !name.is_empty() {
        let style = if named {
            ctx.name_style(el)
        } else {
            ctx.style.font.clone()
        };
        lines.push(TextLine::new(name, style, ctx.style.text, Align::Center));
    }
    lines
}

/// Draws label lines centred under `figure` (FR-VIS-154).
pub(crate) fn label_under(ctx: &ShapeContext<'_>, lines: &[TextLine], figure: Rect) -> Vec<DrawOp> {
    let w = lines_width(ctx.fonts, lines);
    layout_lines(
        ctx.fonts,
        lines,
        figure.center().x - w / 2.0,
        w,
        figure.bottom() + LABEL_GAP,
    )
    .0
}

/// Text drawn as filled glyph outlines turned by `angle` radians about
/// `origin`, the left end of its baseline. Used for the vertical names of
/// horizontal swimlanes (FR-VIS-186) without a rotated text primitive in
/// the display list.
pub(crate) fn rotated_text(
    ctx: &ShapeContext<'_>,
    text: &str,
    style: &TextStyle,
    color: Color,
    origin: Point,
    angle: f64,
) -> Vec<DrawOp> {
    let run = ctx.fonts.shape(text, style);
    let size = run.em;
    let place = Affine::rotate(angle).then(Affine::translate(origin.x, origin.y));
    let mut path = Path::new();
    for g in &run.glyphs {
        let outline = run.font.glyph_outline(g.id);
        if outline.is_empty() {
            continue;
        }
        let t = Affine::scale(size, size)
            .then(Affine::translate(g.x, g.y))
            .then(place);
        path.extend(&outline.transform(t));
    }
    let mut ops = vec![DrawOp::Fill {
        path,
        paint: Paint::Solid(color),
    }];
    if style.underline {
        let m = ctx.fonts.line_metrics(style);
        let mut u = Path::new();
        u.rect(Rect::new(
            0.0,
            m.underline_offset,
            run.width,
            m.underline_thickness,
        ));
        ops.push(DrawOp::Fill {
            path: u.transform(place),
            paint: Paint::Solid(color),
        });
    }
    ops
}

impl IconShape {
    /// The box the figure occupies inside the element bounds.
    pub(crate) fn figure_box(&self, el: &ElementContent, rect: Rect) -> Rect {
        // Heading a lifeline or naming a participant of a communication
        // diagram, as Enterprise Architect 17.2 draws both.
        if (el.head || el.participant) && self.figure.named_classifier() {
            return self.head_box(rect);
        }
        match self.figure.aspect() {
            Some(aspect) => {
                let b = fit_box(rect, aspect);
                // Point-like figures sit in the middle of their bounds.
                Rect::new(
                    b.left(),
                    rect.center().y - b.height() / 2.0,
                    b.width(),
                    b.height(),
                )
            }
            None => rect,
        }
    }

    /// The box of an analysis icon heading a lifeline, as Enterprise
    /// Architect 17.2 draws it: a circle 5/6 of the head's smaller side,
    /// centred and at the top of the head; the bar of a boundary sticks
    /// out on the left and the arrowhead of a control above.
    fn head_box(&self, rect: Rect) -> Rect {
        let d = (rect.width().min(rect.height()) * 5.0 / 6.0).round();
        let left = rect.center().x - d / 2.0;
        match self.figure {
            IconFigure::Boundary => {
                let w = d * self.figure.aspect().unwrap_or(1.0);
                Rect::new(left + d - w, rect.top(), w, d)
            }
            IconFigure::Control => Rect::new(left, rect.top() - d * 0.1, d, d * 1.1),
            _ => Rect::new(left, rect.top(), d, d + 1.0),
        }
    }

    /// The circle of an analysis icon or a round pseudostate.
    fn round(&self, b: Rect) -> Rect {
        match self.figure {
            IconFigure::Boundary => {
                let d = b.height();
                Rect::new(b.right() - d, b.top(), d, d)
            }
            IconFigure::Control => {
                let d = b.width();
                Rect::new(b.left(), b.bottom() - d, d, d)
            }
            IconFigure::Entity => {
                // The tangent line lies on the bottom edge.
                let d = b.height() - 1.0;
                Rect::new(b.center().x - d / 2.0, b.top(), d, d)
            }
            _ => b,
        }
    }

    #[expect(clippy::too_many_lines, reason = "one arm per figure reads best")]
    fn figure_ops(&self, ctx: &ShapeContext<'_>, b: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let border = ctx.style.border();
        let lw = ctx.style.line_width;
        let fill = ctx.style.fill_paint(b);
        let line_fill = Paint::Solid(ctx.style.line);
        let shaded = |ops: &mut Vec<DrawOp>, path: Path, paint: Paint| {
            if let Some(s) = ctx.shadow(&path) {
                ops.push(s);
            }
            ops.push(DrawOp::Fill { path, paint });
        };
        match self.figure {
            IconFigure::Initial | IconFigure::Dot => {
                shaded(&mut ops, circle(b), line_fill);
            }
            IconFigure::Final => {
                shaded(&mut ops, circle(b), fill);
                ops.push(DrawOp::Stroke {
                    path: circle(border_rect(b, lw)),
                    stroke: border,
                });
                // `d-final.png`: a 10 px dot in a 21 px ring.
                let inner = b.inflate(-b.width() * 0.26);
                ops.push(DrawOp::Fill {
                    path: circle(inner),
                    paint: line_fill,
                });
            }
            IconFigure::CircleCross | IconFigure::Circle | IconFigure::History { .. } => {
                shaded(&mut ops, circle(b), fill);
                let mut path = circle(border_rect(b, lw));
                if self.figure == IconFigure::CircleCross {
                    let c = b.center();
                    let r = (b.width() - lw) / 2.0 * FRAC_1_SQRT_2;
                    path.move_to(Point::new(c.x - r, c.y - r))
                        .line_to(Point::new(c.x + r, c.y + r))
                        .move_to(Point::new(c.x + r, c.y - r))
                        .line_to(Point::new(c.x - r, c.y + r));
                }
                ops.push(DrawOp::Stroke {
                    path,
                    stroke: border,
                });
                if let IconFigure::History { deep } = self.figure {
                    ops.extend(centred_text(ctx, if deep { "H*" } else { "H" }, b.center()));
                }
            }
            IconFigure::Synch => {
                shaded(&mut ops, circle(b), fill);
                let mut path = circle(border_rect(b, lw));
                let c = b.center();
                let r = b.width() * 0.32;
                for k in 0..4 {
                    let a = f64::from(k) * PI / 4.0;
                    let (s, co) = a.sin_cos();
                    path.move_to(Point::new(c.x - r * co, c.y - r * s))
                        .line_to(Point::new(c.x + r * co, c.y + r * s));
                }
                ops.push(DrawOp::Stroke {
                    path,
                    stroke: border,
                });
            }
            IconFigure::Diamond => {
                let c = b.center();
                let pts = [
                    Point::new(c.x, b.top()),
                    Point::new(b.right(), c.y),
                    Point::new(c.x, b.bottom()),
                    Point::new(b.left(), c.y),
                ];
                shaded(&mut ops, polygon(&pts), fill);
                let i = b.inflate(-lw / 2.0);
                ops.push(DrawOp::Stroke {
                    path: polygon(&[
                        Point::new(c.x, i.top()),
                        Point::new(i.right(), c.y),
                        Point::new(c.x, i.bottom()),
                        Point::new(i.left(), c.y),
                    ]),
                    stroke: border,
                });
            }
            IconFigure::Bar => {
                let mut p = Path::new();
                let b = if ctx.profile.id != ProfileId::Standard {
                    b
                } else if b.width() >= b.height() {
                    Rect::new(b.left(), b.top(), b.width(), b.height().min(BAR_THICKNESS))
                } else {
                    Rect::new(b.left(), b.top(), b.width().min(BAR_THICKNESS), b.height())
                };
                p.rect(b);
                shaded(&mut ops, p, Paint::Solid(ctx.profile.bar));
            }
            IconFigure::Hourglass => {
                let pts = [
                    Point::new(b.left(), b.top()),
                    Point::new(b.right(), b.top()),
                    Point::new(b.left(), b.bottom()),
                    Point::new(b.right(), b.bottom()),
                ];
                shaded(&mut ops, polygon(&pts), fill);
                let i = b.inflate(-lw / 2.0);
                ops.push(DrawOp::Stroke {
                    path: polygon(&[
                        Point::new(i.left(), i.top()),
                        Point::new(i.right(), i.top()),
                        Point::new(i.left(), i.bottom()),
                        Point::new(i.right(), i.bottom()),
                    ]),
                    stroke: border,
                });
            }
            IconFigure::Cross => {
                let i = b.inflate(-lw / 2.0);
                let mut p = Path::new();
                p.move_to(Point::new(i.left(), i.top()))
                    .line_to(Point::new(i.right(), i.bottom()))
                    .move_to(Point::new(i.right(), i.top()))
                    .line_to(Point::new(i.left(), i.bottom()));
                ops.push(DrawOp::Stroke {
                    path: p,
                    stroke: border,
                });
            }
            IconFigure::Square => {
                let mut p = Path::new();
                p.rect(b);
                shaded(&mut ops, p, fill);
                let mut s = Path::new();
                s.rect(border_rect(b, lw));
                ops.push(DrawOp::Stroke {
                    path: s,
                    stroke: border,
                });
            }
            IconFigure::Boundary | IconFigure::Control | IconFigure::Entity => {
                let c = self.round(b);
                shaded(&mut ops, circle(c), fill);
                let mut path = circle(border_rect(c, lw));
                let mid = c.center().y.round() + 0.5;
                match self.figure {
                    IconFigure::Boundary => {
                        // Enterprise Architect 17.2: the bar spans all but
                        // the top and bottom 7 percent of the circle.
                        let x = b.left() + lw / 2.0;
                        path.move_to(Point::new(x, c.top() + c.height() * 0.07))
                            .line_to(Point::new(x, c.bottom() - c.height() * 0.07))
                            .move_to(Point::new(x, mid))
                            .line_to(Point::new(c.left(), mid));
                    }
                    IconFigure::Control => {
                        // An open arrowhead on the top of the circle,
                        // pointing left, its tip at the top of the circle
                        // (Enterprise Architect 17.2: arms 0.16 of the
                        // diameter long, 0.14 up and down).
                        let tip = Point::new(c.center().x, c.top() + lw / 2.0);
                        let (a, rise) = (c.width() * 0.16, c.width() * 0.14);
                        path.move_to(Point::new(tip.x + a, tip.y - rise))
                            .line_to(tip)
                            .line_to(Point::new(tip.x + a, tip.y + rise));
                    }
                    _ => {
                        let y = b.bottom() - lw / 2.0;
                        path.move_to(Point::new(c.left(), y))
                            .line_to(Point::new(c.right(), y));
                    }
                }
                ops.push(DrawOp::Stroke {
                    path,
                    stroke: border,
                });
            }
        }
        ops
    }
}

/// One line of text centred on `center`.
fn centred_text(ctx: &ShapeContext<'_>, text: &str, center: Point) -> Vec<DrawOp> {
    let style = ctx.style.font.clone();
    let m = ctx.fonts.line_metrics(&style);
    let w = ctx.fonts.measure(text, &style);
    vec![DrawOp::Text {
        origin: Point::new(
            (center.x - w / 2.0).round(),
            (center.y - m.height / 2.0).round() + m.ascent,
        ),
        text: text.to_owned(),
        style,
        color: ctx.style.text,
    }]
}

impl NativeShape for IconShape {
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let b = self.figure_box(el, rect);
        let mut ops = self.figure_ops(ctx, b);
        if matches!(self.figure, IconFigure::Dot | IconFigure::Square) && el.name.is_empty() {
            return ops;
        }
        let lines = label_lines(ctx, el, self.figure.named_classifier());
        if self.figure == IconFigure::Diamond && ctx.profile.id == ProfileId::Standard {
            // Enterprise Architect 17.2 centres the name above the diamond,
            // its last baseline 4 px above the top corner.
            let h = lines_height(ctx.fonts, &lines);
            let w = lines_width(ctx.fonts, &lines);
            let m = ctx.fonts.line_metrics(&ctx.style.font);
            let top = b.top() - DECISION_LABEL_RAISE - m.ascent - (h - m.height);
            ops.extend(super::stored_label(
                el,
                layout_lines(ctx.fonts, &lines, (b.center().x - w / 2.0).floor(), w, top).0,
            ));
        } else if self.figure == IconFigure::Diamond && el.stereotypes.is_empty() {
            // FR-VIS-155: upper right of the diamond.
            let h = lines_height(ctx.fonts, &lines);
            let left = b.right() + DECISION_LABEL_GAP;
            let w = lines_width(ctx.fonts, &lines);
            let top = (b.center().y - h).round();
            let lines: Vec<TextLine> = lines
                .into_iter()
                .map(|mut l| {
                    l.align = Align::Left;
                    l
                })
                .collect();
            ops.extend(super::stored_label(
                el,
                layout_lines(ctx.fonts, &lines, left, w, top).0,
            ));
        } else {
            ops.extend(super::stored_label(el, label_under(ctx, &lines, b)));
        }
        ops
    }

    fn content_size(&self, _ctx: &ShapeContext<'_>, _el: &ElementContent) -> Size {
        Size::new(6.0, 6.0)
    }

    fn outline(&self, _ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        let b = self.figure_box(el, rect);
        match self.figure {
            IconFigure::Diamond => {
                let c = b.center();
                Outline::Polygon(vec![
                    Point::new(c.x, b.top()),
                    Point::new(b.right(), c.y),
                    Point::new(c.x, b.bottom()),
                    Point::new(b.left(), c.y),
                ])
            }
            IconFigure::Bar | IconFigure::Hourglass | IconFigure::Cross | IconFigure::Square => {
                Outline::Rect(b)
            }
            IconFigure::Boundary | IconFigure::Control | IconFigure::Entity => {
                Outline::Ellipse(self.round(b))
            }
            _ => Outline::Ellipse(b),
        }
    }
}
