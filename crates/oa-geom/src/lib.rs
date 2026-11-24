//! Geometry primitives shared by every Open Architect crate.
//!
//! `oa-geom` is the lowest layer of the workspace (architecture section 3). It
//! holds plain value types for points, sizes and rectangles, affine
//! transforms ([`Affine`]), paths ([`Path`]) and the outlines that connectors
//! attach to ([`Outline`]). It has no dependencies on other workspace crates
//! and no knowledge of models, notation or rendering.
//!
//! Coordinates are `f64` logical units (pixels at 100 percent zoom). The y
//! axis points down, matching the diagram coordinate system of the rendering
//! back ends. Angles are radians, measured clockwise on screen because y
//! grows downwards.

mod intersect;
mod outline;
mod path;
mod transform;

use std::ops::{Add, Mul, Neg, Sub};

use serde::{Deserialize, Serialize};

pub use intersect::{segment_intersection, segment_rect_intersection};
pub use outline::Outline;
pub use path::{Path, PathEl};
pub use transform::Affine;

/// A position in the diagram plane. Also used as a 2D vector.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(from = "[f64; 2]", into = "[f64; 2]")]
#[must_use]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate, growing downwards.
    pub y: f64,
}

impl Point {
    /// The origin `(0, 0)`.
    pub const ORIGIN: Self = Self { x: 0.0, y: 0.0 };

    /// Creates a point from its coordinates.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns this point moved by `dx` and `dy`.
    pub fn translate(self, dx: f64, dy: f64) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }

    /// Euclidean distance to `other`.
    pub fn distance_to(self, other: Self) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }

    /// Length of this point taken as a vector.
    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    /// This vector scaled to length 1, or the zero vector when it has no
    /// length.
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len <= f64::EPSILON {
            Self::ORIGIN
        } else {
            Self::new(self.x / len, self.y / len)
        }
    }

    /// The vector rotated by 90 degrees (clockwise on screen).
    pub fn perp(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// Dot product with `other`.
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// Z component of the cross product with `other`.
    pub fn cross(self, other: Self) -> f64 {
        self.x * other.y - self.y * other.x
    }

    /// Linear interpolation towards `other`; `t = 0` is `self`.
    pub fn lerp(self, other: Self, t: f64) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }

    /// Mid-point between `self` and `other`.
    pub fn midpoint(self, other: Self) -> Self {
        self.lerp(other, 0.5)
    }
}

impl From<[f64; 2]> for Point {
    fn from([x, y]: [f64; 2]) -> Self {
        Self::new(x, y)
    }
}

impl From<Point> for [f64; 2] {
    fn from(p: Point) -> Self {
        [p.x, p.y]
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f64> for Point {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

/// A width and height pair.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[must_use]
pub struct Size {
    /// Horizontal extent.
    pub width: f64,
    /// Vertical extent.
    pub height: f64,
}

impl Size {
    /// The empty size `(0, 0)`.
    pub const ZERO: Self = Self {
        width: 0.0,
        height: 0.0,
    };

    /// Creates a size from its extents.
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// Area covered by this size.
    pub fn area(self) -> f64 {
        self.width * self.height
    }

    /// Returns `true` when either extent is zero or negative.
    pub fn is_empty(self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    /// The component-wise maximum of two sizes.
    pub fn max(self, other: Self) -> Self {
        Self::new(self.width.max(other.width), self.height.max(other.height))
    }
}

/// An axis aligned rectangle given by its top left corner and its size.
///
/// A rectangle is normalized when its size is not negative. Constructors in
/// this module always return normalized rectangles.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(from = "RectRepr", into = "RectRepr")]
#[must_use]
pub struct Rect {
    /// Top left corner.
    pub origin: Point,
    /// Extent from the origin.
    pub size: Size,
}

impl Rect {
    /// Creates a rectangle from its left, top, width and height, normalizing a
    /// negative width or height.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self::from_points(Point::new(x, y), Point::new(x + width, y + height))
    }

    /// Creates the smallest rectangle that contains both corner points.
    pub fn from_points(a: Point, b: Point) -> Self {
        let left = a.x.min(b.x);
        let top = a.y.min(b.y);
        Self {
            origin: Point::new(left, top),
            size: Size::new((a.x - b.x).abs(), (a.y - b.y).abs()),
        }
    }

    /// The smallest rectangle containing every point, or `None` for an empty
    /// iterator.
    pub fn bounding(points: impl IntoIterator<Item = Point>) -> Option<Self> {
        let mut iter = points.into_iter();
        let first = iter.next()?;
        let (mut min, mut max) = (first, first);
        for p in iter {
            min = Point::new(min.x.min(p.x), min.y.min(p.y));
            max = Point::new(max.x.max(p.x), max.y.max(p.y));
        }
        Some(Self::from_points(min, max))
    }

    /// Left edge.
    pub fn left(&self) -> f64 {
        self.origin.x
    }

    /// Top edge.
    pub fn top(&self) -> f64 {
        self.origin.y
    }

    /// Right edge.
    pub fn right(&self) -> f64 {
        self.origin.x + self.size.width
    }

    /// Bottom edge.
    pub fn bottom(&self) -> f64 {
        self.origin.y + self.size.height
    }

    /// Width.
    pub fn width(&self) -> f64 {
        self.size.width
    }

    /// Height.
    pub fn height(&self) -> f64 {
        self.size.height
    }

    /// Centre point.
    pub fn center(&self) -> Point {
        Point::new(
            self.origin.x + self.size.width / 2.0,
            self.origin.y + self.size.height / 2.0,
        )
    }

    /// Returns `true` when `point` lies inside or on the border.
    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.left()
            && point.x <= self.right()
            && point.y >= self.top()
            && point.y <= self.bottom()
    }

    /// Returns `true` when the two rectangles share interior area. Rectangles
    /// that only touch along an edge do not intersect.
    pub fn intersects(&self, other: &Self) -> bool {
        self.left() < other.right()
            && other.left() < self.right()
            && self.top() < other.bottom()
            && other.top() < self.bottom()
    }

    /// The smallest rectangle containing both rectangles.
    pub fn union(&self, other: &Self) -> Self {
        Self::from_points(
            Point::new(self.left().min(other.left()), self.top().min(other.top())),
            Point::new(
                self.right().max(other.right()),
                self.bottom().max(other.bottom()),
            ),
        )
    }

    /// Returns this rectangle moved by `dx` and `dy`.
    pub fn translate(&self, dx: f64, dy: f64) -> Self {
        Self {
            origin: self.origin.translate(dx, dy),
            size: self.size,
        }
    }

    /// Returns this rectangle grown by `amount` on every side. A negative
    /// amount shrinks it; the size never becomes negative.
    pub fn inflate(&self, amount: f64) -> Self {
        let width = (self.size.width + 2.0 * amount).max(0.0);
        let height = (self.size.height + 2.0 * amount).max(0.0);
        let center = self.center();
        Self {
            origin: Point::new(center.x - width / 2.0, center.y - height / 2.0),
            size: Size::new(width, height),
        }
    }

    /// The four corners clockwise from the top left.
    pub fn corners(&self) -> [Point; 4] {
        [
            Point::new(self.left(), self.top()),
            Point::new(self.right(), self.top()),
            Point::new(self.right(), self.bottom()),
            Point::new(self.left(), self.bottom()),
        ]
    }
}

/// Serialized form of a [`Rect`]: `{"x", "y", "width", "height"}`.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct RectRepr {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl From<RectRepr> for Rect {
    fn from(r: RectRepr) -> Self {
        Self::new(r.x, r.y, r.width, r.height)
    }
}

impl From<Rect> for RectRepr {
    fn from(r: Rect) -> Self {
        Self {
            x: r.left(),
            y: r.top(),
            width: r.width(),
            height: r.height(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Point, Rect, Size};

    #[test]
    fn point_translate_and_distance() {
        let p = Point::new(1.0, 2.0).translate(3.0, 2.0);
        assert_eq!(p, Point::new(4.0, 4.0));
        assert!((Point::ORIGIN.distance_to(Point::new(3.0, 4.0)) - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn point_vector_operations() {
        let v = Point::new(3.0, 4.0);
        assert!((v.length() - 5.0).abs() < 1e-12);
        assert!((v.normalize().length() - 1.0).abs() < 1e-12);
        assert_eq!(Point::ORIGIN.normalize(), Point::ORIGIN);
        assert_eq!(v.perp(), Point::new(-4.0, 3.0));
        assert!((v.dot(v.perp())).abs() < 1e-12);
        assert_eq!(v + v, v * 2.0);
        assert_eq!(v - v, Point::ORIGIN);
        assert_eq!(-v, Point::new(-3.0, -4.0));
        assert_eq!(Point::ORIGIN.midpoint(v), Point::new(1.5, 2.0));
    }

    #[test]
    fn size_area_and_emptiness() {
        assert!((Size::new(2.0, 3.5).area() - 7.0).abs() < f64::EPSILON);
        assert!(Size::ZERO.is_empty());
        assert!(Size::new(10.0, 0.0).is_empty());
        assert!(!Size::new(1.0, 1.0).is_empty());
        assert_eq!(
            Size::new(1.0, 5.0).max(Size::new(3.0, 2.0)),
            Size::new(3.0, 5.0)
        );
    }

    #[test]
    fn rect_new_normalizes_negative_extents() {
        let r = Rect::new(10.0, 10.0, -4.0, -6.0);
        assert_eq!(r, Rect::new(6.0, 4.0, 4.0, 6.0));
        assert!((r.right() - 10.0).abs() < f64::EPSILON);
        assert!((r.bottom() - 10.0).abs() < f64::EPSILON);
    }

    #[test]
    fn rect_edges_and_center() {
        let r = Rect::new(1.0, 2.0, 4.0, 6.0);
        assert!((r.left() - 1.0).abs() < f64::EPSILON);
        assert!((r.top() - 2.0).abs() < f64::EPSILON);
        assert!((r.right() - 5.0).abs() < f64::EPSILON);
        assert!((r.bottom() - 8.0).abs() < f64::EPSILON);
        assert_eq!(r.center(), Point::new(3.0, 5.0));
    }

    #[test]
    fn rect_contains_includes_border() {
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(r.contains(Point::new(0.0, 0.0)));
        assert!(r.contains(Point::new(10.0, 10.0)));
        assert!(r.contains(Point::new(5.0, 5.0)));
        assert!(!r.contains(Point::new(10.1, 5.0)));
    }

    #[test]
    fn rect_intersection_excludes_touching_edges() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(a.intersects(&Rect::new(5.0, 5.0, 10.0, 10.0)));
        assert!(!a.intersects(&Rect::new(10.0, 0.0, 5.0, 5.0)));
        assert!(!a.intersects(&Rect::new(20.0, 20.0, 1.0, 1.0)));
    }

    #[test]
    fn rect_union_covers_both() {
        let u = Rect::new(0.0, 0.0, 2.0, 2.0).union(&Rect::new(5.0, -1.0, 1.0, 1.0));
        assert_eq!(u, Rect::new(0.0, -1.0, 6.0, 3.0));
    }

    #[test]
    fn rect_bounding_of_points() {
        assert_eq!(Rect::bounding([]), None);
        let r = Rect::bounding([
            Point::new(3.0, 1.0),
            Point::new(-1.0, 4.0),
            Point::new(2.0, 2.0),
        ]);
        assert_eq!(r, Some(Rect::new(-1.0, 1.0, 4.0, 3.0)));
    }

    #[test]
    fn rect_translate_and_inflate() {
        let r = Rect::new(0.0, 0.0, 4.0, 4.0);
        assert_eq!(r.translate(1.0, -1.0), Rect::new(1.0, -1.0, 4.0, 4.0));
        assert_eq!(r.inflate(1.0), Rect::new(-1.0, -1.0, 6.0, 6.0));
        let collapsed = r.inflate(-3.0);
        assert_eq!(collapsed.size, Size::ZERO);
        assert_eq!(collapsed.center(), r.center());
    }
}
