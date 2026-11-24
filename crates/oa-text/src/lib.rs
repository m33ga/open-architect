//! Font loading, text shaping and text measurement for diagram text.
//!
//! Decision D-06: Open Architect measures and shapes diagram text itself, with
//! bundled metric compatible fonts as a fallback, so that line breaks and label
//! sizes are identical on every platform. No operating system text API is used.
//! The shaping and measurement code arrives with milestone M2.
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
        let line_box = oa_geom::Rect::new(0.0, 0.0, 120.0, 14.0);
        assert!(!line_box.size.is_empty());
    }
}
