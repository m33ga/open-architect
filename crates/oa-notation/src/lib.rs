//! Metamodel registry of Open Architect.
//!
//! Decision D-07: notation is data, not code. This crate will hold the
//! registry of element, connector and diagram types, connection rules,
//! toolbox pages, default sizes and shape definitions, with the built-in UML
//! notation loaded through the same mechanism as profiles and MDG
//! technologies. The registry arrives with milestone M2.
//!
//! Layering: depends only on `oa-model` and `oa-geom`.

// Lower layers this crate builds on (docs/architecture.md section 3). The
// imports keep the declared dependency edges in place until real code uses
// them, so the layering check always sees the intended graph.
use oa_geom as _;
use oa_model as _;

#[cfg(test)]
mod tests {
    #[test]
    fn builds_on_the_geometry_layer() {
        let default_size = oa_geom::Size::new(90.0, 70.0);
        assert!((default_size.area() - 6300.0).abs() < f64::EPSILON);
    }
}
