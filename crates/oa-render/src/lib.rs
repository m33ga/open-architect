//! Display list construction and rendering back ends.
//!
//! Decision D-05: Rust owns rendering. This crate will turn a diagram into a
//! flat, resolution independent display list and provide the SVG and raster
//! back ends that consume it. The web view only replays the display list. The
//! renderer arrives with milestone M2.
//!
//! Layering: depends on `oa-notation`, `oa-model`, `oa-text` and `oa-geom`.
//! It must never depend on the web view or a user interface toolkit (NFR-141).

// Lower layers this crate builds on (docs/architecture.md section 3). The
// imports keep the declared dependency edges in place until real code uses
// them, so the layering check always sees the intended graph.
use oa_geom as _;
use oa_model as _;
use oa_notation as _;
use oa_text as _;

#[cfg(test)]
mod tests {
    #[test]
    fn builds_on_the_geometry_layer() {
        let canvas = oa_geom::Rect::new(0.0, 0.0, 640.0, 480.0);
        let shape = oa_geom::Rect::new(600.0, 440.0, 100.0, 100.0);
        assert!(canvas.intersects(&shape));
        assert_eq!(
            canvas.union(&shape),
            oa_geom::Rect::new(0.0, 0.0, 700.0, 540.0)
        );
    }
}
