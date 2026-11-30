//! The display list as the canvas painter receives it.
//!
//! This is a lossless projection of [`oa_render::DisplayList`] (D-05) into a
//! shape that the web view replays cheaply and that `ts-rs` can describe:
//!
//! - paths are SVG path data strings, which `Path2D` parses natively, with
//!   the coordinate precision of the SVG back end (0.001 pixel);
//! - glyph outlines are path data in thousandths of an em, y down, origin on
//!   the baseline, exactly as the SVG back end writes them;
//! - colours are CSS hex colours (`#RRGGBB` or `#RRGGBBAA`);
//! - images are `data:` URLs, which the content security policy allows.
//!
//! Every display list item maps to exactly one item here, in the same order,
//! so the painter replays what the raster and SVG back ends draw.

use oa_geom::Affine;
use oa_notation::{
    Color, LineCap as NotationCap, LineJoin as NotationJoin, Paint as NotationPaint,
};
use oa_render::{Item, path_data};
use serde::Serialize;
use ts_rs::TS;

/// A rendered diagram, ready for the canvas painter.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DisplayList {
    /// Format version of the underlying display list.
    pub version: u32,
    /// Width in pixels at 100 percent.
    pub width: f64,
    /// Height in pixels at 100 percent.
    pub height: f64,
    /// Paper colour behind the whole diagram.
    pub background: String,
    /// `false` in the Basic renderer, which draws without anti-aliasing.
    pub antialias: bool,
    /// Drawing primitives, back to front.
    pub items: Vec<DisplayItem>,
    /// Glyph outlines referenced by glyph runs: SVG path data in
    /// thousandths of an em, y down, origin on the baseline.
    pub glyphs: Vec<String>,
}

/// One drawing primitive.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum DisplayItem {
    /// Fill a path with the non-zero winding rule.
    Fill {
        /// SVG path data.
        path: String,
        /// Solid colour or linear gradient.
        paint: Paint,
    },
    /// Stroke a path.
    Stroke {
        /// SVG path data.
        path: String,
        /// Line colour.
        color: String,
        /// Line width in pixels.
        width: f64,
        /// Dash pattern (on, off, ...); empty for a solid line.
        dash: Vec<f64>,
        /// End style.
        cap: LineCap,
        /// Corner style.
        join: LineJoin,
    },
    /// Glyphs filled from their outlines.
    Glyphs {
        /// Baseline start, x.
        x: f64,
        /// Baseline start, y.
        y: f64,
        /// Em size in pixels.
        size: f64,
        /// Fill colour.
        color: String,
        /// The source text, for accessibility; never laid out.
        text: String,
        /// Glyphs with positions relative to the baseline start.
        glyphs: Vec<PlacedGlyph>,
    },
    /// A raster image scaled into a rectangle.
    Image {
        /// Left edge.
        x: f64,
        /// Top edge.
        y: f64,
        /// Width.
        width: f64,
        /// Height.
        height: f64,
        /// The image as a `data:image/png;base64,` URL.
        src: String,
    },
    /// Intersect the clip with a path until the matching `popClip`.
    PushClip {
        /// SVG path data.
        path: String,
    },
    /// Restore the clip.
    PopClip,
    /// Start an element or connector.
    BeginGroup {
        /// The scene id.
        id: String,
    },
    /// End the innermost group.
    EndGroup,
}

/// A glyph of a run.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
pub struct PlacedGlyph {
    /// Index into [`DisplayList::glyphs`].
    pub glyph: u32,
    /// Horizontal offset from the run start.
    pub x: f64,
    /// Vertical offset from the baseline (y down).
    pub y: f64,
}

/// How an area is filled.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Paint {
    /// One colour.
    Solid {
        /// The colour.
        color: String,
    },
    /// A linear gradient padded beyond its ends.
    LinearGradient {
        /// Axis start (offset 0), x.
        x0: f64,
        /// Axis start, y.
        y0: f64,
        /// Axis end (offset 1), x.
        x1: f64,
        /// Axis end, y.
        y1: f64,
        /// Colour stops in increasing offset order.
        stops: Vec<GradientStop>,
    },
}

/// A colour stop of a gradient.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct GradientStop {
    /// Position along the axis, 0 to 1.
    pub offset: f64,
    /// Colour at the position.
    pub color: String,
}

/// End style of open stroke ends; the values are the canvas `lineCap`
/// keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LineCap {
    /// Ends exactly at the end point.
    Butt,
    /// Rounded end.
    Round,
    /// Squared end extending half the width.
    Square,
}

/// Corner style of strokes; the values are the canvas `lineJoin` keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LineJoin {
    /// Sharp corner.
    Miter,
    /// Rounded corner.
    Round,
    /// Cut corner.
    Bevel,
}

fn css(color: Color) -> String {
    color.to_string()
}

impl From<&oa_render::DisplayList> for DisplayList {
    fn from(list: &oa_render::DisplayList) -> Self {
        let em = Affine::scale(1000.0, 1000.0);
        Self {
            version: list.version,
            width: list.width,
            height: list.height,
            background: css(list.background),
            antialias: list.antialias,
            items: list.items.iter().map(DisplayItem::from).collect(),
            glyphs: list
                .glyphs
                .iter()
                .map(|glyph| path_data(&glyph.outline.transform(em)))
                .collect(),
        }
    }
}

impl From<&Item> for DisplayItem {
    fn from(item: &Item) -> Self {
        match item {
            Item::Fill { path, paint } => Self::Fill {
                path: path_data(path),
                paint: paint.into(),
            },
            Item::Stroke { path, stroke } => Self::Stroke {
                path: path_data(path),
                color: css(stroke.color),
                width: stroke.width,
                dash: stroke.dash.clone(),
                cap: match stroke.cap {
                    NotationCap::Butt => LineCap::Butt,
                    NotationCap::Round => LineCap::Round,
                    NotationCap::Square => LineCap::Square,
                },
                join: match stroke.join {
                    NotationJoin::Miter => LineJoin::Miter,
                    NotationJoin::Round => LineJoin::Round,
                    NotationJoin::Bevel => LineJoin::Bevel,
                },
            },
            Item::Glyphs(run) => Self::Glyphs {
                x: run.origin.x,
                y: run.origin.y,
                size: run.size,
                color: css(run.color),
                text: run.text.clone(),
                glyphs: run
                    .glyphs
                    .iter()
                    .map(|g| PlacedGlyph {
                        glyph: g.glyph,
                        x: g.x,
                        y: g.y,
                    })
                    .collect(),
            },
            Item::Image { rect, png_base64 } => Self::Image {
                x: rect.left(),
                y: rect.top(),
                width: rect.width(),
                height: rect.height(),
                src: format!("data:image/png;base64,{png_base64}"),
            },
            Item::PushClip { path } => Self::PushClip {
                path: path_data(path),
            },
            Item::PopClip => Self::PopClip,
            Item::BeginGroup { id } => Self::BeginGroup { id: id.clone() },
            Item::EndGroup => Self::EndGroup,
        }
    }
}

impl From<&NotationPaint> for Paint {
    fn from(paint: &NotationPaint) -> Self {
        match paint {
            NotationPaint::Solid(color) => Self::Solid { color: css(*color) },
            NotationPaint::LinearGradient { start, end, stops } => Self::LinearGradient {
                x0: start.x,
                y0: start.y,
                x1: end.x,
                y1: end.y,
                stops: stops
                    .iter()
                    .map(|stop| GradientStop {
                        offset: stop.offset,
                        color: css(stop.color),
                    })
                    .collect(),
            },
        }
    }
}

/// A segment of a display list: the items before the first group, or one
/// group with its markers, keyed by the group id and its occurrence.
fn segments(items: &[DisplayItem]) -> Vec<(String, &[DisplayItem])> {
    let mut out: Vec<(String, &[DisplayItem])> = Vec::new();
    let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut start = 0;
    let mut depth = 0_usize;
    let mut key = String::new();
    for (i, item) in items.iter().enumerate() {
        match item {
            DisplayItem::BeginGroup { id } => {
                if depth == 0 {
                    if i > start {
                        out.push((key.clone(), &items[start..i]));
                    }
                    let n = seen.entry(id.as_str()).or_insert(0);
                    *n += 1;
                    key = format!("{id}#{n}");
                    start = i;
                }
                depth += 1;
            }
            DisplayItem::EndGroup => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    out.push((std::mem::take(&mut key), &items[start..=i]));
                    start = i + 1;
                }
            }
            _ => {}
        }
    }
    if start < items.len() {
        out.push((key, &items[start..]));
    }
    out
}

/// One segment of a [`DisplayPatch`].
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Segment {
    /// The canvas has this segment already, unchanged.
    Kept {
        /// The segment key: `""` for the items before the first group,
        /// else the group id and its occurrence, `id#n`.
        key: String,
    },
    /// A new or changed segment.
    Drawn {
        /// See `Kept::key`.
        key: String,
        /// Its items, group markers included.
        items: Vec<DisplayItem>,
    },
}

/// A display list as the change from one the canvas already shows: the
/// segments in drawing order, most of them kept. After a move, a resize or
/// a line edit only the changed element and the lines that follow it are
/// sent and prepared again, instead of the whole list (decision 0008).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct DisplayPatch {
    /// The model revision of the rendering the patch applies to.
    pub base: u32,
    /// Every segment, in drawing order.
    pub segments: Vec<Segment>,
}

impl DisplayList {
    /// The list without items and glyphs: its size and paper.
    #[must_use]
    pub fn clone_frame(&self) -> Self {
        Self {
            version: self.version,
            width: self.width,
            height: self.height,
            background: self.background.clone(),
            antialias: self.antialias,
            items: Vec::new(),
            glyphs: Vec::new(),
        }
    }

    /// The change from `before` to this list, or `None` when a patch would
    /// not be smaller or cannot be applied: the size, paper or anti-aliasing
    /// changed (the content moved against the origin), or glyph numbers
    /// changed meaning.
    pub fn patch_from(&self, before: &Self, base: u32) -> Option<DisplayPatch> {
        let same_frame = self.width.to_bits() == before.width.to_bits()
            && self.height.to_bits() == before.height.to_bits()
            && self.background == before.background
            && self.antialias == before.antialias
            && self.version == before.version
            && self.glyphs.starts_with(&before.glyphs);
        if !same_frame {
            return None;
        }
        let old: std::collections::HashMap<String, &[DisplayItem]> =
            segments(&before.items).into_iter().collect();
        let mut drawn = 0_usize;
        let segments: Vec<Segment> = segments(&self.items)
            .into_iter()
            .map(|(key, items)| {
                if old.get(&key).is_some_and(|o| *o == items) {
                    Segment::Kept { key }
                } else {
                    drawn += items.len();
                    Segment::Drawn {
                        key,
                        items: items.to_vec(),
                    }
                }
            })
            .collect();
        (drawn * 2 < self.items.len()).then_some(DisplayPatch { base, segments })
    }
}

#[cfg(test)]
mod tests {
    use oa_geom::{Path, Point, Rect};
    use oa_notation::{Color, GradientStop as NotationStop, LineCap, LineJoin, Paint, Stroke};
    use oa_render::{DisplayList, GlyphDef, GlyphRun, Item, PlacedGlyph};

    use super::{DisplayItem, DisplayList as WireList, Segment};

    fn square() -> Path {
        let mut path = Path::new();
        path.move_to(Point::new(1.0, 2.0));
        path.line_to(Point::new(11.5, 2.0));
        path.line_to(Point::new(11.5, 12.25));
        path.close();
        path
    }

    fn list(items: Vec<Item>, glyphs: Vec<GlyphDef>) -> DisplayList {
        DisplayList {
            version: oa_render::DISPLAY_LIST_VERSION,
            width: 100.0,
            height: 50.0,
            background: Color::rgb(255, 251, 240),
            antialias: true,
            items,
            glyphs,
        }
    }

    /// D-05: every item of the display list arrives at the painter, in order.
    #[test]
    fn items_map_one_to_one_in_order() {
        let source = list(
            vec![
                Item::BeginGroup { id: "a".into() },
                Item::PushClip { path: square() },
                Item::Fill {
                    path: square(),
                    paint: Paint::Solid(Color::rgb(0x12, 0x34, 0x56)),
                },
                Item::PopClip,
                Item::EndGroup,
            ],
            Vec::new(),
        );
        let wire = WireList::from(&source);
        assert_eq!(wire.items.len(), 5);
        assert_eq!(wire.background, "#FFFBF0");
        assert_eq!(wire.items[0], DisplayItem::BeginGroup { id: "a".into() });
        assert_eq!(
            wire.items[1],
            DisplayItem::PushClip {
                path: "M1 2 L11.5 2 L11.5 12.25 Z".into()
            }
        );
        assert_eq!(wire.items[3], DisplayItem::PopClip);
        assert_eq!(wire.items[4], DisplayItem::EndGroup);
    }

    #[test]
    fn strokes_keep_dash_cap_join_and_alpha() {
        let stroke = Stroke {
            color: Color {
                r: 1,
                g: 2,
                b: 3,
                a: 128,
            },
            width: 2.0,
            dash: vec![4.0, 2.0],
            cap: LineCap::Round,
            join: LineJoin::Bevel,
        };
        let wire = WireList::from(&list(
            vec![Item::Stroke {
                path: square(),
                stroke,
            }],
            Vec::new(),
        ));
        let json = serde_json::to_string(&wire.items[0]).unwrap();
        assert_eq!(
            json,
            r##"{"op":"stroke","path":"M1 2 L11.5 2 L11.5 12.25 Z","color":"#01020380","width":2.0,"dash":[4.0,2.0],"cap":"round","join":"bevel"}"##
        );
    }

    #[test]
    fn gradients_carry_axis_and_stops() {
        let paint = Paint::LinearGradient {
            start: Point::new(0.0, 0.0),
            end: Point::new(0.0, 40.0),
            stops: vec![
                NotationStop {
                    offset: 0.0,
                    color: Color::WHITE,
                },
                NotationStop {
                    offset: 1.0,
                    color: Color::BLACK,
                },
            ],
        };
        let wire = WireList::from(&list(
            vec![Item::Fill {
                path: square(),
                paint,
            }],
            Vec::new(),
        ));
        let json = serde_json::to_string(&wire.items[0]).unwrap();
        assert!(
            json.contains(r##""paint":{"kind":"linearGradient","x0":0.0,"y0":0.0,"x1":0.0,"y1":40.0,"stops":[{"offset":0.0,"color":"#FFFFFF"},{"offset":1.0,"color":"#000000"}]}"##),
            "{json}"
        );
    }

    /// Glyph outlines travel in thousandths of an em, like the SVG back end
    /// writes them, so the painter only scales by `size / 1000`.
    #[test]
    fn glyph_outlines_are_in_thousandths_of_an_em() {
        let mut outline = Path::new();
        outline.move_to(Point::new(0.0, -0.7));
        outline.line_to(Point::new(0.5125, 0.0));
        outline.close();
        let glyph = GlyphDef {
            font: "Test".into(),
            id: 7,
            outline,
        };
        let run = GlyphRun {
            origin: Point::new(10.0, 20.0),
            size: 12.0,
            color: Color::BLACK,
            text: "A".into(),
            family: "Test".into(),
            bold: false,
            italic: false,
            width: 6.0,
            glyphs: vec![PlacedGlyph {
                glyph: 0,
                x: 0.0,
                y: 0.0,
            }],
        };
        let wire = WireList::from(&list(vec![Item::Glyphs(run)], vec![glyph]));
        assert_eq!(wire.glyphs, vec!["M0 -700 L512.5 0 Z".to_owned()]);
        let json = serde_json::to_string(&wire.items[0]).unwrap();
        assert_eq!(
            json,
            r##"{"op":"glyphs","x":10.0,"y":20.0,"size":12.0,"color":"#000000","text":"A","glyphs":[{"glyph":0,"x":0.0,"y":0.0}]}"##
        );
    }

    #[test]
    fn images_become_data_urls() {
        let item = Item::Image {
            rect: Rect::new(1.0, 2.0, 3.0, 4.0),
            png_base64: "AAAA".into(),
        };
        let wire = WireList::from(&list(vec![item], Vec::new()));
        assert_eq!(
            wire.items[0],
            DisplayItem::Image {
                x: 1.0,
                y: 2.0,
                width: 3.0,
                height: 4.0,
                src: "data:image/png;base64,AAAA".into()
            }
        );
    }

    fn wire(groups: &[(&str, &str)]) -> WireList {
        let mut items = vec![DisplayItem::PopClip];
        for (id, path) in groups {
            items.push(DisplayItem::BeginGroup {
                id: (*id).to_owned(),
            });
            items.push(DisplayItem::PushClip {
                path: (*path).to_owned(),
            });
            items.push(DisplayItem::EndGroup);
        }
        WireList {
            version: 1,
            width: 100.0,
            height: 50.0,
            background: "#ffffff".to_owned(),
            antialias: true,
            items,
            glyphs: vec!["M0 0".to_owned()],
        }
    }

    /// Decision 0008: a patch keeps unchanged groups and sends the others.
    #[test]
    fn patches_send_only_changed_groups() {
        let before = wire(&[("a", "M0 0"), ("b", "M1 1"), ("c", "M2 2"), ("d", "M3 3")]);
        let after = wire(&[("a", "M0 0"), ("b", "M9 9"), ("c", "M2 2"), ("d", "M3 3")]);
        let patch = after.patch_from(&before, 7).unwrap();
        assert_eq!(patch.base, 7);
        let drawn: Vec<&str> = patch
            .segments
            .iter()
            .filter_map(|s| match s {
                Segment::Drawn { key, .. } => Some(key.as_str()),
                Segment::Kept { .. } => None,
            })
            .collect();
        assert_eq!(drawn, ["b#1"]);
        assert_eq!(
            patch.segments.len(),
            5,
            "the ungrouped prefix and four groups"
        );
        // A changed size moves everything against the origin: no patch.
        let mut wider = after.clone();
        wider.width = 120.0;
        assert!(wider.patch_from(&before, 7).is_none());
        // Most groups changed: the whole list is smaller to send.
        let all = wire(&[("a", "M5 5"), ("b", "M6 6"), ("c", "M7 7"), ("d", "M3 3")]);
        assert!(all.patch_from(&before, 7).is_none());
    }
}
