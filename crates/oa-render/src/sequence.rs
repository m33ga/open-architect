//! Sequence diagrams: lifeline stems, activation bars, destruction marks
//! and Messages (FR-VIS-178 to FR-VIS-182, FR-VIS-241, FR-VIS-248,
//! FR-VIS-266). The geometry comes from `oa_layout::layout_sequence`.

use std::collections::HashMap;

use oa_geom::{Path, Point, Rect};
use oa_layout::{
    MessageEnd, MessageSort, SequenceLayout, SequenceLifeline, SequenceMessage, SequenceOptions,
    layout_sequence,
};
use oa_notation::{
    DrawOp, ElementStyle, EndMarker, ShapeOptions, Stroke, VisualProfile, marker_ops,
};
use oa_text::{FontDb, TextStyle};

use crate::build::{Placed, RenderError, Renderer};
use crate::layout::{ConnectorPath, SceneLayout};
use crate::scene::{DiagramScene, SceneElement};

/// Lifeline dash: 7 px on, 4 px off, starting half a pixel below the head
/// (FR-VIS-248; Enterprise Architect 17.2 at 100 percent).
pub(crate) const STEM_DASH: [f64; 2] = [7.0, 4.0];
/// Half size of the destruction cross (`exampleofasequencediagram.png`:
/// 11 x 10 px).
const DESTROY_HALF: f64 = 5.0;
/// Gap between a Message line and the bottom of its label's line box: the
/// labels of `exampleofasequencediagram.png` sit right on the line.
const LABEL_GAP: f64 = 0.0;
/// Distance of a self message label from the bar it leaves ("check" in
/// `exampleofasequencediagram.png`).
const SELF_LABEL_X: f64 = 3.0;
/// Gap between an icon head's label and the stem.
const STEM_GAP: f64 = 2.0;
/// Length of a Message arrowhead.
const MESSAGE_ARROW_LENGTH: f64 = 11.0;
/// Half width of a Message arrowhead.
const MESSAGE_ARROW_HALF_WIDTH: f64 = 4.5;
/// Offset of a timing diagram message label's baseline from the middle of
/// its line; the label is centred on the middle across.
const TIMING_LABEL_BASELINE: f64 = -1.0;
/// Room of the white box behind a timing diagram message label either
/// side of the text.
const TIMING_LABEL_PAD: f64 = 2.0;

/// The rectangle a lifeline's notation is drawn in: the head at the top of
/// its bounds (FR-VIS-178); other elements use their bounds.
pub(crate) fn head_rect(el: &SceneElement, rect: Rect) -> Rect {
    match el.lifeline {
        Some(l) => Rect::new(
            rect.left(),
            rect.top(),
            rect.width(),
            l.head_height.min(rect.height()).max(1.0),
        ),
        None => rect,
    }
}

/// The bottom of the lowest lifeline of a sequence diagram: Enterprise
/// Architect draws every stem down to it, whatever each lifeline's own
/// stored height (`docs/research/sequence-storage.md`, section 4).
pub(crate) fn lowest_lifeline_bottom(scene: &DiagramScene) -> Option<f64> {
    scene
        .elements
        .iter()
        .filter_map(|el| {
            let l = el.lifeline?;
            Some(el.y + el.height.unwrap_or(l.head_height).max(l.head_height))
        })
        .reduce(f64::max)
}

/// The lowest point the head's drawing reaches: icon heads (Actor,
/// analysis icons) carry their name below the figure, and the stem starts
/// under it.
fn ops_bottom(fonts: &FontDb, ops: &[DrawOp]) -> Option<f64> {
    ops.iter()
        .filter_map(|op| match op {
            DrawOp::Text { origin, style, .. } => {
                let m = fonts.line_metrics(style);
                Some(origin.y - m.ascent + m.height)
            }
            DrawOp::Stroke { path, .. } => path.bounds().map(|b| b.bottom()),
            _ => None,
        })
        .reduce(f64::max)
}

/// A lifeline found in the scene.
struct Line {
    id: String,
    group: usize,
    stem: SequenceLifeline,
    style: ElementStyle,
}

/// A sequence Message as the editor picks it: a line along its route.
fn message_path(id: &str, m: &crate::scene::SceneMessage, route: Vec<Point>) -> ConnectorPath {
    ConnectorPath {
        id: id.to_owned(),
        source: m.source.clone(),
        target: m.target.clone(),
        points: route,
        curved: false,
        waypoints: Vec::new(),
        labels: Vec::new(),
        message: true,
    }
}

impl Renderer {
    /// Draws the stems, activations and Messages of a sequence diagram:
    /// stems and bars go into each lifeline's group, every Message gets a
    /// group of its own. Message mid-points become attach points for note
    /// links (FR-VIS-191).
    pub(crate) fn draw_sequence(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        options: &ShapeOptions,
        placed: &mut HashMap<String, Placed>,
        groups: &mut Vec<(String, Vec<DrawOp>)>,
        scene_layout: &mut SceneLayout,
    ) -> Result<(), RenderError> {
        if scene.elements.iter().any(|e| e.content.timeline.is_some()) {
            self.draw_timing(scene, profile, placed, groups);
            return Ok(());
        }
        let lines = self.lifelines(scene, profile, options, placed, groups);
        if lines.is_empty() && scene.messages.is_empty() {
            return Ok(());
        }
        let index: HashMap<&str, usize> = lines
            .iter()
            .enumerate()
            .map(|(i, l)| (l.id.as_str(), i))
            .collect();
        let centre = |id: &str| -> Option<f64> {
            index
                .get(id)
                .map(|&i| lines[i].stem.center_x)
                .or_else(|| placed.get(id).map(|p| p.outline.center().x))
        };
        let mut messages = Vec::with_capacity(scene.messages.len());
        for (i, m) in scene.messages.iter().enumerate() {
            let name = if m.id.is_empty() {
                format!("message-{i}")
            } else {
                m.id.clone()
            };
            let unknown = |element: &str| RenderError::UnknownElement {
                connector: name.clone(),
                element: element.to_owned(),
            };
            let (sx, tx) = (
                centre(&m.source).ok_or_else(|| unknown(&m.source))?,
                centre(&m.target).ok_or_else(|| unknown(&m.target))?,
            );
            let end = |id: &str, toward: f64| {
                if let Some(&l) = index.get(id) {
                    return MessageEnd::Lifeline(l);
                }
                let b = placed
                    .get(id)
                    .map_or_else(Rect::default, |p| p.outline.bounds());
                MessageEnd::Point(if toward >= b.center().x {
                    b.right()
                } else {
                    b.left()
                })
            };
            messages.push(SequenceMessage {
                source: end(&m.source, tx),
                target: end(&m.target, sx),
                y: m.y,
                sort: m.sort,
                synchronous: m.synchronous,
                flags: m.flags,
            });
        }
        let seq = &scene.options.sequence;
        let layout_options = SequenceOptions {
            activation_width: seq.activation_width.clamp(0.0, 20.0),
            activations: seq.activations && seq.activation_width > 0.0,
            ..SequenceOptions::default()
        };
        let stems: Vec<SequenceLifeline> = lines.iter().map(|l| l.stem).collect();
        let layout = layout_sequence(&stems, &messages, &layout_options);
        for (i, line) in lines.iter().enumerate() {
            let ops = stem_ops(line, &layout, i, layout_options.activation_width);
            groups[line.group].1.extend(ops);
        }
        // A created lifeline's head is where its create message ends.
        for (i, m) in scene.messages.iter().enumerate() {
            let mut route = layout.routes[i].clone();
            if m.sort == MessageSort::Create
                && let Some(&l) = index.get(m.target.as_str())
                && let Some(p) = placed.get(&lines[l].id)
            {
                let b = p.outline.bounds();
                let from = route[0].x;
                if let Some(last) = route.last_mut() {
                    last.x = if from < b.center().x {
                        b.left()
                    } else {
                        b.right()
                    };
                }
            }
            let number = layout.numbers[i].clone();
            let id = if m.id.is_empty() {
                format!("message-{i}")
            } else {
                m.id.clone()
            };
            let (ops, mid) = self.message_ops(scene, profile, m, &route, &number);
            placed.insert(id.clone(), Placed::point(mid));
            // Picked and dragged like a line in the editor.
            scene_layout.connectors.push(message_path(&id, m, route));
            groups.push((id, ops));
        }
        Ok(())
    }

    /// The lifelines of the scene with their stems.
    fn lifelines(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        options: &ShapeOptions,
        placed: &HashMap<String, Placed>,
        groups: &[(String, Vec<DrawOp>)],
    ) -> Vec<Line> {
        let mut lines = Vec::new();
        let lowest = lowest_lifeline_bottom(scene);
        for el in &scene.elements {
            if el.lifeline.is_none() {
                continue;
            }
            let Some(p) = placed.get(&el.id) else {
                continue;
            };
            let Some(group) = groups.iter().position(|(id, _)| *id == el.id) else {
                continue;
            };
            let head = p.outline.bounds();
            // The stem starts below everything the head draws: the figure
            // and name of an icon head, a `(from ...)` label.
            let top = ops_bottom(self.fonts(), &groups[group].1)
                .filter(|b| *b > head.bottom() + 0.5)
                .map_or(head.bottom(), |b| b + STEM_GAP);
            let own = el.y + el.height.unwrap_or(head.height()).max(head.height());
            let bottom = lowest.map_or(own, |l| l.max(own));
            lines.push(Line {
                id: el.id.clone(),
                group,
                stem: SequenceLifeline {
                    center_x: (el.x + el.width.unwrap_or(head.width()) / 2.0).floor() + 0.5,
                    top: top.round(),
                    bottom: bottom.max(top),
                },
                style: ElementStyle::resolve(
                    profile,
                    el.content.kind,
                    options,
                    &el.appearance,
                    el.embedded,
                ),
            });
        }
        lines
    }

    /// The Messages of a timing diagram (FR-UML-242), as Enterprise
    /// Architect draws them: straight lines from the sender's line at the
    /// send time to the receiver's line at the receive time (moved to the
    /// nearest transition when it lies between two), each on the
    /// state its lifeline is in just before that time (on a Value
    /// Lifeline, on the line facing the other end), with an open arrowhead
    /// and the label on a white box at the middle.
    fn draw_timing(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        placed: &mut HashMap<String, Placed>,
        groups: &mut Vec<(String, Vec<DrawOp>)>,
    ) {
        let rect = |id: &str| placed.get(id).map(|p| p.outline.bounds());
        let point = |id: &str, time: Option<f64>, toward: Point, receive: bool| -> Option<Point> {
            let r = rect(id)?;
            let el = scene.elements.iter().find(|e| e.id == id);
            match (el.and_then(|e| e.content.timeline.as_ref()), time) {
                (Some(t), Some(time)) => {
                    let time = if receive {
                        oa_notation::timeline_receive_time(t, time)
                    } else {
                        time
                    };
                    Some(oa_notation::timeline_point(t, r, time, toward))
                }
                _ => Some(r.center()),
            }
        };
        let ends: Vec<Option<(Point, Point)>> = scene
            .messages
            .iter()
            .map(|m| {
                let (sc, tc) = (rect(&m.source)?.center(), rect(&m.target)?.center());
                Some((
                    point(&m.source, m.source_time, tc, false)?,
                    point(&m.target, m.target_time.or(m.source_time), sc, true)?,
                ))
            })
            .collect();
        for (i, (m, ends)) in scene.messages.iter().zip(ends).enumerate() {
            let Some((a, b)) = ends else {
                continue;
            };
            let id = if m.id.is_empty() {
                format!("message-{i}")
            } else {
                m.id.clone()
            };
            let width = m.appearance.width.unwrap_or(1.0).clamp(1.0, 5.0);
            let color = m.appearance.color.unwrap_or(profile.connector);
            let (a, b) = (Point::new(a.x, a.y), Point::new(b.x, b.y));
            let mut ops = Vec::new();
            let mut path = Path::new();
            path.move_to(a).line_to(b);
            let mut stroke = Stroke::solid(color, width);
            if matches!(m.sort, MessageSort::Reply) {
                stroke = stroke.dashed(&profile.dash);
            }
            ops.push(DrawOp::Stroke { path, stroke });
            let mut heads = profile.clone();
            heads.arrow_length = MESSAGE_ARROW_LENGTH;
            heads.arrow_half_width = MESSAGE_ARROW_HALF_WIDTH;
            // Timing messages have open arrowheads whatever their kind.
            ops.extend(marker_ops(
                EndMarker::OpenArrow,
                b,
                (b - a).normalize(),
                color,
                width,
                &heads,
            ));
            let mid = a.midpoint(b);
            if !m.hide_label && !scene.options.suppress_connector_labels && !m.label.is_empty() {
                let style = TextStyle::new(profile.font_family, profile.font_size_pt);
                let offset = m.label_offset.unwrap_or_default();
                let metrics = self.fonts().line_metrics(&style);
                let w = self.fonts().measure(&m.label, &style);
                let left = (mid.x - w / 2.0 + offset.x).round();
                let baseline = (mid.y + TIMING_LABEL_BASELINE + offset.y).round();
                let mut back = Path::new();
                back.rect(Rect::new(
                    left - TIMING_LABEL_PAD,
                    baseline - metrics.ascent,
                    w + 2.0 * TIMING_LABEL_PAD,
                    metrics.height,
                ));
                ops.push(DrawOp::Fill {
                    path: back,
                    paint: oa_notation::Paint::Solid(oa_notation::Color::WHITE),
                });
                ops.push(DrawOp::Text {
                    origin: Point::new(left, baseline),
                    text: m.label.clone(),
                    style,
                    color: profile.label_text,
                });
            }
            placed.insert(id.clone(), Placed::point(mid));
            groups.push((id, ops));
        }
    }

    /// The drawing of one Message and the mid-point of its line.
    fn message_ops(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        m: &crate::scene::SceneMessage,
        route: &[Point],
        number: &str,
    ) -> (Vec<DrawOp>, Point) {
        let mut ops = Vec::new();
        let width = m.appearance.width.unwrap_or(1.0).clamp(1.0, 5.0);
        let color = m.appearance.color.unwrap_or(profile.connector);
        let snapped: Vec<Point> = route
            .iter()
            .map(|p| Point::new(p.x.round(), p.y.floor() + 0.5))
            .collect();
        let mut path = Path::new();
        path.polyline(&snapped);
        let mut stroke = Stroke::solid(color, width);
        if matches!(m.sort, MessageSort::Reply | MessageSort::Create) {
            stroke = stroke.dashed(&profile.dash);
        }
        ops.push(DrawOp::Stroke { path, stroke });
        let n = snapped.len();
        let (tip, before) = (snapped[n - 1], snapped[n - 2]);
        let marker = if m.synchronous && matches!(m.sort, MessageSort::Call | MessageSort::Delete) {
            EndMarker::FilledArrow
        } else {
            EndMarker::OpenArrow
        };
        // Message arrowheads are smaller than connector arrowheads:
        // about 11 px long and 9 px wide (`exampleofasequencediagram.png`).
        let mut heads = profile.clone();
        heads.arrow_length = MESSAGE_ARROW_LENGTH;
        heads.arrow_half_width = MESSAGE_ARROW_HALF_WIDTH;
        ops.extend(marker_ops(
            marker,
            tip,
            (tip - before).normalize(),
            color,
            width,
            &heads,
        ));
        let self_message = n > 2;
        let mid = if self_message {
            snapped[1].midpoint(snapped[2])
        } else {
            snapped[0].midpoint(snapped[1])
        };
        let text = if scene.options.sequence.sequence_numbers && !m.label.is_empty() {
            format!("{number} {}", m.label)
        } else {
            m.label.clone()
        };
        if !m.hide_label && !scene.options.suppress_connector_labels && !text.is_empty() {
            let style = TextStyle::new(profile.font_family, profile.font_size_pt);
            let metrics = self.fonts().line_metrics(&style);
            let w = self.fonts().measure(&text, &style);
            let y = snapped[0].y;
            // Centred above a straight message; a self message carries its
            // label above the loop, from where it leaves (`d-selfmessage.png`).
            let left = if self_message {
                snapped[0].x + SELF_LABEL_X
            } else {
                mid.x - w / 2.0
            };
            let offset = m.label_offset.unwrap_or_default();
            let top = (y - LABEL_GAP - metrics.height + offset.y).floor();
            ops.push(DrawOp::Text {
                origin: Point::new((left + offset.x).round(), top + metrics.ascent),
                text,
                style,
                color: profile.label_text,
            });
        }
        (ops, mid)
    }
}

/// The stem, activation bars and destruction cross of one lifeline.
fn stem_ops(line: &Line, layout: &SequenceLayout, index: usize, bar_width: f64) -> Vec<DrawOp> {
    let mut ops = Vec::new();
    let s = &line.stem;
    let end = layout.destroyed[index].unwrap_or(s.bottom);
    if end > s.top {
        let mut p = Path::new();
        p.move_to(Point::new(s.center_x, s.top + 0.5))
            .line_to(Point::new(s.center_x, end));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(line.style.line, 1.0).dashed(&STEM_DASH),
        });
    }
    let mut bars: Vec<_> = layout
        .activations
        .iter()
        .filter(|a| a.lifeline == index)
        .collect();
    bars.sort_by_key(|a| a.level);
    for a in bars {
        let (left, _) = SequenceLayout::bar_span(s, a.level, bar_width);
        // Enterprise Architect puts a bar's left edge 5 px left of the
        // stem's pixel column (`docs/research/sequence-storage.md`).
        let r = Rect::new(
            left.floor(),
            a.top.round(),
            bar_width.round(),
            (a.bottom - a.top).round().max(1.0),
        );
        let mut fill = Path::new();
        fill.rect(r);
        ops.push(DrawOp::Fill {
            path: fill,
            paint: line.style.fill_paint(r),
        });
        let mut border = Path::new();
        border.rect(r.inflate(-0.5));
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: line.style.border(),
        });
    }
    if let Some(y) = layout.destroyed[index] {
        let c = Point::new(s.center_x, y.floor() + 0.5);
        let h = DESTROY_HALF;
        let mut p = Path::new();
        p.move_to(Point::new(c.x - h, c.y - h))
            .line_to(Point::new(c.x + h, c.y + h))
            .move_to(Point::new(c.x + h, c.y - h))
            .line_to(Point::new(c.x - h, c.y + h));
        ops.push(DrawOp::Stroke {
            path: p,
            stroke: Stroke::solid(line.style.line, 1.0),
        });
    }
    ops
}
