//! Command layer of Open Architect.
//!
//! Decision D-04: every change to a model is a command object executed here
//! inside a repository transaction, with validation against the notation,
//! undo history, permission checks and change events. The desktop shell, the
//! MCP server and the command line are thin adapters over this crate, so they
//! behave identically. Commands, queries and sessions arrive with milestone M1.
//!
//! Today the crate only provides [`AppInfo`], the product identity every front
//! end reports.
//!
//! Layering: depends on `oa-render`, `oa-layout`, `oa-notation`, `oa-repo`,
//! `oa-model` and `oa-geom`. It must never depend on a front end.

// Lower layers this crate builds on (docs/architecture.md section 3). The
// imports keep the declared dependency edges in place until real code uses
// them, so the layering check always sees the intended graph.
use oa_geom as _;
use oa_layout as _;
use oa_model as _;
use oa_notation as _;
use oa_render as _;
use oa_repo as _;

/// Product name shown to users.
pub const PRODUCT_NAME: &str = "Open Architect";

/// Identity of the running Open Architect build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    /// Human readable product name.
    pub name: &'static str,
    /// Semantic version of the workspace.
    pub version: &'static str,
}

impl AppInfo {
    /// Returns the identity of this build.
    pub const fn current() -> Self {
        Self {
            name: PRODUCT_NAME,
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AppInfo, PRODUCT_NAME};

    #[test]
    fn current_reports_product_name() {
        assert_eq!(AppInfo::current().name, PRODUCT_NAME);
        assert_eq!(PRODUCT_NAME, "Open Architect");
    }

    #[test]
    fn current_reports_a_semantic_version() {
        let version = AppInfo::current().version;
        let parts: Vec<&str> = version.split('.').collect();
        assert_eq!(parts.len(), 3, "version {version} is not MAJOR.MINOR.PATCH");
        for part in parts {
            assert!(
                part.parse::<u64>().is_ok(),
                "version component {part:?} of {version} is not numeric"
            );
        }
    }
}
