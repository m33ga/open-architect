//! Geometry primitives shared by every Open Architect crate.
//!
//! `oa-geom` is the lowest layer of the workspace (architecture section 3). It
//! holds plain value types for points, sizes and rectangles, and will later
//! hold paths and affine transforms. It has no dependencies on other workspace
//! crates and no knowledge of models, notation or rendering.
//!
//! Coordinates are `f64` logical units. The y axis points down, matching the
//! diagram coordinate system of the rendering back ends.

/// A position in the diagram plane.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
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
}

/// A width and height pair.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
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
}

/// An axis aligned rectangle given by its top left corner and its size.
///
/// A rectangle is normalized when its size is not negative. Constructors in
/// this module always return normalized rectangles.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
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
    fn size_area_and_emptiness() {
        assert!((Size::new(2.0, 3.5).area() - 7.0).abs() < f64::EPSILON);
        assert!(Size::ZERO.is_empty());
        assert!(Size::new(10.0, 0.0).is_empty());
        assert!(!Size::new(1.0, 1.0).is_empty());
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
    fn rect_translate_and_inflate() {
        let r = Rect::new(0.0, 0.0, 4.0, 4.0);
        assert_eq!(r.translate(1.0, -1.0), Rect::new(1.0, -1.0, 4.0, 4.0));
        assert_eq!(r.inflate(1.0), Rect::new(-1.0, -1.0, 6.0, 6.0));
        let collapsed = r.inflate(-3.0);
        assert_eq!(collapsed.size, Size::ZERO);
        assert_eq!(collapsed.center(), r.center());
    }
}
