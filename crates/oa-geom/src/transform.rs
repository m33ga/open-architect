//! Two-dimensional affine transforms.

use serde::{Deserialize, Serialize};

use crate::Point;

/// An affine transform in SVG matrix order `[a, b, c, d, e, f]`:
/// `x' = a*x + c*y + e`, `y' = b*x + d*y + f`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[must_use]
pub struct Affine(pub [f64; 6]);

impl Default for Affine {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Affine {
    /// The identity transform.
    pub const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// A translation by `dx`, `dy`.
    pub const fn translate(dx: f64, dy: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, dx, dy])
    }

    /// A scale about the origin.
    pub const fn scale(sx: f64, sy: f64) -> Self {
        Self([sx, 0.0, 0.0, sy, 0.0, 0.0])
    }

    /// A rotation about the origin by `angle` radians (clockwise on screen).
    pub fn rotate(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self([c, s, -s, c, 0.0, 0.0])
    }

    /// A horizontal skew: `x' = x + kx * y`. A negative `kx` slants upright
    /// glyphs to the right on screen (synthetic italic).
    pub const fn skew_x(kx: f64) -> Self {
        Self([1.0, 0.0, kx, 1.0, 0.0, 0.0])
    }

    /// Returns the transform that applies `self` first and then `next`.
    pub fn then(self, next: Self) -> Self {
        let [a1, b1, c1, d1, e1, f1] = self.0;
        let [a2, b2, c2, d2, e2, f2] = next.0;
        Self([
            a2 * a1 + c2 * b1,
            b2 * a1 + d2 * b1,
            a2 * c1 + c2 * d1,
            b2 * c1 + d2 * d1,
            a2 * e1 + c2 * f1 + e2,
            b2 * e1 + d2 * f1 + f2,
        ])
    }

    /// Applies the transform to a point.
    #[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
    pub fn apply(self, p: Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        Point::new(a * p.x + c * p.y + e, b * p.x + d * p.y + f)
    }

    /// The determinant of the linear part.
    pub fn determinant(self) -> f64 {
        let [a, b, c, d, _, _] = self.0;
        a * d - b * c
    }

    /// The inverse transform, or `None` when the transform is singular.
    #[expect(clippy::many_single_char_names, reason = "conventional geometry names")]
    pub fn invert(self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() < 1e-12 {
            return None;
        }
        let [a, b, c, d, e, f] = self.0;
        let inv = 1.0 / det;
        Some(Self([
            d * inv,
            -b * inv,
            -c * inv,
            a * inv,
            (c * f - d * e) * inv,
            (b * e - a * f) * inv,
        ]))
    }

    /// Returns `true` for the identity transform.
    pub fn is_identity(self) -> bool {
        self == Self::IDENTITY
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Affine;
    use crate::Point;

    fn close(a: Point, b: Point) -> bool {
        a.distance_to(b) < 1e-6
    }

    #[test]
    fn composition_order_is_first_then_next() {
        let t = Affine::translate(10.0, 0.0).then(Affine::scale(2.0, 2.0));
        assert!(close(t.apply(Point::new(1.0, 1.0)), Point::new(22.0, 2.0)));
    }

    #[test]
    fn rotation_quarter_turn() {
        let p = Affine::rotate(std::f64::consts::FRAC_PI_2).apply(Point::new(1.0, 0.0));
        assert!(close(p, Point::new(0.0, 1.0)));
    }

    #[test]
    fn singular_transform_has_no_inverse() {
        assert!(Affine::scale(0.0, 1.0).invert().is_none());
        assert!(Affine::IDENTITY.is_identity());
    }

    proptest! {
        #[test]
        fn inverse_round_trips(
            sx in 0.1f64..10.0, sy in 0.1f64..10.0, angle in -3.0f64..3.0,
            dx in -100.0f64..100.0, dy in -100.0f64..100.0, kx in -1.0f64..1.0,
            px in -1000.0f64..1000.0, py in -1000.0f64..1000.0,
        ) {
            let t = Affine::scale(sx, sy)
                .then(Affine::skew_x(kx))
                .then(Affine::rotate(angle))
                .then(Affine::translate(dx, dy));
            let inv = t.invert().expect("non-singular");
            let p = Point::new(px, py);
            prop_assert!(close(inv.apply(t.apply(p)), p));
        }
    }
}
