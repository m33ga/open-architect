//! Repository access for Open Architect.
//!
//! Decision D-03: the native storage format is the baseline's SQLite project
//! file schema (EA schema release 1558, `docs/research/repository-schema.md`).
//! The crate offers three traits and one implementation:
//!
//! - [`ModelRead`]: typed queries over packages, elements, features,
//!   connectors, diagrams, tagged values, stereotypes and constraints, plus
//!   search and the integrity check.
//! - [`ModelWrite`]: typed inserts, minimal updates and cascading deletes,
//!   only available inside a transaction.
//! - [`Repository`]: atomic transactions that return a recorded
//!   [`ChangeSet`], and [`Repository::apply`] to undo or redo one exactly.
//! - [`SqliteRepository`]: `.qea` and `.qeax` files.
//!
//! Encoded columns are mapped through the `oa-model` codecs, and an update
//! only writes columns whose value changed, so unknown tables, columns, rows
//! and style keys are preserved (FR-REPO-144, NFR-024, NFR-025).
//!
//! Layering: depends only on `oa-model` (and, through it, `oa-geom`).

mod api;
mod changes;
mod error;
mod integrity;
mod read;
mod rows;
mod search;
mod sql;
mod store;
mod write;
pub mod xref;

pub use api::{ElementSummary, ModelRead, ModelWrite, Repository};
pub use changes::{ChangeKind, ChangeSet, ItemRef, ModelChange};
pub use error::{Error, ItemKind, Result};
pub use integrity::{Action, CheckKind, Finding, IntegrityReport, RECOVERED_PACKAGE};
pub use search::{ProjectStats, SearchHit, SearchKind, SearchQuery};
pub use store::{CREATED_BY_KEY, OA_SEED_SQL, OpenMode, SCHEMA_SQL, SEED_SQL, SqliteRepository};
pub use xref::{
    CrossReference, StoredPartition, StoredTimeline, StoredTransition, partitions, timeline,
    unbraced,
};
