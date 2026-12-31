//! Native shapes (D-07) and the style resolution they share.

mod activity;
mod classifier;
mod figures;
mod icons;
mod interaction;
mod package;
mod plain;
mod state;
mod structure;
mod timing;
mod type_icons;

use oa_geom::{Outline, Path, Point, Rect, Size};
use oa_text::{FontDb, TextStyle};
use serde::{Deserialize, Serialize};

pub(crate) use activity::{
    ActionShape, ActivityRegionShape, ExpansionNodeShape, PartitionShape, PentagonShape,
};
pub(crate) use classifier::{ClassifierShape, Icon};
pub(crate) use figures::{ActorShape, InterfaceCircleShape, UseCaseShape};
pub(crate) use icons::{IconFigure, IconShape};
pub(crate) use interaction::{ContinuationShape, FrameShape, OwnerFrameShape};
pub(crate) use package::PackageShape;
pub(crate) use plain::{BoundaryShape, NoteShape, TextShape};
pub(crate) use state::StateShape;
pub use structure::stem_point;
pub(crate) use structure::{BorderSquareShape, CollaborationShape, ExposedInterfaceShape};
pub(crate) use timing::TimelineShape;
pub use timing::{timeline_point, timeline_receive_time};

use crate::{
    Color, DrawOp, ElementContent, ElementFamily, ElementKind, Gradient, GradientDirection,
    GradientEnd, GradientStop, Paint, ProfileId, Shadow, ShapeOptions, Stroke, VisualProfile,
};

/// Per object appearance overrides: local style or Default Appearance
/// (FR-VIS-274, FR-VIS-275).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// Fill colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<Color>,
    /// Border or line colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Color>,
    /// Name text colour (FR-VIS-082: only the name).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Color>,
    /// Border or line width, 1 to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_width: Option<f64>,
    /// Font family (FR-VIS-015).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    /// Font size in points (FR-VIS-015).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size_pt: Option<f64>,
    /// Bold names, `Some(false)` to draw them regular (FR-VIS-015).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_bold: Option<bool>,
    /// Italic text (FR-VIS-015).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_italic: Option<bool>,
    /// Underlined text (FR-VIS-015).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_underline: Option<bool>,
}

/// The resolved appearance of one element.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementStyle {
    /// Fill at the gradient start.
    pub fill_start: Color,
    /// Fill at the gradient end.
    pub fill_end: Color,
    /// Gradient, `None` for a solid fill.
    pub gradient: Option<Gradient>,
    /// Border colour.
    pub line: Color,
    /// Border width.
    pub line_width: f64,
    /// Compartment divider colour.
    pub divider: Color,
    /// Name text colour.
    pub text: Color,
    /// Other label text colour.
    pub label_text: Color,
    /// Attribute text colour.
    pub attributes: Color,
    /// Operation text colour.
    pub methods: Color,
    /// Notes text colour.
    pub notes: Color,
    /// Shadow, if drawn.
    pub shadow: Option<Shadow>,
    /// Regular text style of the element.
    pub font: TextStyle,
    /// Whether names may be bold: `false` when the element's own font
    /// says regular (FR-VIS-015).
    pub bold_names: bool,
    /// Whether the element has a font face of its own (FR-VIS-015), which
    /// widens the visibility column of its features (FR-VIS-124).
    pub own_font: bool,
    /// Corner radius of rectangular outlines.
    pub corner_radius: f64,
    /// Paper colour behind the element.
    pub paper: Color,
}

impl ElementStyle {
    /// Resolves the style of an element of `kind` from the profile, the
    /// diagram options and the overrides. `embedded` elements (children drawn
    /// inside another element) get no gradient and no shadow (FR-VIS-062,
    /// FR-VIS-071).
    pub fn resolve(
        profile: &VisualProfile,
        kind: ElementKind,
        options: &ShapeOptions,
        overrides: &Appearance,
        embedded: bool,
    ) -> Self {
        let family = kind.family();
        let note_like = family == ElementFamily::Note;
        let fill = profile.family_fill(family);
        let (mut start, mut end) = if note_like {
            (
                profile.note_fill,
                profile.note_fill_end.unwrap_or(profile.note_fill),
            )
        } else if family == ElementFamily::Boundary {
            (Color::WHITE, Color::WHITE)
        } else {
            (fill.start, fill.end)
        };
        let mut gradient = if note_like {
            profile.note_fill_end.map(|_| Gradient {
                direction: GradientDirection::Horizontal,
                flat: 0.0,
                end: GradientEnd::Scale(0.91),
            })
        } else if family == ElementFamily::Boundary {
            None
        } else {
            profile.gradient
        };
        if let Some(custom) = overrides.fill {
            start = custom;
            end = gradient.map_or(custom, |g| g.end_of(custom));
        }
        if !options.gradients || embedded {
            gradient = None;
        }
        if gradient.is_none() {
            end = start;
        }
        let line = overrides.line.unwrap_or(if note_like {
            profile.note_line
        } else {
            profile.line
        });
        let base_text = if note_like {
            profile.note_text
        } else {
            profile.text
        };
        // Frames, lanes and regions lie behind other elements and cast no
        // shadow (`d-fragment.png`, `d-forkjoinacross.png`); in
        // Enterprise Architect's look Interaction Uses cast the element
        // shadow and Combined Fragments a thin one of their own.
        let ea_frame = profile.id == ProfileId::Standard
            && matches!(
                kind,
                ElementKind::CombinedFragment | ElementKind::InteractionUse
            );
        let shadow = (options.shadows
            && !embedded
            && (profile.note_shadow || !note_like)
            && (ea_frame
                || !matches!(
                    family,
                    ElementFamily::Text | ElementFamily::Boundary | ElementFamily::Interaction
                ))
            && !matches!(kind, ElementKind::Partition | ElementKind::ActivityRegion)
            // Enterprise Architect 17.2 shades Fork and Join bars; the
            // documentation screenshots of the other profiles do not.
            && (kind != ElementKind::ForkJoin || profile.id == ProfileId::Standard))
            .then_some(profile.shadow)
            .flatten();
        let font = TextStyle::new(
            overrides
                .font_family
                .clone()
                .unwrap_or_else(|| profile.font_family.to_owned()),
            overrides.font_size_pt.unwrap_or(profile.font_size_pt),
        )
        .with_italic(overrides.font_italic == Some(true))
        .with_underline(overrides.font_underline == Some(true));
        Self {
            fill_start: start,
            fill_end: end,
            gradient,
            line,
            line_width: overrides.line_width.unwrap_or(1.0).clamp(1.0, 5.0),
            divider: overrides.line.or(profile.divider).unwrap_or(line),
            text: overrides.text.unwrap_or(base_text),
            label_text: base_text,
            attributes: profile.attributes,
            methods: profile.methods,
            notes: if note_like {
                profile.note_text
            } else {
                profile.notes
            },
            shadow,
            font,
            bold_names: overrides.font_bold != Some(false),
            own_font: overrides.font_family.is_some(),
            corner_radius: profile.corner_radius,
            paper: profile.paper,
        }
    }

    /// The fill paint for an area spanning `rect`.
    pub fn fill_paint(&self, rect: Rect) -> Paint {
        gradient_paint(self.fill_start, self.fill_end, self.gradient, rect)
    }

    /// The border stroke.
    pub fn border(&self) -> Stroke {
        Stroke::solid(self.line, self.line_width)
    }
}

/// A gradient paint across `rect` (FR-VIS-058 to FR-VIS-061, FR-VIS-063).
pub(crate) fn gradient_paint(
    start: Color,
    end: Color,
    gradient: Option<Gradient>,
    rect: Rect,
) -> Paint {
    let Some(g) = gradient else {
        return Paint::Solid(start);
    };
    if start == end {
        return Paint::Solid(start);
    }
    let (a, b) = match g.direction {
        GradientDirection::Horizontal => (
            Point::new(rect.left(), rect.top()),
            Point::new(rect.right(), rect.top()),
        ),
        GradientDirection::Vertical => (
            Point::new(rect.left(), rect.top()),
            Point::new(rect.left(), rect.bottom()),
        ),
    };
    let mut stops = vec![GradientStop {
        offset: 0.0,
        color: start,
    }];
    if g.flat > 0.0 {
        stops.push(GradientStop {
            offset: g.flat,
            color: start,
        });
    }
    stops.push(GradientStop {
        offset: 1.0,
        color: end,
    });
    Paint::LinearGradient {
        start: a,
        end: b,
        stops,
    }
}

/// Everything a shape needs besides the element content.
#[derive(Debug)]
pub struct ShapeContext<'a> {
    /// Font database for measurement.
    pub fonts: &'a FontDb,
    /// The active profile.
    pub profile: &'a VisualProfile,
    /// Diagram options.
    pub options: &'a ShapeOptions,
    /// The resolved element style.
    pub style: ElementStyle,
}

impl ShapeContext<'_> {
    /// The text style of element names.
    pub fn name_style(&self, el: &ElementContent) -> TextStyle {
        // Sequence heads (FR-VIS-182; Enterprise Architect 17.2 and
        // `exampleofasequencediagram.png`): rectangle heads (Lifelines and
        // Objects) and Actors are regular and not underlined; instances
        // drawn as analysis icons keep the bold name and are underlined.
        // On a communication diagram the participants are lifelines too:
        // not underlined, bold except an instance of an Actor. Node
        // instances are underlined like Objects, every wrapped line
        // (`exampleofadeploymentdiagram.png` "Web Server :Dell PowerEdge").
        let node_instance = el.classifier.is_some()
            && matches!(
                el.kind,
                ElementKind::Node | ElementKind::Device | ElementKind::ExecutionEnvironment
            );
        let ea = self.classic() || self.profile.id == ProfileId::Standard;
        let instance_actor = el.kind == ElementKind::Actor && el.classifier.is_some();
        let regular = ea
            && ((el.head
                && matches!(
                    el.kind,
                    ElementKind::Lifeline | ElementKind::Object | ElementKind::Actor
                ))
                || instance_actor
                || (self.classic() && el.kind == ElementKind::Lifeline));
        let icon = matches!(
            el.kind,
            ElementKind::AnalysisBoundary
                | ElementKind::AnalysisControl
                | ElementKind::AnalysisEntity
        );
        let underline = if el.participant {
            false
        } else if el.head {
            icon || (!ea && el.kind == ElementKind::Object)
        } else {
            el.kind == ElementKind::Object || node_instance
        };
        self.style
            .font
            .clone()
            .with_bold(self.options.bold_names && self.style.bold_names && !regular)
            .with_italic(self.style.font.italic || el.is_abstract)
            .with_underline(self.style.font.underline || underline)
    }

    /// Line pitch of the regular element font.
    pub fn line_height(&self) -> f64 {
        self.fonts.line_metrics(&self.style.font).height
    }

    /// Width of `text` in `style`.
    pub fn measure(&self, text: &str, style: &TextStyle) -> f64 {
        self.fonts.measure(text, style)
    }

    /// The shadow fill for an outline path, if the element casts one
    /// (FR-VIS-068, FR-VIS-070).
    /// The shadow of `outline`: the outline moved right and down by the
    /// shadow offset and one pixel shorter at its right and bottom ends, as
    /// Enterprise Architect fills it (FR-VIS-068).
    pub fn shadow(&self, outline: &Path) -> Option<DrawOp> {
        self.style.shadow.map(|s| {
            let moved = outline.transform(oa_geom::Affine::translate(s.offset, s.offset));
            let path = match moved.bounds() {
                Some(b) if b.width() > 1.0 && b.height() > 1.0 => {
                    let (l, t) = (b.left(), b.top());
                    moved.transform(
                        oa_geom::Affine::translate(-l, -t)
                            .then(oa_geom::Affine::scale(
                                (b.width() - 1.0) / b.width(),
                                (b.height() - 1.0) / b.height(),
                            ))
                            .then(oa_geom::Affine::translate(l, t)),
                    )
                }
                _ => moved,
            };
            DrawOp::Fill {
                path,
                paint: Paint::Solid(s.color),
            }
        })
    }

    /// `true` for the classic profile, whose geometry differs in places.
    pub fn classic(&self) -> bool {
        self.profile.id == ProfileId::Classic
    }
}

/// Applies a stored label position to the drawing of an element's outside
/// label: moved by the element's label offset, or dropped when the label
/// is hidden (FR-VIS-203).
pub(crate) fn stored_label(el: &ElementContent, ops: Vec<DrawOp>) -> Vec<DrawOp> {
    if el.label_hidden {
        return Vec::new();
    }
    let Some(o) = el.label_offset else {
        return ops;
    };
    let t = oa_geom::Affine::translate(o.x, o.y);
    ops.into_iter()
        .map(|op| match op {
            DrawOp::Text {
                origin,
                text,
                style,
                color,
            } => DrawOp::Text {
                origin: Point::new(origin.x + o.x, origin.y + o.y),
                text,
                style,
                color,
            },
            DrawOp::Fill { path, paint } => DrawOp::Fill {
                path: path.transform(t),
                paint,
            },
            DrawOp::Stroke { path, stroke } => DrawOp::Stroke {
                path: path.transform(t),
                stroke,
            },
            DrawOp::PushClip(path) => DrawOp::PushClip(path.transform(t)),
            DrawOp::PopClip => DrawOp::PopClip,
        })
        .collect()
}

/// Horizontal alignment of a text line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
}

/// A line of text to lay out.
#[derive(Debug, Clone)]
pub(crate) struct TextLine {
    pub(crate) text: String,
    pub(crate) style: TextStyle,
    pub(crate) color: Color,
    pub(crate) align: Align,
}

impl TextLine {
    pub(crate) fn new(
        text: impl Into<String>,
        style: TextStyle,
        color: Color,
        align: Align,
    ) -> Self {
        Self {
            text: text.into(),
            style,
            color,
            align,
        }
    }
}

/// Lays out lines top down inside the horizontal span `[left, left +
/// width]` starting at `top`. Returns the operations and the total height.
pub(crate) fn layout_lines(
    fonts: &FontDb,
    lines: &[TextLine],
    left: f64,
    width: f64,
    top: f64,
) -> (Vec<DrawOp>, f64) {
    let mut ops = Vec::new();
    let mut y = top;
    for line in lines {
        let metrics = fonts.line_metrics(&line.style);
        if !line.text.is_empty() {
            let w = fonts.measure(&line.text, &line.style);
            let x = match line.align {
                Align::Left => left,
                Align::Center => (left + (width - w) / 2.0).round(),
                Align::Right => left + width - w,
            };
            ops.push(DrawOp::Text {
                origin: Point::new(x, y + metrics.ascent),
                text: line.text.clone(),
                style: line.style.clone(),
                color: line.color,
            });
        }
        y += metrics.height;
    }
    (ops, y - top)
}

/// The total height of lines.
pub(crate) fn lines_height(fonts: &FontDb, lines: &[TextLine]) -> f64 {
    lines
        .iter()
        .map(|l| fonts.line_metrics(&l.style).height)
        .sum()
}

/// The widest line.
pub(crate) fn lines_width(fonts: &FontDb, lines: &[TextLine]) -> f64 {
    lines
        .iter()
        .map(|l| fonts.measure(&l.text, &l.style))
        .fold(0.0, f64::max)
}

/// Wraps `text` and turns every line into a [`TextLine`].
pub(crate) fn wrapped(
    fonts: &FontDb,
    text: &str,
    style: &TextStyle,
    color: Color,
    align: Align,
    width: f64,
) -> Vec<TextLine> {
    fonts
        .wrap(text, style, width.max(1.0))
        .into_iter()
        .map(|t| TextLine::new(t, style.clone(), color, align))
        .collect()
}

/// The rectangle a 1 px (or `width` px) border is stroked on, so that the
/// border covers whole pixels inside `rect` (FR-VIS-006).
pub(crate) fn border_rect(rect: Rect, width: f64) -> Rect {
    rect.inflate(-width / 2.0)
}

/// A native shape (D-07): draws an element and reports its content size and
/// its attachment outline.
pub trait NativeShape: Send + Sync + std::fmt::Debug {
    /// Drawing operations of the element in `rect`.
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp>;

    /// The smallest size that shows all content (FR-VIS-149).
    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size;

    /// The size the element is drawn at when stored at `stored`: the
    /// stored size, unless the notation never draws the element smaller.
    fn drawn_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent, stored: Size) -> Size {
        let _ = (ctx, el);
        stored
    }

    /// The area Enterprise Architect counts for the element's own label
    /// when it sizes a saved image, where that is not the drawn text;
    /// `None` counts the text as drawn.
    fn page_label(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Option<Rect> {
        let _ = (ctx, el, rect);
        None
    }

    /// The outline connectors attach to (FR-VIS-268).
    fn outline(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        let _ = el;
        if ctx.style.corner_radius > 0.0 {
            Outline::RoundedRect {
                rect,
                radius: ctx.style.corner_radius,
            }
        } else {
            Outline::Rect(rect)
        }
    }
}

/// Text of the stereotype line, if shown (FR-VIS-116).
pub(crate) fn stereotype_text(ctx: &ShapeContext<'_>, el: &ElementContent) -> Option<String> {
    (ctx.options.show_stereotypes && !el.stereotypes.is_empty())
        .then(|| ctx.options.guillemet(&el.stereotypes.join(",")))
}

/// Kinds that show their namespace as a `Namespace::` prefix; the others
/// show a `(from Namespace)` label (FR-VIS-142).
pub(crate) fn namespace_prefix_kind(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::Class
            | ElementKind::Interface
            | ElementKind::Enumeration
            | ElementKind::Component
            | ElementKind::Node
            | ElementKind::Artifact
    )
}

/// Gap between an element and its `(from ...)` label (FR-VIS-144).
const FROM_LABEL_GAP: f64 = 6.0;

/// The `(from Namespace)` label under an element (FR-VIS-142 to
/// FR-VIS-144): italic, centred, in the element text colour. Every element
/// with a namespace gets it, except that "Show Namespace" turns it into a
/// `Namespace::` name prefix for the kinds that take one.
pub(crate) fn from_label(
    ctx: &ShapeContext<'_>,
    el: &ElementContent,
    rect: Rect,
) -> Option<DrawOp> {
    let ns = el.namespace.as_ref()?;
    if ctx.options.show_namespace && namespace_prefix_kind(el.kind) {
        return None;
    }
    let style = ctx.style.font.clone().with_italic(true);
    let text = format!("(from {ns})");
    let w = ctx.fonts.measure(&text, &style);
    let m = ctx.fonts.line_metrics(&style);
    Some(DrawOp::Text {
        origin: Point::new(
            (rect.center().x - w / 2.0).round(),
            rect.bottom() + FROM_LABEL_GAP + m.ascent,
        ),
        text,
        style,
        color: ctx.style.text,
    })
}

/// The displayed name: namespace prefix and Object classifier
/// (FR-VIS-023, FR-VIS-142).
pub(crate) fn display_name(ctx: &ShapeContext<'_>, el: &ElementContent) -> String {
    let mut name = el.name.clone();
    if ctx.options.show_namespace
        && namespace_prefix_kind(el.kind)
        && let Some(ns) = &el.namespace
    {
        name = format!("{ns}::{name}");
    }
    // Enterprise Architect 17.2 writes `acc1: Account`, the colon on the
    // instance name.
    if let Some(classifier) = &el.classifier {
        // `:Account` without an instance name.
        name = if name.is_empty() {
            format!(":{classifier}")
        } else {
            format!("{name}: {classifier}")
        };
    }
    name
}
