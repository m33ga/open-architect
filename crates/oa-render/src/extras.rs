//! Connector and element decorations beyond line, markers and labels:
//! Interrupt Flow lightning (FR-VIS-251), line jumps (FR-VIS-237,
//! FR-VIS-238), qualifier boxes (FR-VIS-170), the Assembly ball and socket
//! (FR-VIS-163), the Association Class link (FR-VIS-168), Communication
//! Messages along links (FR-UML-221) and the stems of exposed interfaces
//! (FR-VIS-162).

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};

use oa_geom::{Outline, Path, PathEl, Point, Rect};
use oa_layout::{JUMP_RADIUS, Route, interrupt_zigzag, jump_path};
use oa_notation::{
    ConnectorKind, ConnectorTypeDef, DrawOp, ElementKind, ElementStyle, EndMarker, LinePattern,
    Paint, ShapeOptions, Side, Stroke, VisualProfile, marker_ops,
};
use oa_text::TextStyle;

use crate::build::{Placed, Renderer};
use crate::scene::{DiagramScene, SceneConnector};

/// Radius of the Assembly ball (FR-VIS-163): 14 px across with its
/// outline in Enterprise Architect 17.2 at 100 percent.
const ASSEMBLY_BALL: f64 = 6.5;
/// Radius of the Assembly socket around the ball: 21 px across.
const ASSEMBLY_SOCKET: f64 = 10.5;
/// Padding of qualifier text in its box.
const QUALIFIER_PAD: f64 = 4.0;
/// Distance of a Communication Message arrow from its link
/// (`exampleofacommunicationdiagram.png`: 14 to 17 px).
const MESSAGE_OFFSET: f64 = 15.0;
/// Spacing of further Communication Messages on the same link.
const MESSAGE_SPACING: f64 = 14.0;
/// Length of a Communication Message arrow, head included (21 to 24 px).
const MESSAGE_LENGTH: f64 = 23.0;
/// Gap between a Communication Message arrow and its label (6 to 10 px).
const MESSAGE_LABEL_GAP: f64 = 8.0;
/// Length and half width of a Communication Message arrowhead (9 x 11 px).
const MESSAGE_HEAD: (f64, f64) = (9.0, 5.5);

/// The vertices of a route, flattened when it is curved.
pub(crate) fn polyline_of(route: &Route) -> Vec<Point> {
    let curved = route
        .path
        .elements()
        .iter()
        .any(|el| matches!(el, PathEl::QuadTo(..) | PathEl::CubicTo(..)));
    if curved {
        route
            .path
            .flatten(0.25)
            .into_iter()
            .next()
            .map_or_else(|| route.points.clone(), |(points, _)| points)
    } else {
        route.points.clone()
    }
}

fn is_polyline(route: &Route) -> bool {
    route
        .path
        .elements()
        .iter()
        .all(|el| matches!(el, PathEl::MoveTo(_) | PathEl::LineTo(_)))
}

fn set_points(route: &mut Route, points: Vec<Point>) {
    let mut path = Path::new();
    path.polyline(&points);
    route.path = path;
    route.points = points;
}

/// The normal on the "top" side of a line running along `dir`: up for
/// lines closer to horizontal, left for vertical ones (Table VIS-T6).
fn top_normal(dir: Point) -> Point {
    if dir.y.abs() > dir.x.abs() {
        Point::new(-1.0, 0.0)
    } else {
        Point::new(0.0, -1.0)
    }
}

impl Renderer {
    /// Changes the route where the notation needs it and returns the
    /// decorations drawn over the line. `drawn` are the lines drawn before
    /// this connector; `class` is the outline of its Association Class.
    pub(crate) fn connector_extras(
        &self,
        scene: &DiagramScene,
        c: &SceneConnector,
        routed: &mut Route,
        profile: &VisualProfile,
        drawn: &[Vec<Point>],
        class: Option<&Outline>,
    ) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        let def = ConnectorTypeDef::of(c.kind);
        let color = c.appearance.color.unwrap_or(profile.connector);
        let width = c.appearance.width.unwrap_or(1.0).clamp(1.0, 5.0);
        let stroke = Stroke::solid(color, width);
        if c.kind == ConnectorKind::InterruptFlow && is_polyline(routed) {
            let points = interrupt_zigzag(&routed.points);
            set_points(routed, points);
        }
        for at_source in [true, false] {
            let end = if at_source {
                &c.source_end
            } else {
                &c.target_end
            };
            if !end.qualifier.is_empty() && is_polyline(routed) {
                ops.extend(self.qualifier(routed, &end.qualifier, at_source, profile, &stroke));
            }
        }
        if scene.options.line_jumps
            && def.pattern == LinePattern::Solid
            && is_polyline(routed)
            && !drawn.is_empty()
        {
            routed.path = jump_path(&routed.points, drawn, JUMP_RADIUS);
        }
        if c.kind == ConnectorKind::Assembly && is_polyline(routed) {
            ops.extend(assembly(routed, profile, &stroke));
        }
        if let Some(class) = class {
            let (mid, _) = routed.middle();
            let end = class.boundary_toward(class.center(), mid);
            let mut p = Path::new();
            p.move_to(mid).line_to(end);
            ops.push(DrawOp::Stroke {
                path: p,
                stroke: stroke.clone().dashed(&profile.dash),
            });
        }
        if !c.messages.is_empty() {
            ops.extend(self.link_messages(scene, c, routed, profile, color));
        }
        ops
    }

    /// The qualifier box at one end (FR-VIS-170): attached to the element
    /// edge where the line leaves, the line moved to its outer side.
    fn qualifier(
        &self,
        routed: &mut Route,
        text: &str,
        at_source: bool,
        profile: &VisualProfile,
        stroke: &Stroke,
    ) -> Vec<DrawOp> {
        let style = TextStyle::new(profile.font_family, profile.font_size_pt);
        let m = self.fonts().line_metrics(&style);
        let w = (self.fonts().measure(text, &style) + 2.0 * QUALIFIER_PAD).ceil();
        let h = (m.height + 2.0).ceil();
        let n = routed.points.len();
        let (attach, away) = if at_source {
            (routed.points[0], -routed.source_direction)
        } else {
            (routed.points[n - 1], -routed.target_direction)
        };
        let (b, outer) = if away.x.abs() >= away.y.abs() {
            let left = if away.x > 0.0 { attach.x } else { attach.x - w };
            let b = Rect::new(left.round(), (attach.y - h / 2.0).round(), w, h);
            let x = if away.x > 0.0 { b.right() } else { b.left() };
            (b, Point::new(x, attach.y))
        } else {
            let top = if away.y > 0.0 { attach.y } else { attach.y - h };
            let b = Rect::new((attach.x - w / 2.0).round(), top.round(), w, h);
            let y = if away.y > 0.0 { b.bottom() } else { b.top() };
            (b, Point::new(attach.x, y))
        };
        let mut points = routed.points.clone();
        if at_source {
            points[0] = outer;
        } else {
            points[n - 1] = outer;
        }
        set_points(routed, points);
        let mut fill = Path::new();
        fill.rect(b);
        let mut border = Path::new();
        border.rect(b.inflate(-0.5));
        vec![
            DrawOp::Fill {
                path: fill,
                paint: Paint::Solid(profile.paper),
            },
            DrawOp::Stroke {
                path: border,
                stroke: Stroke::solid(stroke.color, 1.0),
            },
            DrawOp::Text {
                origin: Point::new(b.left() + QUALIFIER_PAD, b.top() + 1.0 + m.ascent),
                text: text.to_owned(),
                style,
                color: profile.label_text,
            },
        ]
    }

    /// Communication Messages: short arrows parallel to the middle of the
    /// link, on its top side, each with its numbered label beside it
    /// (Table VIS-T5, FR-UML-223).
    fn link_messages(
        &self,
        scene: &DiagramScene,
        c: &SceneConnector,
        routed: &Route,
        profile: &VisualProfile,
        color: oa_notation::Color,
    ) -> Vec<DrawOp> {
        let mut ops = Vec::new();
        // Messages run parallel to the segment that carries the link's
        // middle labels, never across a bend.
        let (mid, dir) = oa_layout::middle_anchor(routed);
        // Messages sit above horizontal links and right of vertical ones.
        let horizontal = dir.y.abs() <= dir.x.abs();
        let n = if horizontal {
            // Below the line when the link's name takes the top side
            // ("3.1" under "web page" in `exampleofacommunicationdiagram.png`).
            if c.name.trim().is_empty() {
                top_normal(dir)
            } else {
                -top_normal(dir)
            }
        } else {
            Point::new(1.0, 0.0)
        };
        let style = TextStyle::new(profile.font_family, profile.font_size_pt);
        let metrics = self.fonts().line_metrics(&style);
        for (k, m) in c.messages.iter().enumerate() {
            // Messages stack away from horizontal links, 14 px apart
            // (`exampleofacommunicationdiagram.png`); beside vertical links
            // their labels would overlap, so they stack along the link a
            // line apart, and never closer than an arrow's length plus a
            // gap so that opposite arrows do not cross, centred on the
            // middle of the link [inferred].
            #[expect(clippy::cast_precision_loss, reason = "few messages")]
            let (off, along) = if horizontal {
                (MESSAGE_OFFSET + MESSAGE_SPACING * k as f64, 0.0)
            } else {
                let pitch = (metrics.height + 6.0).max(MESSAGE_LENGTH + 6.0);
                let first = (c.messages.len() - 1) as f64 / 2.0;
                (MESSAGE_OFFSET, pitch * (k as f64 - first))
            };
            let color = message_color(scene, &m.label).unwrap_or(color);
            let d = if m.reverse { -dir } else { dir };
            let labelled = !m.label.is_empty() && !scene.options.suppress_connector_labels;
            let w = if labelled {
                self.fonts().measure(&m.label, &style)
            } else {
                0.0
            };
            // On horizontal links label and arrow are centred together.
            let shift = if horizontal && labelled {
                f64::midpoint(w, MESSAGE_LABEL_GAP)
            } else {
                0.0
            };
            let centre = mid + n * off + d * shift + Point::new(0.0, along);
            let a = centre - d * (MESSAGE_LENGTH / 2.0);
            let b = centre + d * (MESSAGE_LENGTH / 2.0);
            let snap = |p: Point| Point::new(p.x.floor() + 0.5, p.y.floor() + 0.5);
            let (a, b) = (snap(a), snap(b));
            let mut p = Path::new();
            p.move_to(a).line_to(b);
            ops.push(DrawOp::Stroke {
                path: p,
                stroke: Stroke::solid(color, 1.0),
            });
            let marker = if m.synchronous {
                EndMarker::FilledArrow
            } else {
                EndMarker::OpenArrow
            };
            let mut small = profile.clone();
            (small.arrow_length, small.arrow_half_width) = MESSAGE_HEAD;
            ops.extend(marker_ops(marker, b, d, color, 1.0, &small));
            if !labelled {
                continue;
            }
            // The label reads up to the arrow's tail on horizontal links and
            // beside the arrow on vertical ones
            // (`exampleofacommunicationdiagram.png`).
            let top = centre.y - metrics.height / 2.0;
            let left = if horizontal {
                if d.x >= 0.0 {
                    a.x.min(b.x) - MESSAGE_LABEL_GAP - w
                } else {
                    a.x.max(b.x) + MESSAGE_LABEL_GAP
                }
            } else {
                centre.x + MESSAGE_LABEL_GAP
            };
            ops.push(DrawOp::Text {
                origin: Point::new(left.round(), top.round() + metrics.ascent),
                text: m.label.clone(),
                style: style.clone(),
                color: message_color(scene, &m.label).unwrap_or(profile.label_text),
            });
        }
        ops
    }
}

/// The group colour of a Communication Message whose label starts with its
/// number, when message colouring is on (`exampleofacommunicationdiagram.png`:
/// groups 1, 2 and 3 purple, dark red and green, arrow and label alike).
fn message_color(scene: &DiagramScene, label: &str) -> Option<oa_notation::Color> {
    let colors = &scene.options.message_colors;
    let digits: String = label.chars().take_while(char::is_ascii_digit).collect();
    let group: usize = digits.parse().ok().filter(|g| *g > 0)?;
    colors.get((group - 1) % colors.len().max(1)).copied()
}

/// Stems joining exposed interfaces to their owners (FR-VIS-162): a
/// line from the owner's edge to the ball or socket, added below the
/// element's own drawing.
pub(crate) fn draw_owner_stems(
    scene: &DiagramScene,
    profile: &VisualProfile,
    options: &ShapeOptions,
    placed: &HashMap<String, Placed>,
    groups: &mut [(String, Vec<DrawOp>)],
) {
    for el in &scene.elements {
        if !matches!(
            el.content.kind,
            ElementKind::ProvidedInterface | ElementKind::RequiredInterface
        ) {
            continue;
        }
        let (Some(owner), Some(me)) = (
            el.owner.as_ref().and_then(|o| placed.get(o)),
            placed.get(&el.id),
        ) else {
            continue;
        };
        let o = owner.outline.bounds();
        let disc = me.outline.bounds();
        let c = disc.center();
        let side = el.content.side.unwrap_or_else(|| side_of(o, c));
        let (ox, oy) = side.outward();
        let r = disc.width().min(disc.height()) / 2.0;
        let near = Point::new(c.x - ox * r, c.y - oy * r);
        let edge = match side {
            Side::Left => Point::new(o.left(), c.y),
            Side::Right => Point::new(o.right(), c.y),
            Side::Top => Point::new(c.x, o.top()),
            Side::Bottom => Point::new(c.x, o.bottom()),
        };
        if edge.distance_to(near) < 0.5 {
            continue;
        }
        let style = ElementStyle::resolve(
            profile,
            el.content.kind,
            options,
            &el.appearance,
            el.embedded,
        );
        let snap = |p: Point| Point::new(p.x.floor() + 0.5, p.y.floor() + 0.5);
        let mut p = Path::new();
        p.move_to(snap(edge)).line_to(snap(near));
        if let Some((_, ops)) = groups.iter_mut().find(|(id, _)| *id == el.id) {
            ops.insert(
                0,
                DrawOp::Stroke {
                    path: p,
                    stroke: style.border(),
                },
            );
        }
    }
}

/// The side of `owner` that `point` lies beyond.
fn side_of(owner: Rect, point: Point) -> Side {
    let c = owner.center();
    let (dx, dy) = (
        (point.x - c.x) / owner.width().max(1.0),
        (point.y - c.y) / owner.height().max(1.0),
    );
    if dx.abs() >= dy.abs() {
        if dx >= 0.0 { Side::Right } else { Side::Left }
    } else if dy >= 0.0 {
        Side::Bottom
    } else {
        Side::Top
    }
}

/// The Assembly ball and socket at the middle of the line's middle segment
/// as Enterprise Architect 17.2 places them (FR-VIS-163, `d-assembly.png`;
/// of an even number of segments the later one): the line from the source
/// (the required end) stops at the socket, the line to the target (the
/// provided end) starts at the ball, filled flat with the element fill.
fn assembly(routed: &mut Route, profile: &VisualProfile, stroke: &Stroke) -> Vec<DrawOp> {
    let pts = routed.points.clone();
    let i = (pts.len() - 1) / 2;
    let (a, b) = (pts[i], pts[i + 1]);
    let d = (b - a).normalize();
    // Enterprise Architect centres the symbol on a pixel corner, half a
    // pixel before the middle of a line drawn through pixel centres.
    let mid = a.midpoint(b);
    let m = Point::new(mid.x.floor(), mid.y.floor());
    let mut path = Path::new();
    let mut first = pts[..=i].to_vec();
    first.push(m - d * ASSEMBLY_SOCKET);
    path.polyline(&first);
    let mut second = vec![m + d * ASSEMBLY_BALL];
    second.extend_from_slice(&pts[i + 1..]);
    path.polyline(&second);
    routed.path = path;
    let mut ball = Path::new();
    ball.ellipse(Rect::new(
        m.x - ASSEMBLY_BALL,
        m.y - ASSEMBLY_BALL,
        2.0 * ASSEMBLY_BALL,
        2.0 * ASSEMBLY_BALL,
    ));
    let back = (-d.y).atan2(-d.x);
    let mut socket = Path::new();
    socket.arc(m, ASSEMBLY_SOCKET, ASSEMBLY_SOCKET, back - FRAC_PI_2, PI);
    vec![
        DrawOp::Fill {
            path: ball.clone(),
            paint: Paint::Solid(profile.element_fill),
        },
        DrawOp::Stroke {
            path: ball,
            stroke: stroke.clone(),
        },
        DrawOp::Stroke {
            path: socket,
            stroke: stroke.clone(),
        },
    ]
}
