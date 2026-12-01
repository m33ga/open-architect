//! Turns a [`DiagramScene`] into a [`DisplayList`].

use std::collections::{HashMap, HashSet};
use std::fmt;

use oa_geom::{Affine, Outline, Path, PathEl, Point, Rect, Size};
use oa_layout::{LabelSlot, LineStyle, RouteRequest, place_label, place_label_clear, route};
use oa_notation::{
    Color, ConnectorTypeDef, DrawOp, ElementKind, ElementStyle, LinePattern, NotationRegistry,
    Paint, ProfileId, ShapeContext, ShapeOptions, Stroke, VisualProfile, marker_ops,
};
use oa_text::{FontDb, TextStyle};

use crate::display_list::{
    DISPLAY_LIST_VERSION, DisplayList, GlyphDef, GlyphRun, Item, PlacedGlyph,
};
use crate::layout::{ConnectorPath, ElementBox, LabelBox, SceneLayout};
use crate::scene::{DiagramScene, RenderMode, SceneConnector};

/// Gap between the content and the export frame.
const FRAME_GAP: f64 = 10.0;
/// Left and right padding of the frame title.
const FRAME_TITLE_PAD: f64 = 7.0;
/// Height of the vertical part of the frame tab's right side (FR-VIS-297).
const FRAME_TAB_VERTICAL: f64 = 6.0;
/// Spacing between parallel connectors of the same pair (FR-VIS-273).
const PARALLEL_SPACING: f64 = 12.0;
/// Half the width of the band around a lifeline stem that picks it.
const STEM_HIT: f64 = 6.0;

/// An error building a display list.
#[derive(Debug, Clone, PartialEq)]
pub enum RenderError {
    /// A connector refers to an element id that is not in the scene.
    UnknownElement {
        /// The connector id or index.
        connector: String,
        /// The missing element id.
        element: String,
    },
    /// Two elements share an id.
    DuplicateElement(String),
    /// The raster image would be empty or too large.
    ImageSize {
        /// Requested width in pixels.
        width: f64,
        /// Requested height in pixels.
        height: f64,
    },
    /// Encoding the output failed.
    Encode(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownElement { connector, element } => write!(
                f,
                "connector `{connector}` refers to the unknown element `{element}`"
            ),
            Self::DuplicateElement(id) => write!(f, "the element id `{id}` is used twice"),
            Self::ImageSize { width, height } => write!(
                f,
                "the image size {width} x {height} pixels is empty or too large"
            ),
            Self::Encode(message) => write!(f, "encoding the image failed: {message}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Builds display lists. Holds the font database and the notation
/// registry, which are expensive to create, so one renderer should be
/// reused for many diagrams.
#[derive(Debug)]
pub struct Renderer {
    fonts: FontDb,
    registry: NotationRegistry,
}

/// The scene ids a subset rendering draws, and the diagram point its
/// display list starts at.
struct Only<'a> {
    ids: &'a HashSet<String>,
    origin: Point,
}

/// Where a connector label goes: its slot and the offset of a moved
/// label from the slot's default position.
#[derive(Clone, Copy)]
struct Placement<'a> {
    slot: LabelSlot,
    offset: Point,
    /// Element bounds a label in its default position keeps clear of.
    obstacles: &'a [Rect],
}

/// Where an element, or the attach point of a Message or connector, was
/// placed.
pub(crate) struct Placed {
    pub(crate) outline: Outline,
    /// An Interface in circle notation: realizations to it draw no
    /// arrowhead (FR-UML-256).
    pub(crate) ball: bool,
    /// A Fork/Join bar: lines meet it at right angles (FR-VIS-177).
    pub(crate) bar: bool,
    /// Centre of the stored bounds, which stored attach points are
    /// relative to (for a lifeline, the whole lifeline, not its head).
    pub(crate) center: Point,
}

impl Placed {
    /// An attach point without extent: the middle of a Message or
    /// connector that notes link to.
    pub(crate) fn point(p: Point) -> Self {
        Self {
            outline: Outline::Rect(Rect::new(p.x, p.y, 0.0, 0.0)),
            ball: false,
            bar: false,
            center: p,
        }
    }
}

impl Renderer {
    /// A renderer using the given fonts and the built-in notation.
    pub fn new(fonts: FontDb) -> Self {
        Self {
            fonts,
            registry: NotationRegistry::builtin(),
        }
    }

    /// The font database.
    pub fn fonts(&self) -> &FontDb {
        &self.fonts
    }

    /// The notation registry.
    pub fn registry(&self) -> &NotationRegistry {
        &self.registry
    }

    /// Renders a scene. `profile` overrides the scene's profile.
    ///
    /// # Errors
    ///
    /// Fails when a connector refers to a missing element or element ids
    /// repeat.
    pub fn render(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
    ) -> Result<DisplayList, RenderError> {
        self.build(scene, profile, &mut SceneLayout::default(), None)
    }

    /// Renders a scene and reports where every element, connector and
    /// label was drawn, for hit testing and editing (see [`SceneLayout`]).
    /// The display list is the one [`Renderer::render`] returns.
    ///
    /// # Errors
    ///
    /// Fails like [`Renderer::render`].
    pub fn render_with_layout(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
    ) -> Result<(DisplayList, SceneLayout), RenderError> {
        let mut layout = SceneLayout::default();
        let list = self.build(scene, profile, &mut layout, None)?;
        Ok((list, layout))
    }

    /// Renders only the groups of some scene ids (elements and connectors)
    /// of a scene, with display list coordinates relative to origin
    /// instead of to the content's own corner. Everything else is placed
    /// and routed exactly as [`Renderer::render_with_layout`] does, so a
    /// group comes out as it would in a full rendering of the scene, but
    /// shapes and labels outside ids are not drawn. An editor uses it to
    /// show elements being dragged and the lines that follow them at the
    /// exact rendering a release would commit, without drawing the rest of
    /// the diagram on every pointer move.
    ///
    /// # Errors
    ///
    /// Fails like [`Renderer::render`].
    pub fn render_subset(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
        ids: &HashSet<String>,
        origin: Point,
    ) -> Result<(DisplayList, SceneLayout), RenderError> {
        let mut layout = SceneLayout::default();
        let only = Only { ids, origin };
        let list = self.build(scene, profile, &mut layout, Some(&only))?;
        Ok((list, layout))
    }

    fn build(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
        layout: &mut SceneLayout,
        only: Option<&Only<'_>>,
    ) -> Result<DisplayList, RenderError> {
        let profile = VisualProfile::get(profile.or(scene.profile).unwrap_or_default());
        let mut options = scene.options.shapes.clone();
        let basic = scene.options.render_mode == RenderMode::Basic;
        if basic {
            options.gradients = false;
        }
        let mut groups: Vec<(String, Vec<DrawOp>)> = Vec::new();
        let mut placed =
            self.place_elements(scene, &profile, &options, &mut groups, layout, only)?;
        crate::extras::draw_owner_stems(scene, &profile, &options, &placed, &mut groups);
        self.draw_sequence(scene, &profile, &options, &mut placed, &mut groups)?;
        self.draw_connectors(scene, &profile, &mut placed, &mut groups, layout, only)?;
        if let Some(only) = only {
            groups.retain(|(id, _)| only.ids.contains(id));
        }

        let content = groups
            .iter()
            .flat_map(|(_, ops)| ops.iter())
            .filter_map(|op| self.op_bounds(op))
            .reduce(|a, b| a.union(&b))
            .unwrap_or_default();
        let margin = scene.options.margin.max(0.0);
        let mut frame_ops = Vec::new();
        let outer = if only.is_some() {
            content
        } else if scene.options.frame {
            let frame = self.frame(scene, &profile, content, &mut frame_ops);
            frame.inflate(margin)
        } else {
            content.inflate(margin)
        };
        // Half a pixel of stroke overhang at the very edge is not worth a
        // pixel column of its own.
        let (left, top) = match only {
            Some(only) => (only.origin.x, only.origin.y),
            None => ((outer.left() + 0.5).floor(), (outer.top() + 0.5).floor()),
        };
        let width = ((outer.right() - 0.5).ceil() - left).max(1.0);
        let height = ((outer.bottom() - 0.5).ceil() - top).max(1.0);
        let shift = Affine::translate(-left, -top);
        layout.origin = Point::new(left, top);

        let mut out = Emitter {
            fonts: &self.fonts,
            shift,
            items: Vec::new(),
            glyphs: Vec::new(),
            glyph_index: HashMap::new(),
        };
        for op in &frame_ops {
            out.op(op);
        }
        for (id, ops) in &groups {
            out.items.push(Item::BeginGroup { id: id.clone() });
            for op in ops {
                out.op(op);
            }
            out.items.push(Item::EndGroup);
        }
        Ok(DisplayList {
            version: DISPLAY_LIST_VERSION,
            width,
            height,
            background: scene.options.background.unwrap_or(profile.paper),
            antialias: !basic,
            items: out.items,
            glyphs: out.glyphs,
        })
    }

    /// The automatic size of every element of a scene (FR-VIS-149): the
    /// type's default size, enlarged to fit the visible content, whatever
    /// size the scene stores. Used to size new diagram objects and to lay
    /// diagrams out. `profile` overrides the scene's profile.
    pub fn auto_sizes(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
    ) -> Vec<(String, Size)> {
        let profile = VisualProfile::get(profile.or(scene.profile).unwrap_or_default());
        let mut options = scene.options.shapes.clone();
        if scene.options.render_mode == RenderMode::Basic {
            options.gradients = false;
        }
        scene
            .elements
            .iter()
            .map(|el| {
                let style = ElementStyle::resolve(
                    &profile,
                    el.content.kind,
                    &options,
                    &el.appearance,
                    el.embedded,
                );
                let ctx = ShapeContext {
                    fonts: &self.fonts,
                    profile: &profile,
                    options: &options,
                    style,
                };
                (el.id.clone(), self.registry.auto_size(&ctx, &el.content))
            })
            .collect()
    }

    fn place_elements(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        options: &ShapeOptions,
        groups: &mut Vec<(String, Vec<DrawOp>)>,
        layout: &mut SceneLayout,
        only: Option<&Only<'_>>,
    ) -> Result<HashMap<String, Placed>, RenderError> {
        let mut placed = HashMap::new();
        let mut order: Vec<usize> = (0..scene.elements.len()).collect();
        order.sort_by_key(|&i| {
            let el = &scene.elements[i];
            (el.z, el.content.kind != ElementKind::Boundary, i)
        });
        for i in order {
            let el = &scene.elements[i];
            let style = ElementStyle::resolve(
                profile,
                el.content.kind,
                options,
                &el.appearance,
                el.embedded,
            );
            let ctx = ShapeContext {
                fonts: &self.fonts,
                profile,
                options,
                style,
            };
            let size = match (el.width, el.height) {
                (Some(w), Some(h)) => Size::new(w, h),
                (w, h) => {
                    let auto = self.registry.auto_size(&ctx, &el.content);
                    Size::new(w.unwrap_or(auto.width), h.unwrap_or(auto.height))
                }
            };
            let bounds = Rect::new(el.x, el.y, size.width, size.height);
            let rect = crate::sequence::head_rect(el, bounds);
            let head;
            let content = if el.lifeline.is_some() {
                head = oa_notation::ElementContent {
                    head: true,
                    ..el.content.clone()
                };
                &head
            } else {
                &el.content
            };
            let outline = self.registry.outline(&ctx, content, rect);
            let ops = if only.is_none_or(|o| o.ids.contains(&el.id)) {
                self.registry.draw(&ctx, content, rect)
            } else {
                Vec::new()
            };
            let ball = el.content.kind == ElementKind::Interface && el.content.circle_notation;
            // The stem below a lifeline's head, a few pixels either side.
            let stem = (el.lifeline.is_some() && bounds.bottom() > rect.bottom()).then(|| {
                Rect::new(
                    bounds.center().x - STEM_HIT,
                    rect.bottom(),
                    2.0 * STEM_HIT,
                    bounds.bottom() - rect.bottom(),
                )
            });
            layout.elements.push(ElementBox {
                id: el.id.clone(),
                rect,
                outline: outline.clone(),
                min_size: self.min_size(&el.content),
                stem,
            });
            if placed
                .insert(
                    el.id.clone(),
                    Placed {
                        outline,
                        ball,
                        bar: el.content.kind == ElementKind::ForkJoin,
                        center: bounds.center(),
                    },
                )
                .is_some()
            {
                return Err(RenderError::DuplicateElement(el.id.clone()));
            }
            groups.push((el.id.clone(), ops));
        }
        Ok(placed)
    }

    fn draw_connectors(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        placed: &mut HashMap<String, Placed>,
        groups: &mut Vec<(String, Vec<DrawOp>)>,
        layout: &mut SceneLayout,
        only: Option<&Only<'_>>,
    ) -> Result<(), RenderError> {
        // Spread Direct connectors between the same pair (FR-VIS-273).
        let mut pair_count: HashMap<(String, String), usize> = HashMap::new();
        // Lines already drawn, which later solid lines jump over
        // (FR-VIS-237).
        let mut drawn: Vec<Vec<Point>> = Vec::new();
        // Element bounds that default labels keep clear of, in scene order
        // so that the result does not depend on hash order.
        let obstacles: Vec<Rect> = scene
            .elements
            .iter()
            .filter_map(|el| placed.get(&el.id))
            .map(|p| p.outline.bounds())
            .collect();
        for (index, c) in scene.connectors.iter().enumerate() {
            let name = if c.id.is_empty() {
                format!("connector-{index}")
            } else {
                c.id.clone()
            };
            let lookup = |id: &str| {
                placed.get(id).ok_or_else(|| RenderError::UnknownElement {
                    connector: name.clone(),
                    element: id.to_owned(),
                })
            };
            let (src, tgt) = (lookup(&c.source)?, lookup(&c.target)?);
            let offset = parallel_offset(c, &mut pair_count);
            let request = RouteRequest {
                source: &src.outline,
                target: &tgt.outline,
                style: c.style,
                waypoints: &c.waypoints,
                offset,
                self_loop: c.source == c.target,
                source_anchor: c
                    .source_anchor
                    .map(|o| src.center + o)
                    .or_else(|| bar_anchor(src, c.waypoints.first().copied(), tgt)),
                target_anchor: c
                    .target_anchor
                    .map(|o| tgt.center + o)
                    .or_else(|| bar_anchor(tgt, c.waypoints.last().copied(), src)),
            };
            let mut routed = route(&request);
            let width = c.appearance.width.unwrap_or(1.0).clamp(1.0, 5.0);
            snap_route(&mut routed, width);
            let mut labels = Vec::new();
            let class_outline = c
                .association_class
                .as_ref()
                .and_then(|id| placed.get(id))
                .map(|p| p.outline.clone());
            let mut ops = self.connector_extras(
                scene,
                c,
                &mut routed,
                profile,
                &drawn,
                class_outline.as_ref(),
            );
            // A subset rendering draws only its own lines and labels.
            if only.is_none_or(|o| o.ids.contains(&name)) {
                let line = self.connector_ops(
                    scene,
                    c,
                    &routed,
                    profile,
                    width,
                    tgt.ball,
                    &obstacles,
                    &mut labels,
                );
                ops.splice(0..0, line);
            }
            let curved = routed
                .path
                .elements()
                .iter()
                .any(|el| matches!(el, PathEl::QuadTo(..) | PathEl::CubicTo(..)));
            let points = if curved {
                routed
                    .path
                    .flatten(0.25)
                    .into_iter()
                    .next()
                    .map_or_else(|| routed.points.clone(), |(points, _)| points)
            } else {
                routed.points.clone()
            };
            layout.connectors.push(ConnectorPath {
                id: name.clone(),
                source: c.source.clone(),
                target: c.target.clone(),
                points,
                curved,
                waypoints: c.waypoints.clone(),
                labels,
            });
            drawn.push(crate::extras::polyline_of(&routed));
            // The middle of the line is where notes attach to the
            // connector (FR-VIS-191).
            let (mid, _) = routed.middle();
            placed
                .entry(name.clone())
                .or_insert_with(|| Placed::point(mid));
            groups.push((name, ops));
        }
        Ok(())
    }

    #[expect(clippy::too_many_arguments, reason = "internal helper")]
    fn connector_ops(
        &self,
        scene: &DiagramScene,
        c: &SceneConnector,
        routed: &oa_layout::Route,
        profile: &VisualProfile,
        width: f64,
        target_is_ball: bool,
        obstacles: &[Rect],
        labels: &mut Vec<LabelBox>,
    ) -> Vec<DrawOp> {
        let def = ConnectorTypeDef::of(c.kind);
        let color = c.appearance.color.unwrap_or(profile.connector);
        let mut stroke = Stroke::solid(color, width);
        if def.pattern == LinePattern::Dashed {
            // FR-VIS-246, FR-VIS-247: the dash phase starts at the source.
            stroke = stroke.dashed(&profile.dash);
        }
        let mut ops = vec![DrawOp::Stroke {
            path: routed.path.clone(),
            stroke,
        }];
        let (source_marker, mut target_marker) = def.end_markers(
            c.direction,
            (c.source_end.navigability, c.target_end.navigability),
            &scene.options.connectors,
        );
        if target_is_ball && c.kind == oa_notation::ConnectorKind::Realization {
            target_marker = oa_notation::EndMarker::None;
        }
        ops.extend(marker_ops(
            source_marker,
            routed.start(),
            routed.source_direction,
            color,
            width,
            profile,
        ));
        ops.extend(marker_ops(
            target_marker,
            routed.end(),
            routed.target_direction,
            color,
            width,
            profile,
        ));
        if !scene.options.suppress_connector_labels {
            let style = TextStyle::new(profile.font_family, profile.font_size_pt);
            for (slot, text) in label_texts(scene, c, &def) {
                let moved = c.label_offsets.get(&slot).copied().unwrap_or_default();
                let placed = Placement {
                    slot,
                    offset: moved,
                    obstacles,
                };
                let rect = self.label_ops(scene, profile, routed, placed, &text, &style, &mut ops);
                labels.push(LabelBox { slot, rect });
            }
        }
        ops
    }

    #[expect(clippy::too_many_arguments, reason = "internal helper")]
    fn label_ops(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        routed: &oa_layout::Route,
        placement: Placement<'_>,
        text: &str,
        style: &TextStyle,
        ops: &mut Vec<DrawOp>,
    ) -> Rect {
        let lines: Vec<&str> = text.lines().collect();
        let metrics = self.fonts.line_metrics(style);
        let widths: Vec<f64> = lines.iter().map(|l| self.fonts.measure(l, style)).collect();
        let w = widths.iter().copied().fold(0.0, f64::max);
        #[expect(clippy::cast_precision_loss, reason = "few lines")]
        let h = metrics.height * lines.len() as f64;
        let size = Size::new(w, h);
        let line_sizes: Vec<Size> = widths
            .iter()
            .map(|&lw| Size::new(lw, metrics.height))
            .collect();
        // A moved label keeps its stored offset from the default position
        // (FR-VIS-259); a label in its default position keeps clear of
        // elements.
        let rect = if placement.offset == Point::default() {
            place_label_clear(routed, placement.slot, &line_sizes, placement.obstacles)
        } else {
            place_label(routed, placement.slot, size)
                .translate(placement.offset.x, placement.offset.y)
        };
        let (left, top) = (rect.left().round(), rect.top().round());
        if scene.options.opaque_labels {
            // Each line hides what lies under its own text only
            // (FR-VIS-262): "Account Limit Reached [HighPriority]" over the
            // shorter "/SendMessage" leaves the Archived node beside it
            // visible in `exampleofastatemachineorstatechart.png`.
            let mut p = Path::new();
            let mut y = top;
            for &lw in &widths {
                p.rect(Rect::new(left, y, lw.ceil(), metrics.height));
                y += metrics.height;
            }
            ops.push(DrawOp::Fill {
                path: p,
                paint: Paint::Solid(profile.paper),
            });
        }
        let mut y = top;
        // Lines of a label are left aligned (`exampleofastatemachineorstatechart.png`
        // "/SendMessage", `d-message.png` "1.2" over "Message()").
        for line in &lines {
            ops.push(DrawOp::Text {
                origin: Point::new(left, y + metrics.ascent),
                text: (*line).to_owned(),
                style: style.clone(),
                color: profile.label_text,
            });
            y += metrics.height;
        }
        Rect::new(left, top, w, h)
    }

    /// The smallest size an element may be resized to (FR-VIS-151).
    fn min_size(&self, content: &oa_notation::ElementContent) -> Size {
        self.registry
            .element(content.kind)
            .map_or(Size::new(10.0, 10.0), |d| d.min_size)
            .max(Size::new(10.0, 10.0))
    }

    /// Draws the export frame and returns its outer rectangle
    /// (FR-VIS-296 to FR-VIS-299).
    fn frame(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        content: Rect,
        ops: &mut Vec<DrawOp>,
    ) -> Rect {
        let style = TextStyle::new(profile.font_family, profile.font_size_pt);
        let bold = style.clone().with_bold(true);
        let metrics = self.fonts.line_metrics(&style);
        let kind = scene.kind.clone().unwrap_or_else(|| "class".to_owned());
        let name_style = if profile.id == ProfileId::Flat {
            style.clone()
        } else {
            bold.clone()
        };
        let kind_w = self.fonts.measure(&kind, &bold);
        let space_w = self.fonts.measure(" ", &name_style);
        let name_w = self.fonts.measure(&scene.name, &name_style);
        let tab_h = metrics.height + 6.0;
        let chamfer = tab_h - FRAME_TAB_VERTICAL;
        let tab_w =
            (FRAME_TITLE_PAD + kind_w + space_w + name_w + FRAME_TITLE_PAD + chamfer).ceil();
        let gapped = content.inflate(FRAME_GAP);
        let frame = Rect::new(
            gapped.left().floor(),
            (gapped.top() - tab_h).floor(),
            gapped.width().ceil().max(tab_w + FRAME_GAP),
            (gapped.height() + tab_h).ceil(),
        );
        let (l, t) = (frame.left() + 0.5, frame.top() + 0.5);
        let tab = [
            Point::new(l, t),
            Point::new(l + tab_w, t),
            Point::new(l + tab_w, t + FRAME_TAB_VERTICAL),
            Point::new(l + tab_w - chamfer, t + tab_h),
            Point::new(l, t + tab_h),
        ];
        let line = Stroke::solid(profile.frame.line, 1.0);
        if let Some(fill) = profile.frame.tab_fill {
            let mut p = Path::new();
            p.polygon(&tab);
            ops.push(DrawOp::Fill {
                path: p,
                paint: Paint::Solid(fill),
            });
        }
        let mut border = Path::new();
        border.rect(frame.inflate(-0.5));
        border.polyline(&tab[1..]);
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: line,
        });
        let baseline = frame.top() + ((tab_h - metrics.height) / 2.0).round() + metrics.ascent;
        let x = frame.left() + FRAME_TITLE_PAD;
        ops.push(DrawOp::Text {
            origin: Point::new(x, baseline),
            text: kind,
            style: bold,
            color: profile.frame.text,
        });
        ops.push(DrawOp::Text {
            origin: Point::new(x + kind_w + space_w, baseline),
            text: scene.name.clone(),
            style: name_style,
            color: profile.frame.text,
        });
        frame
    }

    /// The area an operation paints, if any.
    fn op_bounds(&self, op: &DrawOp) -> Option<Rect> {
        match op {
            DrawOp::Fill { path, .. } => path.bounds(),
            DrawOp::Stroke { path, stroke } => path.bounds().map(|b| b.inflate(stroke.width / 2.0)),
            DrawOp::Text {
                origin,
                text,
                style,
                ..
            } => {
                let m = self.fonts.line_metrics(style);
                let w = self.fonts.measure(text, style);
                Some(Rect::new(origin.x, origin.y - m.ascent, w, m.height))
            }
            DrawOp::PushClip(_) | DrawOp::PopClip => None,
        }
    }
}

/// The perpendicular offset that spreads Direct connectors between the
/// same two elements (FR-VIS-273): 0, then 12 px to either side in turn.
fn parallel_offset(c: &SceneConnector, pair_count: &mut HashMap<(String, String), usize>) -> f64 {
    let anchored = c.source_anchor.is_some() || c.target_anchor.is_some();
    if c.style != LineStyle::Direct || c.source == c.target || anchored {
        return 0.0;
    }
    let key = if c.source <= c.target {
        (c.source.clone(), c.target.clone())
    } else {
        (c.target.clone(), c.source.clone())
    };
    let n = pair_count.entry(key).or_insert(0);
    let k = *n;
    *n += 1;
    #[expect(clippy::cast_precision_loss, reason = "small counts")]
    let step = k.div_ceil(2) as f64 * PARALLEL_SPACING;
    if k % 2 == 1 { step } else { -step }
}

/// Where a line without a stored attach point meets a Fork/Join bar: at a
/// right angle to the bar, level with the point the line comes from (its
/// nearest waypoint, else the other element's centre), kept on the bar.
/// `simpleactivitydiagram.png` draws every flow into and out of its join
/// bar horizontally. `None` for other elements.
fn bar_anchor(bar: &Placed, waypoint: Option<Point>, other: &Placed) -> Option<Point> {
    if !bar.bar {
        return None;
    }
    let b = bar.outline.bounds();
    let from = waypoint.unwrap_or_else(|| other.outline.center());
    Some(if b.height() >= b.width() {
        Point::new(b.center().x, from.y.clamp(b.top(), b.bottom()))
    } else {
        Point::new(from.x.clamp(b.left(), b.right()), b.center().y)
    })
}

/// The default label texts of a connector (FR-VIS-255, Table VIS-T6),
/// with the scene's overrides applied.
fn label_texts(
    scene: &DiagramScene,
    c: &SceneConnector,
    def: &ConnectorTypeDef,
) -> Vec<(LabelSlot, String)> {
    let opts = &scene.options.shapes;
    let mut middle_bottom = Vec::new();
    if !c.stereotypes.is_empty() {
        middle_bottom.push(opts.guillemet(&c.stereotypes.join(",")));
    } else if let Some(keyword) = def.keyword {
        middle_bottom.push(opts.guillemet(keyword));
    }
    if !c.conveyed.is_empty() {
        middle_bottom.push(c.conveyed.join(", "));
    }
    // Flows show the guard below the line (FR-VIS-265,
    // `activity-decision-6260.png`); Transitions show `trigger [guard]` with
    // `/effect` on the next line in the name position, above or left of
    // the line (FR-UML-151, `exampleofastatemachineorstatechart.png`).
    let mut parts = Vec::new();
    if !c.trigger.is_empty() {
        parts.push(c.trigger.clone());
    }
    if !c.guard.is_empty() {
        parts.push(format!("[{}]", c.guard));
    }
    let mut behaviour = parts.join(" ");
    if !c.effect.is_empty() {
        if !behaviour.is_empty() {
            behaviour.push('\n');
        }
        behaviour.push('/');
        behaviour.push_str(&c.effect);
    }
    let mut middle_top = c.name.clone();
    if c.transition {
        if !behaviour.is_empty() {
            if !middle_top.is_empty() {
                middle_top.push('\n');
            }
            middle_top.push_str(&behaviour);
        }
    } else if !behaviour.is_empty() {
        middle_bottom.push(behaviour);
    }
    if !c.weight.is_empty() {
        middle_bottom.push(format!("{{weight={}}}", c.weight));
    }
    let braces = |s: &str| {
        if s.is_empty() || s.starts_with('{') {
            s.to_owned()
        } else {
            format!("{{{s}}}")
        }
    };
    // An end constraint such as `{ordered}` is drawn as a second line of
    // the multiplicity label when the end has one, nearest the element
    // when the line leaves it upwards (`exampleofaclassdiagram.png`:
    // "0..*" over "{ordered}" at the ContactGroup end); otherwise it takes
    // the extra label slot.
    let with_constraint = |multiplicity: &str, constraint: &str| {
        if multiplicity.trim().is_empty() || constraint.trim().is_empty() {
            (multiplicity.to_owned(), braces(constraint))
        } else {
            (
                format!(
                    "{multiplicity}
{}",
                    braces(constraint)
                ),
                String::new(),
            )
        }
    };
    let (source_multiplicity, source_extra) =
        with_constraint(&c.source_end.multiplicity, &c.source_end.constraint);
    let (target_multiplicity, target_extra) =
        with_constraint(&c.target_end.multiplicity, &c.target_end.constraint);
    let mut texts = vec![
        (LabelSlot::SourceTop, c.source_end.role.clone()),
        (LabelSlot::SourceBottom, source_multiplicity),
        (LabelSlot::MiddleTop, middle_top),
        (LabelSlot::MiddleBottom, middle_bottom.join("\n")),
        (LabelSlot::TargetTop, c.target_end.role.clone()),
        (LabelSlot::TargetBottom, target_multiplicity),
        (LabelSlot::SourceExtra, source_extra),
        (LabelSlot::TargetExtra, target_extra),
    ];
    for (slot, text) in &mut texts {
        if let Some(custom) = c.labels.get(slot) {
            text.clone_from(custom);
        }
    }
    texts.retain(|(_, t)| !t.trim().is_empty());
    texts
}

/// Moves the vertices of a polyline route onto pixel centres (odd widths)
/// or pixel edges (even widths), so that thin orthogonal lines cover whole
/// pixels (FR-VIS-006).
fn snap_route(routed: &mut oa_layout::Route, width: f64) {
    let polyline = routed
        .path
        .elements()
        .iter()
        .all(|el| matches!(el, PathEl::MoveTo(_) | PathEl::LineTo(_)));
    if !polyline {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "line widths are small integers"
    )]
    let odd = (width.round() as i64) % 2 == 1;
    let offset = if odd { 0.5 } else { 0.0 };
    let snap = |p: Point| Point::new(p.x.floor() + offset, p.y.floor() + offset);
    for p in &mut routed.points {
        *p = snap(*p);
    }
    let mut path = Path::new();
    path.polyline(&routed.points);
    routed.path = path;
}

/// Converts drawing operations into display list items.
struct Emitter<'a> {
    fonts: &'a FontDb,
    shift: Affine,
    items: Vec<Item>,
    glyphs: Vec<GlyphDef>,
    glyph_index: HashMap<(String, u16), u32>,
}

impl Emitter<'_> {
    fn op(&mut self, op: &DrawOp) {
        match op {
            DrawOp::Fill { path, paint } => self.items.push(Item::Fill {
                path: path.transform(self.shift),
                paint: shift_paint(paint, self.shift),
            }),
            DrawOp::Stroke { path, stroke } => self.items.push(Item::Stroke {
                path: path.transform(self.shift),
                stroke: stroke.clone(),
            }),
            DrawOp::PushClip(path) => self.items.push(Item::PushClip {
                path: path.transform(self.shift),
            }),
            DrawOp::PopClip => self.items.push(Item::PopClip),
            DrawOp::Text {
                origin,
                text,
                style,
                color,
            } => self.text(self.shift.apply(*origin), text, style, *color),
        }
    }

    fn text(&mut self, origin: Point, text: &str, style: &TextStyle, color: Color) {
        let run = self.fonts.shape(text, style);
        let key = run.font.key();
        let mut glyphs = Vec::with_capacity(run.glyphs.len());
        for g in &run.glyphs {
            let index = if let Some(i) = self.glyph_index.get(&(key.clone(), g.id)) {
                *i
            } else {
                let outline = run.font.glyph_outline(g.id);
                if outline.is_empty() {
                    continue;
                }
                let i = u32::try_from(self.glyphs.len()).unwrap_or(u32::MAX);
                self.glyphs.push(GlyphDef {
                    font: key.clone(),
                    id: g.id,
                    outline,
                });
                self.glyph_index.insert((key.clone(), g.id), i);
                i
            };
            glyphs.push(PlacedGlyph {
                glyph: index,
                x: g.x,
                y: g.y,
            });
        }
        self.items.push(Item::Glyphs(GlyphRun {
            origin,
            size: run.em,
            color,
            text: text.to_owned(),
            family: style.family.clone(),
            bold: style.bold,
            italic: style.italic,
            width: run.width,
            glyphs,
        }));
        if style.underline && run.width > 0.0 {
            let m = run.metrics;
            let mut p = Path::new();
            p.rect(Rect::new(
                origin.x,
                origin.y + m.underline_offset,
                run.width,
                m.underline_thickness,
            ));
            self.items.push(Item::Fill {
                path: p,
                paint: Paint::Solid(color),
            });
        }
    }
}

fn shift_paint(paint: &Paint, shift: Affine) -> Paint {
    match paint {
        Paint::Solid(c) => Paint::Solid(*c),
        Paint::LinearGradient { start, end, stops } => Paint::LinearGradient {
            start: shift.apply(*start),
            end: shift.apply(*end),
            stops: stops.clone(),
        },
    }
}
