//! Repository access for Open Architect.
//!
//! Decision D-03: the native storage format is the baseline's SQLite project
//! file schema. This crate will define the `Repository` trait, map `oa-model`
//! types to rows, keep encoded fields behind typed accessors and preserve
//! unknown tables and columns. The implementation arrives with milestone M1.
//!
//! Layering: depends only on `oa-model` (and, through it, `oa-geom`).

// Lower layers this crate builds on (docs/architecture.md section 3). The
// imports keep the declared dependency edges in place until real code uses
// them, so the layering check always sees the intended graph.
use oa_model as _;

#[cfg(test)]
mod tests {
    #[test]
    fn crate_is_linked_into_the_workspace() {
        assert_eq!(env!("CARGO_PKG_NAME"), "oa-repo");
    }
}
