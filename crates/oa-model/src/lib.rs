//! Domain types and identifiers of an Open Architect model.
//!
//! This crate will hold the typed domain objects (packages, elements,
//! connectors, diagrams and their identifiers) that every other layer works
//! with. Storage encodings stay in `oa-repo` (decision D-03). The types arrive
//! with milestone M1.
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
        let bounds = oa_geom::Rect::new(10.0, 10.0, 90.0, 60.0);
        assert!(bounds.contains(bounds.center()));
    }
}
