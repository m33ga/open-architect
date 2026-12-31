//! Rectangle notation with compartments: Class, Interface, Enumeration,
//! Data Type, Primitive Type, Signal, Object, Component, Node, Artifact and
//! Requirement (FR-VIS-115 to FR-VIS-140, FR-VIS-159, FR-VIS-160).

use oa_geom::{Outline, Path, Point, Rect, Size};

use super::type_icons::{artifact_icon, server_icon};
use super::{
    Align, NativeShape, ShapeContext, TextLine, border_rect, display_name, layout_lines,
    lines_height, lines_width, stereotype_text, wrapped,
};
use crate::{Compartment, CompartmentKind, DrawOp, ElementContent, ElementKind, Paint, Stroke};

/// Padding above the first and below the last line of a feature
/// compartment (FR-VIS-138).
pub(crate) const COMPARTMENT_PADDING: f64 = 4.0;
/// Left offset of the visibility symbol (FR-VIS-124): Enterprise
/// Architect 17.2 starts its ink 5 px inside the border at 100 percent.
pub(crate) const SYMBOL_X: f64 = 5.0;
/// Left offset of feature text after a visibility column (FR-VIS-124).
pub(crate) const FEATURE_X: f64 = 22.0;
/// Width of the visibility column of an element with a font of its own,
/// in average lowercase advances of that font (FR-VIS-124). Enterprise
/// Architect 17.2 widens the column with the element font in a way that
/// is not the extent of any short fixed string; this fits its 72 measured
/// columns (nine faces, 8 to 20 pt) to 2.7 px on average and every
/// Calibri size to 2 px (`vis-measurements.md`, "Feature column with an
/// element font").
const OWN_FONT_COLUMN: f64 = 3.8;
/// The letters [`OWN_FONT_COLUMN`] averages.
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
/// Left offset of compartment lines without a visibility column.
pub(crate) const PLAIN_X: f64 = 6.0;
/// Left offset of a stereotype heading in a feature compartment
/// (FR-VIS-127): 12 px in Enterprise Architect 17.2 at 100 percent.
pub(crate) const GROUP_X: f64 = 12.0;
/// Extra space above a stereotype heading (FR-VIS-127): Enterprise
/// Architect 17.2 puts its baseline 17 px below the previous one, 4 px
/// more than the 13 px line pitch.
pub(crate) const GROUP_GAP: f64 = 4.0;
/// Space above the name of a Lifeline head.
const LIFELINE_NAME_TOP: f64 = 3.0;
/// Horizontal padding of the name compartment text: `exampleobjectdiagram.png`
/// keeps the 90 px bold "ws101 :Computer" on one line in a 100 px Object.
pub(crate) const NAME_HPAD: f64 = 4.0;
/// Depth of the Node 3D effect (FR-VIS-160, provisional).
pub(crate) const NODE_DEPTH: f64 = 8.0;
/// The room a Component or Artifact keeps for its corner icon beside the
/// name, measured on Enterprise Architect 17.2 at 100 percent: the name
/// is centred 10.5 px left of the middle and wraps within the width less
/// twice this room.
const ICON_NAME_ROOM: f64 = 21.0;
/// Inset of corner icons (Table VIS-T4).
pub(crate) const ICON_INSET: f64 = 5.0;
/// Where the Artifact document starts: 18 px before the right edge, 7 px
/// below the top (Enterprise Architect 17.2 at 100 percent).
const ARTIFACT_ICON_RIGHT: f64 = 18.0;
const ARTIFACT_ICON_TOP: f64 = 7.0;
/// Where the «server» Node icon starts: 26 px before the right edge,
/// 15 px below the top (7 px below the front face's top).
const SERVER_ICON_RIGHT: f64 = 26.0;
const SERVER_ICON_TOP: f64 = 15.0;
/// The Node stereotype Enterprise Architect shows as an icon.
const SERVER: &str = "server";

/// A corner icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    None,
    /// Rectangle with two small bars on its left edge (FR-VIS-159).
    Component,
    /// Dog-eared document (Table VIS-T4).
    Artifact,
    /// Small ellipse of a Use Case in rectangle notation
    /// (`usecaserectanglenotation.png`).
    UseCase,
}

impl Icon {
    const fn size(self) -> Size {
        match self {
            Self::None => Size::ZERO,
            Self::Component => Size::new(13.0, 15.0),
            Self::Artifact => Size::new(12.0, 14.0),
            Self::UseCase => Size::new(18.0, 10.0),
        }
    }
}

/// Horizontal overhang of the template parameter box beyond the right
/// edge, and its overlap below the top edge (FR-VIS-171).
const TEMPLATE_OVERHANG: f64 = 10.0;
/// Dash of the template parameter box.
const TEMPLATE_DASH: [f64; 2] = [3.0, 2.0];

/// The dashed template parameter box over the top right corner
/// (FR-VIS-171, UML 2.5.1 figure 9.2).
fn template_box(ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
    if el.template_parameters.is_empty() {
        return Vec::new();
    }
    let style = ctx.style.font.clone();
    let lh = ctx.line_height();
    let w = el
        .template_parameters
        .iter()
        .map(|t| ctx.measure(t, &style))
        .fold(0.0, f64::max)
        + 2.0 * PLAIN_X;
    #[expect(clippy::cast_precision_loss, reason = "few parameters")]
    let h = lh * el.template_parameters.len() as f64 + 4.0;
    let b = Rect::new(
        (rect.right() + TEMPLATE_OVERHANG - w).round(),
        (rect.top() + TEMPLATE_OVERHANG - h).round(),
        w.ceil(),
        h.ceil(),
    );
    let mut fill = Path::new();
    fill.rect(b);
    let mut ops = vec![DrawOp::Fill {
        path: fill,
        paint: Paint::Solid(ctx.style.paper),
    }];
    let mut border = Path::new();
    border.rect(border_rect(b, 1.0));
    ops.push(DrawOp::Stroke {
        path: border,
        stroke: Stroke::solid(ctx.style.line, 1.0).dashed(&TEMPLATE_DASH),
    });
    let lines: Vec<TextLine> = el
        .template_parameters
        .iter()
        .map(|t| TextLine::new(t.clone(), style.clone(), ctx.style.text, Align::Left))
        .collect();
    ops.extend(layout_lines(ctx.fonts, &lines, b.left() + PLAIN_X, w, b.top() + 2.0).0);
    ops
}

/// The rectangle notation shape.
#[derive(Debug)]
pub(crate) struct ClassifierShape {
    /// Keyword shown above the name, for example `interface`.
    pub(crate) keyword: Option<&'static str>,
    /// Corner icon.
    pub(crate) icon: Icon,
    /// Draw the Node 3D box.
    pub(crate) node: bool,
    /// Keep the name at the top even without compartments (Node, Object).
    pub(crate) name_top: bool,
}

/// Lines of a laid out compartment.
struct CompartmentLayout {
    kind: CompartmentKind,
    heading: Option<TextLine>,
    items: Vec<ItemLine>,
    height: f64,
}

struct ItemLine {
    symbol: Option<&'static str>,
    line: TextLine,
    /// A stereotype heading, drawn at [`GROUP_X`] below [`GROUP_GAP`].
    group: bool,
}

impl ClassifierShape {
    /// Padding above and below the name compartment text (FR-VIS-139).
    /// Enterprise Architect moves the text up when a stereotype or keyword
    /// line stands above the name.
    fn name_paddings(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> (f64, f64) {
        let above_name = self.stereotype_line(ctx, el).is_some()
            || el.keyword.is_some()
            || self.keyword.is_some();
        match ctx.profile.stereotype_padding {
            Some([above, below]) if above_name => (above, below),
            _ => (ctx.profile.name_padding, ctx.profile.name_padding_below),
        }
    }

    /// Whether a Node shows the «server» icon in its corner in place of
    /// the keyword, as Enterprise Architect 17.2 does.
    fn server_icon(node: bool, el: &ElementContent) -> bool {
        node && el.kind == ElementKind::Node
            && el
                .stereotypes
                .iter()
                .any(|s| s.eq_ignore_ascii_case(SERVER))
    }

    /// The stereotype line over the name, without a stereotype drawn as
    /// an icon.
    fn stereotype_line(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Option<String> {
        if !Self::server_icon(self.node, el) {
            return stereotype_text(ctx, el);
        }
        let rest: Vec<&str> = el
            .stereotypes
            .iter()
            .map(String::as_str)
            .filter(|s| !s.eq_ignore_ascii_case(SERVER))
            .collect();
        (ctx.options.show_stereotypes && !rest.is_empty())
            .then(|| ctx.options.guillemet(&rest.join(",")))
    }

    fn name_lines(&self, ctx: &ShapeContext<'_>, el: &ElementContent, width: f64) -> Vec<TextLine> {
        let regular = ctx.style.font.clone();
        let mut lines = Vec::new();
        if let Some(st) = self.stereotype_line(ctx, el) {
            lines.extend(wrapped(
                ctx.fonts,
                &st,
                &regular,
                ctx.style.text,
                Align::Center,
                width,
            ));
        }
        if let Some(keyword) = el.keyword.as_deref().or(self.keyword) {
            lines.push(TextLine::new(
                ctx.options.guillemet(keyword),
                regular.clone(),
                ctx.style.text,
                Align::Center,
            ));
        }
        let name = display_name(ctx, el);
        lines.extend(wrapped(
            ctx.fonts,
            &name,
            &ctx.name_style(el),
            ctx.style.text,
            Align::Center,
            width,
        ));
        if ctx.options.highlight_abstract && el.is_abstract {
            lines.push(TextLine::new(
                "{abstract}",
                regular,
                ctx.style.text,
                Align::Right,
            ));
        }
        lines
    }

    /// The compartments to draw, after visibility options (FR-VIS-122).
    /// Compartments without lines are not drawn: Enterprise Architect
    /// draws no empty Attributes or Operations compartment (FR-VIS-121).
    fn visible_compartments(ctx: &ShapeContext<'_>, el: &ElementContent) -> Vec<Compartment> {
        let show_attrs = el.show_attributes.unwrap_or(ctx.options.show_attributes);
        let show_ops = el.show_operations.unwrap_or(ctx.options.show_operations);
        let mut list = el.compartments.clone();
        list.retain(|c| {
            let shown = match c.kind {
                // Enterprise Architect stores literals as attributes and
                // hides them with the attributes.
                CompartmentKind::Attributes | CompartmentKind::Literals => show_attrs,
                CompartmentKind::Operations => show_ops,
                _ => true,
            };
            shown && (!c.items.is_empty() || c.heading_text().is_some())
        });
        list
    }

    fn layout_compartment(
        ctx: &ShapeContext<'_>,
        c: &Compartment,
        width: f64,
    ) -> CompartmentLayout {
        let regular = ctx.style.font.clone();
        let color = match c.kind {
            // Run state values are attribute values and share their colour
            // (`exampleofadeploymentdiagram.png`: dark red).
            CompartmentKind::Attributes | CompartmentKind::Literals | CompartmentKind::RunState => {
                ctx.style.attributes
            }
            CompartmentKind::Operations => ctx.style.methods,
            CompartmentKind::Notes => ctx.style.notes,
            _ => ctx.style.label_text,
        };
        let heading = c.heading_text().map(|h| {
            TextLine::new(
                h,
                regular.clone().with_italic(true),
                ctx.style.label_text,
                Align::Center,
            )
        });
        let mut items = Vec::new();
        if c.kind == CompartmentKind::Notes {
            let style = regular.clone().with_italic(ctx.options.italic_notes);
            for item in &c.items {
                for line in wrapped(
                    ctx.fonts,
                    &item.text,
                    &style,
                    color,
                    Align::Left,
                    width - 2.0 * PLAIN_X,
                ) {
                    items.push(ItemLine {
                        symbol: None,
                        line,
                        group: false,
                    });
                }
            }
        } else {
            for item in &c.items {
                let text = if c.kind == CompartmentKind::Constraints && !item.text.starts_with('{')
                {
                    format!("{{{}}}", item.text)
                } else {
                    item.text.clone()
                };
                // The element's own font may already be italic or
                // underlined (FR-VIS-015).
                let style = regular
                    .clone()
                    .with_underline(regular.underline || item.is_static)
                    .with_italic(regular.italic || item.is_abstract);
                items.push(ItemLine {
                    symbol: item.visibility.map(crate::Visibility::symbol),
                    line: TextLine::new(text, style, color, Align::Left),
                    group: item.is_group,
                });
            }
        }
        let lh = ctx.line_height();
        let content = heading.as_ref().map_or(0.0, |_| lh)
            + items
                .iter()
                .map(|i| {
                    ctx.fonts.line_metrics(&i.line.style).height
                        + if i.group { GROUP_GAP } else { 0.0 }
                })
                .sum::<f64>();
        let height = content + 2.0 * COMPARTMENT_PADDING;
        CompartmentLayout {
            kind: c.kind,
            heading,
            items,
            height,
        }
    }

    fn item_x(ctx: &ShapeContext<'_>, c: &CompartmentLayout) -> f64 {
        // Run state values and enumeration literals keep the feature
        // column free (`exampleofadeploymentdiagram.png`: 23 px in;
        // Enterprise Architect 17.2 starts a literal 22 px in).
        if matches!(
            c.kind,
            CompartmentKind::RunState | CompartmentKind::Literals
        ) || c.items.iter().any(|i| i.symbol.is_some())
        {
            if ctx.style.own_font {
                let average = ctx.measure(LOWERCASE, &ctx.style.font) / 26.0;
                SYMBOL_X + (OWN_FONT_COLUMN * average).round()
            } else {
                FEATURE_X
            }
        } else {
            PLAIN_X
        }
    }

    /// The body rectangle (the front face of a Node).
    /// Where a Node's front face is filled and outlined: its right and
    /// bottom lines are the edges of the depth faces, a pixel further out
    /// than a plain box's (Enterprise Architect 17.2: the right line of a
    /// Node stored 160 px wide 152 px from its left, the bottom line at its
    /// stored bottom). Text keeps to `body`.
    fn frame(&self, body: Rect) -> Rect {
        if self.node {
            Rect::new(
                body.left(),
                body.top(),
                body.width() + 1.0,
                body.height() + 1.0,
            )
        } else {
            body
        }
    }

    fn body(&self, rect: Rect) -> Rect {
        if self.node {
            Rect::new(
                rect.left(),
                rect.top() + NODE_DEPTH,
                rect.width() - NODE_DEPTH,
                rect.height() - NODE_DEPTH,
            )
        } else {
            rect
        }
    }

    fn outline_path(&self, ctx: &ShapeContext<'_>, rect: Rect) -> Path {
        let mut p = Path::new();
        if self.node {
            let d = NODE_DEPTH;
            p.polygon(&[
                Point::new(rect.left(), rect.top() + d),
                Point::new(rect.left() + d, rect.top()),
                Point::new(rect.right(), rect.top()),
                Point::new(rect.right(), rect.bottom() - d),
                Point::new(rect.right() - d, rect.bottom()),
                Point::new(rect.left(), rect.bottom()),
            ]);
        } else {
            p.rounded_rect(rect, ctx.style.corner_radius);
        }
        p
    }
}

impl NativeShape for ClassifierShape {
    #[expect(clippy::too_many_lines, reason = "one linear drawing sequence")]
    fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let outline = self.outline_path(ctx, rect);
        if let Some(shadow) = ctx.shadow(&outline) {
            ops.push(shadow);
        }
        let body = self.body(rect);
        let lw = ctx.style.line_width;
        let border = ctx.style.border();
        let frame = self.frame(body);
        let mut body_path = Path::new();
        body_path.rounded_rect(frame, ctx.style.corner_radius);
        ops.push(DrawOp::Fill {
            path: body_path,
            paint: ctx.style.fill_paint(body),
        });
        if self.node {
            node_faces(ctx, rect, &mut ops);
        }
        let mut border_path = Path::new();
        border_path.rounded_rect(border_rect(frame, lw), ctx.style.corner_radius);
        ops.push(DrawOp::PushClip({
            let mut clip = Path::new();
            clip.rounded_rect(frame, ctx.style.corner_radius);
            clip
        }));
        // Name compartment.
        let (text_left, text_width) = if matches!(self.icon, Icon::Component | Icon::Artifact) {
            (
                body.left() + ICON_NAME_ROOM / 2.0,
                body.width() - 2.0 * ICON_NAME_ROOM,
            )
        } else {
            (body.left() + NAME_HPAD, body.width() - 2.0 * NAME_HPAD)
        };
        let name_lines = self.name_lines(ctx, el, text_width);
        let compartments: Vec<CompartmentLayout> = Self::visible_compartments(ctx, el)
            .iter()
            .map(|c| Self::layout_compartment(ctx, c, body.width()))
            .collect();
        let name_h = lines_height(ctx.fonts, &name_lines);
        // A Lifeline head keeps its name 3 px below the top
        // (`exampleofasequencediagram.png`, `d-lifeline.png`).
        let (pad, below) = if el.kind == ElementKind::Lifeline {
            (LIFELINE_NAME_TOP, ctx.profile.name_padding_below)
        } else {
            self.name_paddings(ctx, el)
        };
        let name_top = if compartments.is_empty()
            && !self.name_top
            && !ctx.profile.name_at_top
            && !self.node
            && !el.composite
        {
            // Without compartments the name is centred in the body.
            (body.top() + (body.height() - name_h) / 2.0)
                .round()
                .max(body.top() + pad)
        } else {
            body.top() + pad
        };
        let (text_ops, _) = layout_lines(ctx.fonts, &name_lines, text_left, text_width, name_top);
        ops.extend(text_ops);
        // Feature compartments.
        let mut y = body.top() + pad + name_h + below;
        let divider = Stroke::solid(ctx.style.divider, lw);
        for c in &compartments {
            let line_y = y + lw / 2.0;
            let mut d = Path::new();
            d.move_to(Point::new(body.left(), line_y))
                .line_to(Point::new(body.right(), line_y));
            ops.push(DrawOp::Stroke {
                path: d,
                stroke: divider.clone(),
            });
            let mut ty = y + COMPARTMENT_PADDING;
            if let Some(h) = &c.heading {
                let (o, hh) = layout_lines(
                    ctx.fonts,
                    std::slice::from_ref(h),
                    body.left() + PLAIN_X,
                    body.width() - 2.0 * PLAIN_X,
                    ty,
                );
                ops.extend(o);
                ty += hh;
            }
            let x = body.left() + Self::item_x(ctx, c);
            for item in &c.items {
                let m = ctx.fonts.line_metrics(&item.line.style);
                if item.group {
                    ty += GROUP_GAP;
                }
                if let Some(sym) = item.symbol {
                    ops.push(DrawOp::Text {
                        origin: Point::new(body.left() + SYMBOL_X, ty + m.ascent),
                        text: sym.to_owned(),
                        style: ctx.style.font.clone(),
                        color: item.line.color,
                    });
                }
                if !item.line.text.is_empty() {
                    let x = if item.group { body.left() + GROUP_X } else { x };
                    ops.push(DrawOp::Text {
                        origin: Point::new(x, ty + m.ascent),
                        text: item.line.text.clone(),
                        style: item.line.style.clone(),
                        color: item.line.color,
                    });
                }
                ty += m.height;
            }
            y += c.height;
        }
        // A structured classifier closes its compartments, or its name
        // compartment, with a line above the Parts it shows inside
        // (Enterprise Architect 17.2).
        if el.composite
            && matches!(
                el.kind,
                ElementKind::Class | ElementKind::Component | ElementKind::Node
            )
        {
            let line_y = y + lw / 2.0;
            let mut d = Path::new();
            d.move_to(Point::new(body.left(), line_y))
                .line_to(Point::new(body.right(), line_y));
            ops.push(DrawOp::Stroke {
                path: d,
                stroke: divider.clone(),
            });
        }
        if self.icon != Icon::None {
            corner_icon(ctx, self.icon, body, &mut ops);
        }
        if Self::server_icon(self.node, el) {
            server_icon(
                Point::new(
                    (rect.right() - SERVER_ICON_RIGHT).round(),
                    (rect.top() + SERVER_ICON_TOP).round(),
                ),
                &mut ops,
            );
        }
        ops.push(DrawOp::PopClip);
        ops.push(DrawOp::Stroke {
            path: border_path,
            stroke: border,
        });
        ops.extend(template_box(ctx, el, rect));
        ops
    }

    fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let name_lines = self.name_lines(ctx, el, f64::INFINITY);
        let icon = self.icon.size();
        let icon_room = if icon.width > 0.0 {
            2.0 * (icon.width + ICON_INSET)
        } else {
            0.0
        };
        let mut width = lines_width(ctx.fonts, &name_lines) + 2.0 * NAME_HPAD + icon_room;
        let (pad, below) = self.name_paddings(ctx, el);
        let mut height = lines_height(ctx.fonts, &name_lines) + pad + below;
        for c in &Self::visible_compartments(ctx, el) {
            let layout = Self::layout_compartment(ctx, c, f64::INFINITY);
            let x = Self::item_x(ctx, &layout);
            let items_w = layout
                .items
                .iter()
                .map(|i| ctx.measure(&i.line.text, &i.line.style))
                .fold(0.0, f64::max);
            let heading_w = layout
                .heading
                .as_ref()
                .map_or(0.0, |h| ctx.measure(&h.text, &h.style) + 2.0 * PLAIN_X);
            width = width.max(x + items_w + PLAIN_X).max(heading_w);
            height += layout.height;
        }
        if self.node {
            width += NODE_DEPTH;
            height += NODE_DEPTH;
        }
        Size::new(width.ceil(), height.ceil())
    }

    fn outline(&self, ctx: &ShapeContext<'_>, _el: &ElementContent, rect: Rect) -> Outline {
        if self.node {
            let d = NODE_DEPTH;
            Outline::Polygon(vec![
                Point::new(rect.left(), rect.top() + d),
                Point::new(rect.left() + d, rect.top()),
                Point::new(rect.right(), rect.top()),
                Point::new(rect.right(), rect.bottom() - d),
                Point::new(rect.right() - d, rect.bottom()),
                Point::new(rect.left(), rect.bottom()),
            ])
        } else if ctx.style.corner_radius > 0.0 {
            Outline::RoundedRect {
                rect,
                radius: ctx.style.corner_radius,
            }
        } else {
            Outline::Rect(rect)
        }
    }
}

/// The Node top and right faces, shaded slightly darker (FR-VIS-160).
fn node_faces(ctx: &ShapeContext<'_>, rect: Rect, ops: &mut Vec<DrawOp>) {
    let d = NODE_DEPTH;
    let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    let top = [
        Point::new(l, t + d),
        Point::new(l + d, t),
        Point::new(r, t),
        Point::new(r - d, t + d),
    ];
    let right = [
        Point::new(r - d, t + d),
        Point::new(r, t),
        Point::new(r, b - d),
        Point::new(r - d, b),
    ];
    // The top face is lit, the right face shaded: the fill plus and minus
    // 35 per channel (FR-VIS-160; Enterprise Architect 17.2 draws #FFFFFF
    // and #D9CFC0 for #FCF2E3).
    let top_fill = Paint::Solid(ctx.style.fill_start.offset(35));
    let right_fill = Paint::Solid(ctx.style.fill_start.offset(-35));
    for (pts, fill) in [(&top, top_fill), (&right, right_fill)] {
        let mut p = Path::new();
        p.polygon(pts);
        ops.push(DrawOp::Fill {
            path: p.clone(),
            paint: fill,
        });
        // Offset by half a pixel so 1 px edges cover whole pixels.
        ops.push(DrawOp::Stroke {
            path: p.transform(oa_geom::Affine::translate(0.5, 0.5)),
            stroke: ctx.style.border(),
        });
    }
}

/// Draws a corner icon in the top right corner of `body`.
fn corner_icon(ctx: &ShapeContext<'_>, icon: Icon, body: Rect, ops: &mut Vec<DrawOp>) {
    let size = icon.size();
    let x = (body.right() - ICON_INSET - size.width).round();
    let y = (body.top() + ICON_INSET).round();
    let stroke = Stroke::solid(ctx.style.line, 1.0);
    let fill = Paint::Solid(ctx.style.fill_start);
    let mut rect_op = |r: Rect| {
        let mut p = Path::new();
        p.rect(r);
        ops.push(DrawOp::Fill {
            path: p,
            paint: fill.clone(),
        });
        let mut b = Path::new();
        b.rect(border_rect(r, 1.0));
        ops.push(DrawOp::Stroke {
            path: b,
            stroke: stroke.clone(),
        });
    };
    match icon {
        Icon::None => {}
        Icon::Component => {
            rect_op(Rect::new(x + 3.0, y, size.width - 3.0, size.height));
            rect_op(Rect::new(x, y + 3.0, 7.0, 3.0));
            rect_op(Rect::new(x, y + 9.0, 7.0, 3.0));
        }
        Icon::Artifact => {
            // Enterprise Architect 17.2's document, 6 px in from the right
            // and 7 px down.
            artifact_icon(
                Point::new(
                    (body.right() - ARTIFACT_ICON_RIGHT).round(),
                    (body.top() + ARTIFACT_ICON_TOP).round(),
                ),
                ops,
            );
        }
        Icon::UseCase => {
            let r = Rect::new(x + 0.5, y + 0.5, size.width - 1.0, size.height - 1.0);
            let mut p = Path::new();
            p.ellipse(r);
            ops.push(DrawOp::Fill {
                path: p.clone(),
                paint: fill,
            });
            ops.push(DrawOp::Stroke { path: p, stroke });
        }
    }
}
