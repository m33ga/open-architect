//! The undo history: named steps holding recorded change sets (NFR-022).

use std::collections::VecDeque;

use oa_repo::ChangeSet;

/// Default number of undo steps kept; NFR-022 asks for at least 1,000.
pub const DEFAULT_HISTORY_LIMIT: usize = 10_000;

/// One undoable step.
#[derive(Debug, Clone)]
pub(crate) struct Step {
    pub(crate) name: String,
    pub(crate) changes: ChangeSet,
}

/// Undo and redo stacks.
#[derive(Debug)]
pub(crate) struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    limit: usize,
}

impl History {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Records a new step; the redo stack is discarded and the oldest step
    /// dropped beyond the limit.
    pub(crate) fn record(&mut self, step: Step) {
        self.redo.clear();
        self.undo.push_back(step);
        while self.undo.len() > self.limit {
            self.undo.pop_front();
        }
    }

    pub(crate) fn peek_undo(&self) -> Option<&Step> {
        self.undo.back()
    }

    pub(crate) fn peek_redo(&self) -> Option<&Step> {
        self.redo.last()
    }

    /// Moves the newest step to the redo stack.
    pub(crate) fn undone(&mut self) {
        if let Some(step) = self.undo.pop_back() {
            self.redo.push(step);
        }
    }

    /// Moves the newest redo step back to the undo stack.
    pub(crate) fn redone(&mut self) {
        if let Some(step) = self.redo.pop() {
            self.undo.push_back(step);
        }
    }

    pub(crate) fn undo_names(&self) -> Vec<String> {
        self.undo.iter().rev().map(|s| s.name.clone()).collect()
    }

    pub(crate) fn redo_names(&self) -> Vec<String> {
        self.redo.iter().rev().map(|s| s.name.clone()).collect()
    }

    pub(crate) fn set_limit(&mut self, limit: usize) {
        self.limit = limit.max(1);
        while self.undo.len() > self.limit {
            self.undo.pop_front();
        }
    }
}
