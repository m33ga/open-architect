//! Connector routing and automatic diagram layout.
//!
//! Decision D-08: routing for every line style and the automatic layout
//! algorithms are implemented in Rust on plain geometry, so they can be tested
//! without a repository. The algorithms arrive with milestone M2 and later.
//!
//! Layering: depends only on `oa-geom`.

// Lower layers this crate builds on (docs/architecture.md section 3). The
// imports keep the declared dependency edges in place until real code uses
// them, so the layering check always sees the intended graph.
use oa_geom as _;

#[cfg(test)]
mod tests {
    #[test]
    fn builds_on_the_geometry_layer() {
        let a = oa_geom::Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = oa_geom::Rect::new(30.0, 0.0, 10.0, 10.0);
        assert!(!a.intersects(&b));
        assert!((a.center().distance_to(b.center()) - 30.0).abs() < f64::EPSILON);
    }
}
