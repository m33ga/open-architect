//! Change events: what a step changed, for front ends to refresh
//! (FR-MCP-008 later builds resource notifications on these).

use serde::Serialize;

use oa_repo::ModelChange;

/// What produced a change event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// A command or batch ran.
    Execute,
    /// A step was undone.
    Undo,
    /// A step was redone.
    Redo,
}

/// One notification: a step and the items it changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChangeEvent {
    /// The step name, as shown in the undo history.
    pub step: String,
    /// What produced the event.
    pub origin: Origin,
    /// The changed items, one entry per item.
    pub changes: Vec<ModelChange>,
}

/// Identifies a subscription so it can be cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(pub(crate) u64);

/// A subscriber callback.
pub(crate) type Subscriber = Box<dyn FnMut(&ChangeEvent) + Send>;
