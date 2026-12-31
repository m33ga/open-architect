//! Hit testing against a [`SceneLayout`]: what lies under a point of the
//! diagram, which selection handle is there, and which elements a selection
//! rectangle encloses (FR-DGM-325 to FR-DGM-327, FR-VIS-101 to FR-VIS-104,
//! FR-VIS-111).
//!
//! Every answer comes from the geometry the renderer drew, so a front end
//! never repeats a geometric decision of the renderer.

use oa_geom::{Point, Rect};
use oa_layout::LabelSlot;
use serde::{Deserialize, Serialize};

use crate::layout::{ConnectorPath, ElementBox, SceneLayout};

/// One of the eight tracking handles of a selected element (FR-VIS-101).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandlePosition {
    /// Top left corner.
    TopLeft,
    /// Middle of the top edge.
    Top,
    /// Top right corner.
    TopRight,
    /// Middle of the right edge.
    Right,
    /// Bottom right corner.
    BottomRight,
    /// Middle of the bottom edge.
    Bottom,
    /// Bottom left corner.
    BottomLeft,
    /// Middle of the left edge.
    Left,
}

impl HandlePosition {
    /// All eight handles, clockwise from the top left corner.
    pub const ALL: [Self; 8] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Right,
        Self::BottomRight,
        Self::Bottom,
        Self::BottomLeft,
        Self::Left,
    ];

    /// Which edges the handle moves: `(horizontal, vertical)`, each -1 for
    /// the left or top edge, 1 for the right or bottom edge, 0 for none.
    pub const fn edges(self) -> (i8, i8) {
        match self {
            Self::TopLeft => (-1, -1),
            Self::Top => (0, -1),
            Self::TopRight => (1, -1),
            Self::Right => (1, 0),
            Self::BottomRight => (1, 1),
            Self::Bottom => (0, 1),
            Self::BottomLeft => (-1, 1),
            Self::Left => (-1, 0),
        }
    }
}

/// An end of a drawn connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineEnd {
    /// The source end.
    Source,
    /// The target end.
    Target,
}

/// What lies under a point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Hit {
    /// A tracking handle of a selected element.
    Handle {
        /// Scene id of the element.
        element: String,
        /// Which handle.
        handle: HandlePosition,
    },
    /// The end handle of a selected connector (FR-DGM-539).
    LineEnd {
        /// Scene id of the connector.
        connector: String,
        /// Which end.
        end: LineEnd,
    },
    /// A user line point of a selected connector (FR-DGM-514).
    BendPoint {
        /// Scene id of the connector.
        connector: String,
        /// Position in the connector's waypoint list.
        index: usize,
    },
    /// A connector label.
    Label {
        /// Scene id of the connector.
        connector: String,
        /// Which label.
        slot: LabelSlot,
    },
    /// The line of a connector.
    Connector {
        /// Scene id of the connector.
        connector: String,
        /// The segment of the drawn line that was hit, counted from the
        /// source.
        segment: usize,
    },
    /// An element.
    Element {
        /// Scene id of the element.
        element: String,
    },
}

/// What a hit test considers besides the geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitOptions<'a> {
    /// How far from a line or point still counts, in diagram pixels.
    pub tolerance: f64,
    /// Side of a tracking handle in diagram pixels (FR-VIS-102).
    pub handle_size: f64,
    /// Scene ids of the selected elements and connectors; their handles
    /// are hit first.
    pub selected: &'a [String],
}

/// The tracking handle squares of an element, sitting outside its border
/// (FR-VIS-101, FR-VIS-104 default "Outside").
pub fn element_handles(rect: Rect, size: f64) -> [(HandlePosition, Rect); 8] {
    let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    let (cx, cy) = (rect.center().x, rect.center().y);
    let half = size / 2.0;
    HandlePosition::ALL.map(|h| {
        let x = match h.edges().0 {
            -1 => l - size,
            1 => r,
            _ => cx - half,
        };
        let y = match h.edges().1 {
            -1 => t - size,
            1 => b,
            _ => cy - half,
        };
        (h, Rect::new(x, y, size, size))
    })
}

/// The handle square centred on a connector point (FR-VIS-111).
pub fn point_handle(p: Point, size: f64) -> Rect {
    Rect::new(p.x - size / 2.0, p.y - size / 2.0, size, size)
}

/// The distance from `p` to the segment `a..b`.
pub fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
    let ab = b - a;
    let len2 = ab.dot(ab);
    if len2 <= f64::EPSILON {
        return p.distance_to(a);
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.distance_to(a.lerp(b, t))
}

fn contains_inclusive(r: Rect, p: Point, slack: f64) -> bool {
    p.x >= r.left() - slack
        && p.x <= r.right() + slack
        && p.y >= r.top() - slack
        && p.y <= r.bottom() + slack
}

impl ConnectorPath {
    /// The segment of the drawn line nearest to `p` within `tolerance`.
    pub fn nearest_segment(&self, p: Point, tolerance: f64) -> Option<usize> {
        self.points
            .windows(2)
            .enumerate()
            .map(|(i, w)| (i, segment_distance(p, w[0], w[1])))
            .filter(|(_, d)| *d <= tolerance)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The source attach point.
    pub fn start(&self) -> Point {
        self.points.first().copied().unwrap_or_default()
    }

    /// The target attach point.
    pub fn end(&self) -> Point {
        self.points.last().copied().unwrap_or_default()
    }
}

impl SceneLayout {
    /// What lies under `p`, front most first: handles of the selection,
    /// then labels, then connector lines, then elements from the top of the
    /// z-order down.
    pub fn hit(&self, p: Point, options: &HitOptions<'_>) -> Option<Hit> {
        self.hit_handle(p, options)
            .or_else(|| self.hit_label(p))
            .or_else(|| self.hit_line(p, options.tolerance))
            .or_else(|| {
                self.element_at(p).map(|e| Hit::Element {
                    element: e.id.clone(),
                })
            })
    }

    /// The front most element whose bounds contain `p`.
    pub fn element_at(&self, p: Point) -> Option<&ElementBox> {
        self.elements.iter().rev().find(|e| {
            contains_inclusive(e.rect, p, 0.0)
                || e.stem.is_some_and(|s| contains_inclusive(s, p, 0.0))
        })
    }

    /// The front most element whose bounds contain `p`, ignoring the
    /// elements in `except` (the ones being dragged).
    pub fn element_at_except(&self, p: Point, except: &[String]) -> Option<&ElementBox> {
        self.elements
            .iter()
            .rev()
            .filter(|e| !except.contains(&e.id))
            .find(|e| {
                contains_inclusive(e.rect, p, 0.0)
                    || e.stem.is_some_and(|s| contains_inclusive(s, p, 0.0))
            })
    }

    fn hit_handle(&self, p: Point, options: &HitOptions<'_>) -> Option<Hit> {
        let slack = options.tolerance / 2.0;
        // Connectors are above elements, so their handles come first.
        for c in self.connectors.iter().rev() {
            if !options.selected.contains(&c.id) {
                continue;
            }
            for (index, w) in c.waypoints.iter().enumerate() {
                if contains_inclusive(point_handle(*w, options.handle_size), p, slack) {
                    return Some(Hit::BendPoint {
                        connector: c.id.clone(),
                        index,
                    });
                }
            }
            for (end, at) in [(LineEnd::Source, c.start()), (LineEnd::Target, c.end())] {
                if contains_inclusive(point_handle(at, options.handle_size), p, slack) {
                    return Some(Hit::LineEnd {
                        connector: c.id.clone(),
                        end,
                    });
                }
            }
        }
        for e in self.elements.iter().rev() {
            if !options.selected.contains(&e.id) {
                continue;
            }
            for (handle, r) in element_handles(e.rect, options.handle_size) {
                if contains_inclusive(r, p, slack) {
                    return Some(Hit::Handle {
                        element: e.id.clone(),
                        handle,
                    });
                }
            }
        }
        None
    }

    fn hit_label(&self, p: Point) -> Option<Hit> {
        self.connectors.iter().rev().find_map(|c| {
            c.labels
                .iter()
                .find(|l| contains_inclusive(l.rect, p, 0.0))
                .map(|l| Hit::Label {
                    connector: c.id.clone(),
                    slot: l.slot,
                })
        })
    }

    fn hit_line(&self, p: Point, tolerance: f64) -> Option<Hit> {
        self.connectors
            .iter()
            .rev()
            .filter_map(|c| {
                let segment = c.nearest_segment(p, tolerance)?;
                let w = c.points.get(segment..=segment + 1)?;
                Some((c, segment, segment_distance(p, w[0], w[1])))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(c, segment, _)| Hit::Connector {
                connector: c.id.clone(),
                segment,
            })
    }

    /// The elements lying wholly inside `rect` (FR-DGM-327), back to front.
    pub fn elements_within(&self, rect: Rect) -> Vec<String> {
        self.elements
            .iter()
            .filter(|e| {
                e.rect.left() >= rect.left()
                    && e.rect.top() >= rect.top()
                    && e.rect.right() <= rect.right()
                    && e.rect.bottom() <= rect.bottom()
            })
            .map(|e| e.id.clone())
            .collect()
    }

    /// The connectors whose whole line lies inside `rect`.
    pub fn connectors_within(&self, rect: Rect) -> Vec<String> {
        self.connectors
            .iter()
            .filter(|c| {
                !c.points.is_empty() && c.points.iter().all(|p| contains_inclusive(rect, *p, 0.0))
            })
            .map(|c| c.id.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use oa_geom::{Outline, Point, Rect, Size};
    use oa_layout::LabelSlot;

    use super::{HandlePosition, Hit, HitOptions, LineEnd, element_handles, segment_distance};
    use crate::layout::{ConnectorPath, ElementBox, LabelBox, SceneLayout};

    fn element(id: &str, rect: Rect) -> ElementBox {
        ElementBox {
            id: id.into(),
            rect,
            outline: Outline::Rect(rect),
            min_size: Size::new(10.0, 10.0),
            stem: None,
        }
    }

    fn layout() -> SceneLayout {
        let a = Rect::new(0.0, 0.0, 100.0, 60.0);
        let b = Rect::new(200.0, 0.0, 100.0, 60.0);
        // `c` overlaps `a` and is drawn after it, so it is in front.
        let c = Rect::new(50.0, 40.0, 40.0, 40.0);
        SceneLayout {
            origin: Point::new(-6.0, -6.0),
            elements: vec![element("a", a), element("b", b), element("c", c)],
            connectors: vec![ConnectorPath {
                id: "l".into(),
                source: "a".into(),
                target: "b".into(),
                points: vec![
                    Point::new(100.0, 30.0),
                    Point::new(150.0, 30.0),
                    Point::new(150.0, 10.0),
                    Point::new(200.0, 10.0),
                ],
                curved: false,
                waypoints: vec![Point::new(150.0, 30.0), Point::new(150.0, 10.0)],
                message: false,
                labels: vec![LabelBox {
                    slot: LabelSlot::MiddleTop,
                    rect: Rect::new(140.0, -20.0, 30.0, 15.0),
                }],
            }],
        }
    }

    fn options(selected: &[String]) -> HitOptions<'_> {
        HitOptions {
            tolerance: 3.0,
            handle_size: 8.0,
            selected,
        }
    }

    #[test]
    fn the_front_most_element_wins() {
        let l = layout();
        let none: [String; 0] = [];
        assert_eq!(
            l.hit(Point::new(60.0, 50.0), &options(&none)),
            Some(Hit::Element {
                element: "c".into()
            })
        );
        assert_eq!(
            l.hit(Point::new(10.0, 10.0), &options(&none)),
            Some(Hit::Element {
                element: "a".into()
            })
        );
        assert_eq!(l.hit(Point::new(500.0, 500.0), &options(&none)), None);
    }

    /// FR-DGM-499: a connector is hit within the tolerance of its line,
    /// and its labels are hit inside their boxes.
    #[test]
    fn connectors_and_labels_are_hit() {
        let l = layout();
        let none: [String; 0] = [];
        assert_eq!(
            l.hit(Point::new(125.0, 32.0), &options(&none)),
            Some(Hit::Connector {
                connector: "l".into(),
                segment: 0
            })
        );
        assert_eq!(
            l.hit(Point::new(152.0, 20.0), &options(&none)),
            Some(Hit::Connector {
                connector: "l".into(),
                segment: 1
            })
        );
        assert_eq!(l.hit(Point::new(125.0, 40.0), &options(&none)), None);
        assert_eq!(
            l.hit(Point::new(150.0, -10.0), &options(&none)),
            Some(Hit::Label {
                connector: "l".into(),
                slot: LabelSlot::MiddleTop
            })
        );
    }

    /// FR-VIS-101, FR-VIS-104: eight handles outside the border, hit only
    /// while the element is selected.
    #[test]
    fn handles_of_selected_elements() {
        let r = Rect::new(10.0, 20.0, 100.0, 50.0);
        let handles = element_handles(r, 8.0);
        assert_eq!(handles.len(), 8);
        assert_eq!(handles[0].1, Rect::new(2.0, 12.0, 8.0, 8.0));
        assert_eq!(handles[4].1, Rect::new(110.0, 70.0, 8.0, 8.0));
        assert_eq!(handles[1].1, Rect::new(56.0, 12.0, 8.0, 8.0));
        let l = layout();
        let selected = ["a".to_owned()];
        assert_eq!(
            l.hit(Point::new(104.0, 64.0), &options(&selected)),
            Some(Hit::Handle {
                element: "a".into(),
                handle: HandlePosition::BottomRight
            })
        );
        let none: [String; 0] = [];
        assert_eq!(l.hit(Point::new(104.0, 64.0), &options(&none)), None);
    }

    /// FR-VIS-111, FR-DGM-514, FR-DGM-539: a selected connector shows
    /// handles at its ends and bend points.
    #[test]
    fn handles_of_selected_connectors() {
        let l = layout();
        let selected = ["l".to_owned()];
        assert_eq!(
            l.hit(Point::new(151.0, 11.0), &options(&selected)),
            Some(Hit::BendPoint {
                connector: "l".into(),
                index: 1
            })
        );
        assert_eq!(
            l.hit(Point::new(199.0, 10.0), &options(&selected)),
            Some(Hit::LineEnd {
                connector: "l".into(),
                end: LineEnd::Target
            })
        );
    }

    /// FR-DGM-327: the selection rectangle selects wholly enclosed elements.
    #[test]
    fn rubber_band_selects_enclosed_elements() {
        let l = layout();
        assert_eq!(
            l.elements_within(Rect::new(-1.0, -1.0, 102.0, 82.0)),
            vec!["a".to_owned(), "c".to_owned()]
        );
        assert_eq!(
            l.elements_within(Rect::new(0.0, 0.0, 50.0, 50.0)),
            Vec::<String>::new()
        );
        assert_eq!(
            l.connectors_within(Rect::new(90.0, 0.0, 120.0, 40.0)),
            vec!["l".to_owned()]
        );
    }

    #[test]
    fn segment_distance_is_euclidean() {
        let d = segment_distance(
            Point::new(5.0, 5.0),
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
        );
        assert!((d - 5.0).abs() < 1e-9);
        let end = segment_distance(
            Point::new(13.0, 4.0),
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
        );
        assert!((end - 5.0).abs() < 1e-9);
    }

    /// A lifeline is picked on its stem as well as its head, but not
    /// beside the stem.
    #[test]
    fn lifeline_stem_picks_the_lifeline() {
        let mut l = layout();
        let mut lifeline = element("ll", Rect::new(400.0, 0.0, 90.0, 50.0));
        lifeline.stem = Some(Rect::new(439.0, 50.0, 12.0, 300.0));
        l.elements.push(lifeline);
        assert_eq!(l.element_at(Point::new(445.0, 200.0)).unwrap().id, "ll");
        assert_eq!(
            l.element_at_except(Point::new(441.0, 340.0), &[])
                .unwrap()
                .id,
            "ll"
        );
        assert!(l.element_at(Point::new(470.0, 200.0)).is_none());
    }
}
