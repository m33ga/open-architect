//! Turns a [`DiagramScene`] into a [`DisplayList`].

use std::collections::{HashMap, HashSet};
use std::fmt;

use oa_geom::{Affine, Outline, Path, PathEl, Point, Rect, Size};
use oa_layout::{LabelSlot, LineStyle, RouteRequest, place_label_clear, place_lines, route};
use oa_notation::{
    Color, ConnectorTypeDef, DrawOp, ElementKind, ElementStyle, LinePattern, NotationRegistry,
    Paint, ProfileId, ShapeContext, ShapeOptions, Stroke, VisualProfile, marker_ops,
};
use oa_text::{FontDb, TextStyle};

use crate::display_list::{
    DISPLAY_LIST_VERSION, DisplayList, GlyphDef, GlyphRun, Item, PlacedGlyph,
};
use crate::layout::{ConnectorPath, ElementBox, LabelBox, SceneLayout};
use crate::page::{self, FrameTab};
use crate::scene::{DiagramScene, RenderMode, SceneConnector};

/// Spacing between parallel connectors of the same pair (FR-VIS-273).
const PARALLEL_SPACING: f64 = 12.0;
/// The longest Transition effect Enterprise Architect 17.2 keeps on the line
/// of its trigger and guard: `ev [g] /xxxxxxxxxx` stays on one line, an
/// eleventh `x` moves the effect to a line of its own, whatever the
/// trigger's length.
const EFFECT_ON_ONE_LINE: usize = 10;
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
    /// Alignment of the lines in the label's box.
    align: crate::scene::LabelAlign,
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
    /// The area Enterprise Architect counts for the element's label when
    /// it sizes a saved image, where that is not the drawn text.
    pub(crate) page_label: Option<Rect>,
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
            page_label: None,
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
        self.build(scene, profile, &mut SceneLayout::default(), None, 1.0, true)
    }

    /// Renders a scene as an image exported at `scale` (1.0 is 100
    /// percent) shows it, in image pixels: the page and the frame follow
    /// Enterprise Architect's saved images (FR-VIS-295 to FR-VIS-304), the
    /// content is scaled by [`crate::content_scale`] and the frame is drawn
    /// one pixel wide with its title in the image's font size. Rasterize
    /// the list at scale 1. At scale 1 this is [`Renderer::render`].
    ///
    /// # Errors
    ///
    /// Fails like [`Renderer::render`].
    pub fn render_at(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
        scale: f64,
    ) -> Result<DisplayList, RenderError> {
        self.build(
            scene,
            profile,
            &mut SceneLayout::default(),
            None,
            scale,
            true,
        )
    }

    /// Renders a scene like [`Renderer::render_at`] but keeps the text of
    /// the 100 percent layout and scales it, as the desktop canvas does at
    /// a display scale. The canvas agreement checks compare against it.
    ///
    /// # Errors
    ///
    /// Fails like [`Renderer::render`].
    pub fn render_scaled(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
        scale: f64,
    ) -> Result<DisplayList, RenderError> {
        self.build(
            scene,
            profile,
            &mut SceneLayout::default(),
            None,
            scale,
            false,
        )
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
        let list = self.build(scene, profile, &mut layout, None, 1.0, true)?;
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
        let list = self.build(scene, profile, &mut layout, Some(&only), 1.0, true)?;
        Ok((list, layout))
    }

    fn build(
        &self,
        scene: &DiagramScene,
        profile: Option<ProfileId>,
        layout: &mut SceneLayout,
        only: Option<&Only<'_>>,
        scale: f64,
        device_text: bool,
    ) -> Result<DisplayList, RenderError> {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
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
        self.draw_sequence(scene, &profile, &options, &mut placed, &mut groups, layout)?;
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
        let mut frame_ops = Vec::new();
        let (shift, width, height, k) = if let Some(only) = only {
            let width = ((content.right() - 0.5).ceil() - only.origin.x).max(1.0);
            let height = ((content.bottom() - 0.5).ceil() - only.origin.y).max(1.0);
            layout.origin = only.origin;
            (
                Affine::translate(-only.origin.x, -only.origin.y),
                width,
                height,
                1.0,
            )
        } else {
            let page_labels: HashMap<&str, Rect> = placed
                .iter()
                .filter_map(|(id, p)| p.page_label.map(|r| (id.as_str(), r)))
                .collect();
            self.page(
                scene,
                &profile,
                &groups,
                &page_labels,
                layout,
                content,
                scale,
                &mut frame_ops,
            )
        };

        let mut out = Emitter {
            fonts: &self.fonts,
            shift: Affine::IDENTITY,
            scale: 1.0,
            stroke_scale: 1.0,
            device_text,
            items: Vec::new(),
            glyphs: Vec::new(),
            glyph_index: HashMap::new(),
        };
        for op in &frame_ops {
            out.op(op);
        }
        out.shift = shift;
        out.scale = k;
        out.stroke_scale = if only.is_some() { 1.0 } else { scale };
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
        let lowest = crate::sequence::lowest_lifeline_bottom(scene);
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
                (Some(w), Some(h)) => self.registry.drawn_size(&ctx, &el.content, Size::new(w, h)),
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
            // The stem below a lifeline's head, a few pixels either side,
            // down to the lowest lifeline's bottom as it is drawn.
            let stem_bottom = lowest.map_or(bounds.bottom(), |l| l.max(bounds.bottom()));
            let stem = (el.lifeline.is_some() && stem_bottom > rect.bottom()).then(|| {
                Rect::new(
                    bounds.center().x - STEM_HIT,
                    rect.bottom(),
                    2.0 * STEM_HIT,
                    stem_bottom - rect.bottom(),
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
                        page_label: self.registry.page_label(&ctx, content, rect),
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
            let (points, curved) = drawn_points(&routed);
            layout.connectors.push(ConnectorPath {
                id: name.clone(),
                source: c.source.clone(),
                target: c.target.clone(),
                points,
                curved,
                waypoints: c.waypoints.clone(),
                labels,
                message: false,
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
        // Note links take the notes' line colour, as Enterprise Architect
        // draws them.
        let note_link = c.kind == oa_notation::ConnectorKind::NoteLink;
        let base = if note_link {
            profile.note_line
        } else {
            profile.connector
        };
        let color = c.appearance.color.unwrap_or(base);
        let mut stroke = Stroke::solid(color, width);
        if def.pattern == LinePattern::Dashed {
            // FR-VIS-246, FR-VIS-247: the dash phase starts at the source.
            let dash = match profile.note_dash {
                Some(dash) if note_link => dash,
                _ => profile.dash,
            };
            stroke = stroke.dashed(&dash);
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
                    align: c.label_align.get(&slot).copied().unwrap_or_default(),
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
            place_lines(routed, placement.slot, &line_sizes)
                .translate(placement.offset.x, placement.offset.y)
        };
        let (left, top) = (rect.left().round(), rect.top().round());
        // Where each line starts in the box (`ALN`): Enterprise Architect
        // 17.2 centres the lines of a label without stored settings and of
        // the labels it writes; older models store left-aligned labels
        // (`PlayerState`: `PlaySong` over `/this.currentSong=...`).
        let starts: Vec<f64> = widths
            .iter()
            .map(|&lw| match placement.align {
                crate::scene::LabelAlign::Left => left,
                crate::scene::LabelAlign::Centre => left + ((w - lw) / 2.0).round(),
                crate::scene::LabelAlign::Right => left + (w - lw).round(),
            })
            .collect();
        if scene.options.opaque_labels {
            // Each line hides what lies under its own text only
            // (FR-VIS-262): "Account Limit Reached [HighPriority]" over the
            // shorter "/SendMessage" leaves the Archived node beside it
            // visible in `exampleofastatemachineorstatechart.png`.
            let mut p = Path::new();
            let mut y = top;
            for (&lw, &x) in widths.iter().zip(&starts) {
                p.rect(Rect::new(x, y, lw.ceil(), metrics.height));
                y += metrics.height;
            }
            ops.push(DrawOp::Fill {
                path: p,
                paint: Paint::Solid(profile.paper),
            });
        }
        let mut y = top;
        for (line, &x) in lines.iter().zip(&starts) {
            ops.push(DrawOp::Text {
                origin: Point::new(x, y + metrics.ascent),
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

    /// Lays the page of a saved image out around the content (see
    /// [`crate::page`]): returns the transform from diagram to image
    /// pixels, the image size and the content scale, and draws the frame
    /// into `frame_ops`.
    #[expect(clippy::too_many_arguments, reason = "the parts of one build")]
    fn page(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        groups: &[(String, Vec<DrawOp>)],
        page_labels: &HashMap<&str, Rect>,
        layout: &mut SceneLayout,
        content: Rect,
        scale: f64,
        frame_ops: &mut Vec<DrawOp>,
    ) -> (Affine, f64, f64, f64) {
        let extent = self.extent(groups, page_labels, layout).unwrap_or(content);
        let (left, top) = (extent.left().floor(), extent.top().floor());
        let (cw, ch) = (
            (extent.right().ceil() - left).max(0.0),
            (extent.bottom().ceil() - top).max(0.0),
        );
        // A diagram whose owner is drawn as its frame (`SF=1`) has no
        // frame of its own.
        let framed =
            scene.options.frame && !scene.elements.iter().any(|e| e.content.frames_diagram);
        let (offset, page) = if framed {
            let em = TextStyle::new(profile.font_family, profile.font_size_pt).em_px();
            let tab = FrameTab::at(1.0, em);
            let x = page::FRAME_OUTSET + page::FRAME_INSET_X;
            let y = page::FRAME_OUTSET + tab.height + page::FRAME_INSET_TOP;
            let page_w = (cw + 2.0 * x)
                .max(self.frame_tab_right(scene, profile, 1.0) + 1.0 + page::FRAME_OUTSET);
            let page_h = y + ch + page::FRAME_INSET_BOTTOM + page::FRAME_OUTSET;
            (Point::new(x, y), Size::new(page_w, page_h))
        } else {
            let m = scene.options.margin.max(0.0);
            (Point::new(m, m), Size::new(cw + 2.0 * m, ch + 2.0 * m))
        };
        let k = page::content_scale(scale);
        let (width, height) = (
            page::round(page.width * scale).max(1.0),
            page::round(page.height * scale).max(1.0),
        );
        if framed {
            self.frame(scene, profile, scale, page, frame_ops);
        }
        layout.origin = Point::new(left - offset.x, top - offset.y);
        (
            Affine::translate(offset.x - left, offset.y - top).then(Affine::scale(k, k)),
            width,
            height,
            k,
        )
    }

    /// The content's extent as Enterprise Architect measures it for the
    /// page of a saved image: the elements' bounds, connector routes and
    /// labels, and text (names drawn outside their element), but not
    /// shadows or the overhang of strokes. A lifeline counts with its stem.
    /// Labels a notation counts elsewhere (`page_labels`, FR-VIS-161)
    /// count there instead of as drawn.
    fn extent(
        &self,
        groups: &[(String, Vec<DrawOp>)],
        page_labels: &HashMap<&str, Rect>,
        layout: &SceneLayout,
    ) -> Option<Rect> {
        let elements = layout
            .elements
            .iter()
            .map(|e| e.stem.map_or(e.rect, |s| e.rect.union(&s)));
        let routes = layout
            .connectors
            .iter()
            .filter(|c| !c.message)
            .flat_map(|c| {
                let route = c.points.iter().copied().fold(None, |r: Option<Rect>, p| {
                    let at = Rect::new(p.x, p.y, 0.0, 0.0);
                    Some(r.map_or(at, |r| r.union(&at)))
                });
                route.into_iter().chain(c.labels.iter().map(|l| l.rect))
            });
        let text = groups
            .iter()
            .filter(|(id, _)| !page_labels.contains_key(id.as_str()))
            .flat_map(|(_, ops)| ops.iter())
            .filter(|op| matches!(op, DrawOp::Text { .. }))
            .filter_map(|op| self.op_bounds(op));
        elements
            .chain(routes)
            .chain(text)
            .chain(page_labels.values().copied())
            .filter(|r| r.width().is_finite() && r.height().is_finite())
            .reduce(|a, b| a.union(&b))
    }

    /// The title of the frame and its style at `scale`, with the tab. The
    /// title is regular (FR-VIS-297).
    fn frame_title(
        scene: &DiagramScene,
        profile: &VisualProfile,
        scale: f64,
    ) -> (String, TextStyle, FrameTab) {
        let em = TextStyle::new(profile.font_family, profile.font_size_pt).em_px();
        let tab = FrameTab::at(scale, em);
        // An em of whole pixels: em_px() floors the size back to it.
        let style = TextStyle::new(profile.font_family, tab.em * 72.0 / 96.0);
        let kind = scene.kind.clone().unwrap_or_else(|| "class".to_owned());
        let title = if scene.name.is_empty() {
            kind
        } else {
            format!("{kind} {}", scene.name)
        };
        (title, style, tab)
    }

    /// The right side of the frame's tab at `scale`, from the image's
    /// left edge.
    fn frame_tab_right(&self, scene: &DiagramScene, profile: &VisualProfile, scale: f64) -> f64 {
        let (title, style, tab) = Self::frame_title(scene, profile, scale);
        page::round(page::FRAME_OUTSET * scale)
            + self.fonts.measure(&title, &style).round()
            + tab.after_text
    }

    /// Draws the frame of a saved image in image pixels (FR-VIS-295 to
    /// FR-VIS-299): one pixel lines 6 page pixels in from the image's
    /// edges, and the title tab in the top left corner with the diagram
    /// kind and name. `page` is the image's size at 100 percent.
    fn frame(
        &self,
        scene: &DiagramScene,
        profile: &VisualProfile,
        scale: f64,
        page: Size,
        ops: &mut Vec<DrawOp>,
    ) {
        let (title, style, tab) = Self::frame_title(scene, profile, scale);
        let metrics = self.fonts.line_metrics(&style);
        let edge = page::round(page::FRAME_OUTSET * scale);
        let right = page::round((page.width - page::FRAME_OUTSET) * scale);
        let bottom = page::round((page.height - page::FRAME_OUTSET) * scale);
        let tab_right = self.frame_tab_right(scene, profile, scale);
        let chamfer = tab.height - tab.vertical;
        // Lines run through pixel centres.
        let px = |x: f64, y: f64| Point::new(x + 0.5, y + 0.5);
        let outline = [
            px(edge, edge),
            px(tab_right, edge),
            px(tab_right, edge + tab.vertical),
            px(tab_right - chamfer, edge + tab.height),
            px(edge, edge + tab.height),
        ];
        let mut fill = Path::new();
        fill.polygon(&outline);
        ops.push(DrawOp::Fill {
            path: fill,
            paint: Paint::Solid(profile.frame.tab_fill.unwrap_or(profile.paper)),
        });
        let mut border = Path::new();
        border.rect(Rect::new(
            edge + 0.5,
            edge + 0.5,
            right - edge,
            bottom - edge,
        ));
        border.polyline(&outline[1..]);
        ops.push(DrawOp::Stroke {
            path: border,
            stroke: Stroke::solid(profile.frame.line, 1.0),
        });
        ops.push(DrawOp::Text {
            origin: Point::new(edge + tab.text_left, edge + tab.text_top + metrics.ascent),
            text: title,
            style,
            color: profile.frame.text,
        });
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
    // `activity-decision-6260.png`); Transitions show `trigger [guard]
    // /effect` in the name position (FR-UML-151), the effect on a line of
    // its own when it is longer than Enterprise Architect 17.2 keeps on one
    // line (`docs/research/vis-measurements.md`, "Connectors").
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
            behaviour.push(if c.effect.chars().count() > EFFECT_ON_ONE_LINE {
                '\n'
            } else {
                ' '
            });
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
/// pixels (FR-VIS-006); the corners of a rounded route are rounded again
/// from the moved vertices.
fn snap_route(routed: &mut oa_layout::Route, width: f64) {
    let polyline = routed
        .path
        .elements()
        .iter()
        .all(|el| matches!(el, PathEl::MoveTo(_) | PathEl::LineTo(_)));
    if !polyline && routed.corner_radius <= 0.0 {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "line widths are small integers"
    )]
    let odd = (width.round() as i64) % 2 == 1;
    let offset = if odd { 0.5 } else { 0.0 };
    let snap = |p: Point| Point::new(p.x.floor() + offset, p.y.floor() + offset);
    let points = routed.points.iter().map(|p| snap(*p)).collect();
    routed.set_points(points);
}

/// Converts drawing operations into display list items.
struct Emitter<'a> {
    fonts: &'a FontDb,
    /// Page placement and content scale of everything emitted.
    shift: Affine,
    /// The content scale: text is scaled by it.
    scale: f64,
    /// The scale of line widths: the export scale, as Enterprise
    /// Architect's pens grow with it. Each dash and gap grows by twice the
    /// added width instead (7 on and 4 off at 100 percent, 7.7 and 4.7 at
    /// 137, 9 and 6 at 200; FR-VIS-246).
    stroke_scale: f64,
    /// Text at another scale is laid out again at the scaled em (saved
    /// images) instead of scaled (the desktop canvas).
    device_text: bool,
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
            DrawOp::Stroke { path, stroke } => {
                let mut stroke = stroke.clone();
                stroke.width *= self.stroke_scale;
                let grow = 2.0 * (self.stroke_scale - 1.0);
                for d in &mut stroke.dash {
                    *d = (*d + grow).max(0.5);
                }
                self.items.push(Item::Stroke {
                    path: path.transform(self.shift),
                    stroke,
                });
            }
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
        // A saved image at another scale lays its text out again at the
        // scaled em rounded to whole pixels, from a whole pixel origin, as
        // Enterprise Architect's GDI text does (FR-VIS-304): at 137 percent
        // a 10 px em becomes 14 px, not 13.67.
        let (run, origin, s) = if self.device_text && (self.scale - 1.0).abs() > 1e-9 {
            let em = (style.em_px() * self.scale).round().max(1.0);
            let mut device = style.clone();
            device.size_pt = em * 72.0 / 96.0;
            let origin = Point::new(page::round(origin.x), page::round(origin.y));
            (self.fonts.shape(text, &device), origin, 1.0)
        } else {
            (self.fonts.shape(text, style), origin, self.scale)
        };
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
                x: g.x * s,
                y: g.y * s,
            });
        }
        self.items.push(Item::Glyphs(GlyphRun {
            origin,
            size: run.em * s,
            color,
            text: text.to_owned(),
            family: style.family.clone(),
            bold: style.bold,
            italic: style.italic,
            width: run.width * s,
            glyphs,
        }));
        if style.underline && run.width > 0.0 {
            let m = run.metrics;
            let mut p = Path::new();
            p.rect(Rect::new(
                origin.x,
                origin.y + m.underline_offset * s,
                run.width * s,
                m.underline_thickness * s,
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

/// The points a routed line is drawn through, a curve flattened, and
/// whether it is a curve.
fn drawn_points(routed: &oa_layout::Route) -> (Vec<Point>, bool) {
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
    (points, curved)
}
