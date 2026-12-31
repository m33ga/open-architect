//! Connector notation: line patterns and end markers (Table VIS-T5,
//! FR-VIS-242 to FR-VIS-253).

use oa_geom::{Path, Point, Rect};
use serde::{Deserialize, Serialize};

use crate::{Color, ConnectorKind, DrawOp, LineJoin, Paint, Stroke, VisualProfile};

/// Line pattern of a connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinePattern {
    /// Continuous line.
    Solid,
    /// Dashed line (FR-VIS-246).
    Dashed,
}

/// An end marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndMarker {
    /// No marker.
    None,
    /// Two strokes forming an open arrowhead (FR-VIS-243).
    OpenArrow,
    /// A closed arrowhead filled with the line colour.
    FilledArrow,
    /// A closed triangle filled with the profile's marker fill
    /// (Generalization, Realization; FR-VIS-245).
    HollowTriangle,
    /// A diamond filled with the profile's marker fill (Aggregation;
    /// FR-VIS-244).
    HollowDiamond,
    /// A diamond filled with the line colour (Composition; FR-VIS-244).
    FilledDiamond,
    /// A hollow diamond with an open arrowhead pointing at it from beyond
    /// its far corner: an Aggregation navigable toward the whole.
    HollowDiamondArrow,
    /// A filled diamond with an open arrowhead beyond it: a Composition
    /// navigable toward the whole.
    FilledDiamondArrow,
    /// A circle with a plus (Nesting; FR-VIS-250).
    CirclePlus,
    /// A small cross near a non-navigable end.
    Cross,
}

impl EndMarker {
    /// Every marker that draws something.
    pub const ALL: [Self; 9] = [
        Self::OpenArrow,
        Self::FilledArrow,
        Self::HollowTriangle,
        Self::HollowDiamond,
        Self::FilledDiamond,
        Self::HollowDiamondArrow,
        Self::FilledDiamondArrow,
        Self::CirclePlus,
        Self::Cross,
    ];
}

/// Navigability direction of a connector (FR-UML-300).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// No direction.
    #[default]
    Unspecified,
    /// Source to target.
    SourceToTarget,
    /// Target to source.
    TargetToSource,
    /// Both ways.
    BiDirectional,
}

/// Navigability of one association end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Navigability {
    /// Not specified.
    #[default]
    Unspecified,
    /// Navigable.
    Navigable,
    /// Non-navigable; drawn as a cross when enabled.
    NonNavigable,
}

/// Connector options of a diagram or user.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectorOptions {
    /// Draw Aggregation and Composition diamonds at the source end
    /// (FR-VIS-240).
    pub aggregations_reversed: bool,
    /// Draw an arrowhead on Use connectors (FR-VIS-252).
    pub show_uses_arrowheads: bool,
    /// Draw a cross at non-navigable association ends.
    pub show_non_navigable: bool,
}

/// The built-in definition of a connector type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectorTypeDef {
    /// Kind.
    pub kind: ConnectorKind,
    /// Display name.
    pub name: &'static str,
    /// Line pattern.
    pub pattern: LinePattern,
    /// Marker at the source end.
    pub source: EndMarker,
    /// Marker at the target end.
    pub target: EndMarker,
    /// Keyword shown as a stereotype label, without guillemets.
    pub keyword: Option<&'static str>,
}

impl ConnectorTypeDef {
    /// The definition of a connector kind (Table VIS-T5).
    pub const fn of(kind: ConnectorKind) -> Self {
        use ConnectorKind as K;
        use EndMarker as M;
        use LinePattern as P;
        let (name, pattern, target, keyword) = match kind {
            K::Association => ("Association", P::Solid, M::None, None),
            K::Aggregation => ("Aggregation", P::Solid, M::HollowDiamond, None),
            K::Composition => ("Composition", P::Solid, M::FilledDiamond, None),
            K::Generalization => ("Generalization", P::Solid, M::HollowTriangle, None),
            K::Realization => ("Realization", P::Dashed, M::HollowTriangle, None),
            K::Dependency => ("Dependency", P::Dashed, M::OpenArrow, None),
            K::Usage => ("Usage", P::Dashed, M::OpenArrow, Some("use")),
            K::Abstraction => ("Abstraction", P::Dashed, M::OpenArrow, Some("abstraction")),
            K::PackageImport => ("Package Import", P::Dashed, M::OpenArrow, Some("import")),
            K::PackageMerge => ("Package Merge", P::Dashed, M::OpenArrow, Some("merge")),
            K::Trace => ("Trace", P::Dashed, M::OpenArrow, Some("trace")),
            K::Nesting => ("Nesting", P::Solid, M::CirclePlus, None),
            K::NoteLink => ("Note Link", P::Dashed, M::None, None),
            K::InformationFlow => ("Information Flow", P::Dashed, M::OpenArrow, Some("flow")),
            K::Include => ("Include", P::Dashed, M::OpenArrow, Some("include")),
            K::Extend => ("Extend", P::Dashed, M::OpenArrow, Some("extend")),
            K::Use => ("Use", P::Solid, M::None, None),
            K::CommunicationPath => ("Communication Path", P::Solid, M::None, None),
            K::Deployment => ("Deployment", P::Dashed, M::OpenArrow, Some("deploy")),
            K::Manifest => ("Manifest", P::Dashed, M::OpenArrow, Some("manifest")),
            K::Delegate => ("Delegate", P::Solid, M::OpenArrow, Some("delegate")),
            K::Flow => ("Flow", P::Solid, M::OpenArrow, None),
            K::InterruptFlow => ("Interrupt Flow", P::Solid, M::OpenArrow, None),
            K::Assembly => ("Assembly", P::Solid, M::None, None),
            K::Connector => ("Connector", P::Solid, M::None, None),
            K::RoleBinding => ("Role Binding", P::Dashed, M::OpenArrow, None),
            K::Represents => ("Represents", P::Dashed, M::OpenArrow, Some("represents")),
            K::Occurrence => ("Occurrence", P::Dashed, M::OpenArrow, Some("occurrence")),
            K::Extension => ("Extension", P::Solid, M::FilledArrow, None),
        };
        Self {
            kind,
            name,
            pattern,
            source: M::None,
            target,
            keyword,
        }
    }

    /// The markers at the source and target ends for a connector with the
    /// given direction and end navigability (FR-VIS-240, FR-VIS-252,
    /// FR-VIS-253).
    pub fn end_markers(
        &self,
        direction: Direction,
        navigability: (Navigability, Navigability),
        options: &ConnectorOptions,
    ) -> (EndMarker, EndMarker) {
        let (mut source, mut target) = (self.source, self.target);
        match self.kind {
            ConnectorKind::Association => {
                let to_target = matches!(
                    direction,
                    Direction::SourceToTarget | Direction::BiDirectional
                ) || navigability.1 == Navigability::Navigable;
                let to_source = matches!(
                    direction,
                    Direction::TargetToSource | Direction::BiDirectional
                ) || navigability.0 == Navigability::Navigable;
                if to_target {
                    target = EndMarker::OpenArrow;
                }
                if to_source {
                    source = EndMarker::OpenArrow;
                }
                if options.show_non_navigable {
                    if navigability.0 == Navigability::NonNavigable {
                        source = EndMarker::Cross;
                    }
                    if navigability.1 == Navigability::NonNavigable {
                        target = EndMarker::Cross;
                    }
                }
            }
            ConnectorKind::Aggregation | ConnectorKind::Composition => {
                // Enterprise Architect 17.2 draws an arrowhead at an end
                // that is navigable and that the direction points to: at
                // the part for the form its automation writes (Destination
                // -> Source, source navigable; the example model's
                // `Activity and Object Flow Breakdown`), and beyond the
                // diamond at the whole for the form its editor writes
                // (Source -> Destination, target navigable; `Order
                // Management Hierarchy`), but none for a navigable end the
                // direction leaves (`Automotive Domain Breakdown`).
                let toward = |forward: bool| {
                    direction == Direction::BiDirectional
                        || direction
                            == if forward {
                                Direction::SourceToTarget
                            } else {
                                Direction::TargetToSource
                            }
                };
                if toward(false) && navigability.0 == Navigability::Navigable {
                    source = EndMarker::OpenArrow;
                }
                if toward(true) && navigability.1 == Navigability::Navigable {
                    target = match target {
                        EndMarker::HollowDiamond => EndMarker::HollowDiamondArrow,
                        EndMarker::FilledDiamond => EndMarker::FilledDiamondArrow,
                        other => other,
                    };
                }
                if options.aggregations_reversed {
                    std::mem::swap(&mut source, &mut target);
                }
            }
            ConnectorKind::Use if options.show_uses_arrowheads => {
                target = EndMarker::OpenArrow;
            }
            _ => {}
        }
        (source, target)
    }
}

/// Size of a hollow triangle: 16 px long and 12 px across in Enterprise
/// Architect 17.2's exports at 100 percent (22 and 16 at 137 percent).
const TRIANGLE_LENGTH: f64 = 16.0;
const TRIANGLE_HALF_WIDTH: f64 = 6.0;
/// Diamond size (FR-VIS-244): 19 px long and 10 px across at 100 percent
/// (26 and 14 at 137 percent).
const DIAMOND_LENGTH: f64 = 19.0;
const DIAMOND_HALF_WIDTH: f64 = 5.0;
/// Nesting circle diameter (FR-VIS-250).
const NESTING_DIAMETER: f64 = 18.0;
/// Distance of the non-navigable cross from the end.
const CROSS_DISTANCE: f64 = 10.0;
const CROSS_HALF: f64 = 4.0;

/// Drawing operations of an end marker whose tip lies at `tip` with the line
/// arriving along the unit vector `dir` (pointing into the element).
#[expect(clippy::too_many_lines, reason = "one arm per marker reads best")]
pub fn marker_ops(
    marker: EndMarker,
    tip: Point,
    dir: Point,
    color: Color,
    width: f64,
    profile: &VisualProfile,
) -> Vec<DrawOp> {
    let back = -dir;
    let side = dir.perp();
    let stroke = Stroke {
        join: LineJoin::Miter,
        ..Stroke::solid(color, width)
    };
    let paper = Paint::Solid(profile.paper);
    let hollow = Paint::Solid(profile.marker_fill);
    let line_fill = Paint::Solid(color);
    let closed = |points: &[Point]| {
        let mut p = Path::new();
        p.polygon(points);
        p
    };
    match marker {
        EndMarker::None => Vec::new(),
        EndMarker::OpenArrow | EndMarker::FilledArrow => {
            let base = tip + back * profile.arrow_length;
            let w1 = base + side * profile.arrow_half_width;
            let w2 = base - side * profile.arrow_half_width;
            if marker == EndMarker::OpenArrow {
                let mut p = Path::new();
                p.move_to(w1).line_to(tip).line_to(w2);
                vec![DrawOp::Stroke { path: p, stroke }]
            } else {
                let p = closed(&[tip, w1, w2]);
                vec![
                    DrawOp::Fill {
                        path: p.clone(),
                        paint: line_fill,
                    },
                    DrawOp::Stroke { path: p, stroke },
                ]
            }
        }
        EndMarker::HollowTriangle => {
            let base = tip + back * TRIANGLE_LENGTH;
            let p = closed(&[
                tip,
                base + side * TRIANGLE_HALF_WIDTH,
                base - side * TRIANGLE_HALF_WIDTH,
            ]);
            vec![
                DrawOp::Fill {
                    path: p.clone(),
                    paint: hollow,
                },
                DrawOp::Stroke { path: p, stroke },
            ]
        }
        EndMarker::HollowDiamondArrow | EndMarker::FilledDiamondArrow => {
            let diamond = if marker == EndMarker::HollowDiamondArrow {
                EndMarker::HollowDiamond
            } else {
                EndMarker::FilledDiamond
            };
            let mut ops = marker_ops(diamond, tip, dir, color, width, profile);
            let beyond = tip + back * DIAMOND_LENGTH;
            ops.extend(marker_ops(
                EndMarker::OpenArrow,
                beyond,
                dir,
                color,
                width,
                profile,
            ));
            ops
        }
        EndMarker::HollowDiamond | EndMarker::FilledDiamond => {
            let mid = tip + back * (DIAMOND_LENGTH / 2.0);
            let p = closed(&[
                tip,
                mid + side * DIAMOND_HALF_WIDTH,
                tip + back * DIAMOND_LENGTH,
                mid - side * DIAMOND_HALF_WIDTH,
            ]);
            let fill = if marker == EndMarker::FilledDiamond {
                line_fill
            } else {
                hollow
            };
            vec![
                DrawOp::Fill {
                    path: p.clone(),
                    paint: fill,
                },
                DrawOp::Stroke { path: p, stroke },
            ]
        }
        EndMarker::CirclePlus => {
            let r = NESTING_DIAMETER / 2.0;
            let c = tip + back * r;
            let mut circle = Path::new();
            circle.ellipse(Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r));
            let mut plus = circle.clone();
            plus.move_to(c + dir * r)
                .line_to(c - dir * r)
                .move_to(c + side * r)
                .line_to(c - side * r);
            vec![
                DrawOp::Fill {
                    path: circle,
                    paint: paper,
                },
                DrawOp::Stroke { path: plus, stroke },
            ]
        }
        EndMarker::Cross => {
            let c = tip + back * CROSS_DISTANCE;
            let (a, b) = (
                (dir + side).normalize() * CROSS_HALF * std::f64::consts::SQRT_2,
                (dir - side).normalize() * CROSS_HALF * std::f64::consts::SQRT_2,
            );
            let mut p = Path::new();
            p.move_to(c - a)
                .line_to(c + a)
                .move_to(c - b)
                .line_to(c + b);
            vec![DrawOp::Stroke { path: p, stroke }]
        }
    }
}

#[cfg(test)]
mod tests {
    use oa_geom::Point;

    use super::{
        ConnectorOptions, ConnectorTypeDef, Direction, EndMarker, LinePattern, Navigability,
        marker_ops,
    };
    use crate::{Color, ConnectorKind, DrawOp, ProfileId, VisualProfile};

    #[test]
    fn fr_vis_242_table_vis_t5_patterns_and_markers() {
        let def = ConnectorTypeDef::of;
        assert_eq!(def(ConnectorKind::Realization).pattern, LinePattern::Dashed);
        assert_eq!(
            def(ConnectorKind::Realization).target,
            EndMarker::HollowTriangle
        );
        assert_eq!(
            def(ConnectorKind::Composition).target,
            EndMarker::FilledDiamond
        );
        assert_eq!(def(ConnectorKind::Nesting).target, EndMarker::CirclePlus);
        assert_eq!(def(ConnectorKind::NoteLink).pattern, LinePattern::Dashed);
        assert_eq!(def(ConnectorKind::Include).keyword, Some("include"));
        assert_eq!(def(ConnectorKind::PackageImport).keyword, Some("import"));
        for kind in ConnectorKind::ALL {
            assert_eq!(def(kind).kind, kind);
        }
    }

    #[test]
    fn fr_vis_253_association_arrows_follow_direction() {
        let def = ConnectorTypeDef::of(ConnectorKind::Association);
        let o = ConnectorOptions::default();
        let none = (Navigability::Unspecified, Navigability::Unspecified);
        assert_eq!(
            def.end_markers(Direction::Unspecified, none, &o),
            (EndMarker::None, EndMarker::None)
        );
        assert_eq!(
            def.end_markers(Direction::SourceToTarget, none, &o),
            (EndMarker::None, EndMarker::OpenArrow)
        );
        assert_eq!(
            def.end_markers(Direction::BiDirectional, none, &o),
            (EndMarker::OpenArrow, EndMarker::OpenArrow)
        );
        let o = ConnectorOptions {
            show_non_navigable: true,
            ..ConnectorOptions::default()
        };
        let nav = (Navigability::NonNavigable, Navigability::Navigable);
        assert_eq!(
            def.end_markers(Direction::Unspecified, nav, &o),
            (EndMarker::Cross, EndMarker::OpenArrow)
        );
    }

    #[test]
    fn aggregation_arrowheads_need_a_navigable_end_the_direction_points_to() {
        let def = ConnectorTypeDef::of(ConnectorKind::Composition);
        let o = ConnectorOptions::default();
        let none = (Navigability::Unspecified, Navigability::Unspecified);
        let part = (Navigability::Navigable, Navigability::Unspecified);
        let whole = (Navigability::NonNavigable, Navigability::Navigable);
        assert_eq!(
            def.end_markers(Direction::SourceToTarget, none, &o),
            (EndMarker::None, EndMarker::FilledDiamond)
        );
        // The form Enterprise Architect's automation writes.
        assert_eq!(
            def.end_markers(Direction::TargetToSource, part, &o),
            (EndMarker::OpenArrow, EndMarker::FilledDiamond)
        );
        // A navigable part the direction leaves.
        assert_eq!(
            def.end_markers(Direction::SourceToTarget, part, &o),
            (EndMarker::None, EndMarker::FilledDiamond)
        );
        // The form its editor writes: the arrowhead beyond the diamond.
        assert_eq!(
            def.end_markers(Direction::SourceToTarget, whole, &o),
            (EndMarker::None, EndMarker::FilledDiamondArrow)
        );
    }

    #[test]
    fn fr_vis_240_aggregations_reversed() {
        let def = ConnectorTypeDef::of(ConnectorKind::Aggregation);
        let o = ConnectorOptions {
            aggregations_reversed: true,
            ..ConnectorOptions::default()
        };
        let none = (Navigability::Unspecified, Navigability::Unspecified);
        assert_eq!(
            def.end_markers(Direction::Unspecified, none, &o),
            (EndMarker::HollowDiamond, EndMarker::None)
        );
    }

    #[test]
    fn fr_vis_252_uses_arrowheads_option() {
        let def = ConnectorTypeDef::of(ConnectorKind::Use);
        let none = (Navigability::Unspecified, Navigability::Unspecified);
        let on = ConnectorOptions {
            show_uses_arrowheads: true,
            ..ConnectorOptions::default()
        };
        assert_eq!(
            def.end_markers(Direction::Unspecified, none, &ConnectorOptions::default())
                .1,
            EndMarker::None
        );
        assert_eq!(
            def.end_markers(Direction::Unspecified, none, &on).1,
            EndMarker::OpenArrow
        );
    }

    #[test]
    fn fr_vis_243_open_arrow_geometry() {
        let p = VisualProfile::get(ProfileId::Classic);
        let ops = marker_ops(
            EndMarker::OpenArrow,
            Point::new(100.0, 50.0),
            Point::new(1.0, 0.0),
            Color::BLACK,
            1.0,
            &p,
        );
        let DrawOp::Stroke { path, .. } = &ops[0] else {
            panic!("open arrow is a stroke");
        };
        let b = path.bounds().unwrap();
        assert!((b.left() - 85.0).abs() < 1e-9);
        assert!((b.height() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn fr_vis_244_diamond_is_nineteen_by_ten() {
        let p = VisualProfile::get(ProfileId::Classic);
        let ops = marker_ops(
            EndMarker::FilledDiamond,
            Point::new(100.0, 50.0),
            Point::new(1.0, 0.0),
            Color::BLACK,
            1.0,
            &p,
        );
        let DrawOp::Fill { path, .. } = &ops[0] else {
            panic!("diamond is filled");
        };
        let b = path.bounds().unwrap();
        assert!((b.width() - 19.0).abs() < 1e-9);
        assert!((b.height() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn fr_vis_245_hollow_markers_use_the_marker_fill() {
        let p = VisualProfile::get(ProfileId::Standard);
        assert_eq!(p.marker_fill, Color::hex(0xFC_F2E3));
        for marker in [EndMarker::HollowTriangle, EndMarker::HollowDiamond] {
            let ops = marker_ops(
                marker,
                Point::ORIGIN,
                Point::new(0.0, 1.0),
                Color::BLACK,
                1.0,
                &p,
            );
            let DrawOp::Fill { paint, .. } = &ops[0] else {
                panic!("{marker:?} is filled");
            };
            assert_eq!(paint.base_color(), p.marker_fill);
        }
    }
}
