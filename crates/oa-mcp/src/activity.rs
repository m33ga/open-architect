//! The MCP activity log (FR-MCP-103): every tool call with time, client,
//! tool, a summary of the arguments, the result status and the duration.
//! The headless server prints each entry to standard error; the desktop
//! application shows the same entries in its activity panel.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

/// Entries kept in memory.
const CAPACITY: usize = 1000;
/// Longest argument summary.
const SUMMARY: usize = 160;

/// One tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Activity {
    /// Start time, seconds since the Unix epoch.
    pub time: u64,
    /// Client name from the initialization, when known.
    pub client: String,
    /// Tool name.
    pub tool: String,
    /// Arguments, shortened.
    pub arguments: String,
    /// `true` when the call succeeded.
    pub ok: bool,
    /// Error message of a failed call.
    pub error: Option<String>,
    /// Duration in milliseconds.
    pub millis: u64,
}

impl Activity {
    /// The entry as one log line.
    pub fn line(&self) -> String {
        let secs = self.time % 86_400;
        let mut line = format!(
            "{:02}:{:02}:{:02} {} {} {}ms",
            secs / 3600,
            secs / 60 % 60,
            secs % 60,
            self.tool,
            if self.ok { "ok" } else { "error" },
            self.millis
        );
        if !self.client.is_empty() {
            let _ = write!(line, " client={}", self.client);
        }
        if let Some(e) = &self.error {
            let _ = write!(line, ": {e}");
        }
        line
    }
}

/// A shared, bounded activity log.
#[derive(Debug, Clone, Default)]
pub struct ActivityLog {
    entries: Arc<Mutex<VecDeque<Activity>>>,
    echo: bool,
}

/// Shortens a JSON argument object for the log.
pub(crate) fn summarize(arguments: &serde_json::Value) -> String {
    let text = arguments.to_string();
    if text.chars().count() <= SUMMARY {
        return text;
    }
    let mut short: String = text.chars().take(SUMMARY).collect();
    short.push_str("...");
    short
}

impl ActivityLog {
    /// A log; with `echo`, every entry is also printed to standard error.
    pub fn new(echo: bool) -> Self {
        Self {
            entries: Arc::default(),
            echo,
        }
    }

    /// Records a finished call.
    pub fn record(
        &self,
        client: &str,
        tool: &str,
        arguments: &serde_json::Value,
        started: SystemTime,
        elapsed: Duration,
        error: Option<&str>,
    ) {
        let entry = Activity {
            time: started
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs()),
            client: client.to_owned(),
            tool: tool.to_owned(),
            arguments: summarize(arguments),
            ok: error.is_none(),
            error: error.map(str::to_owned),
            millis: u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
        };
        if self.echo {
            eprintln!("oa-mcp: {}", entry.line());
        }
        if let Ok(mut entries) = self.entries.lock() {
            if entries.len() == CAPACITY {
                entries.pop_front();
            }
            entries.push_back(entry);
        }
    }

    /// The entries, oldest first.
    pub fn entries(&self) -> Vec<Activity> {
        self.entries
            .lock()
            .map_or_else(|_| Vec::new(), |e| e.iter().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::{ActivityLog, summarize};

    /// FR-MCP-103: calls are logged in order with status and duration.
    #[test]
    fn fr_mcp_103_calls_are_logged_in_order() {
        let log = ActivityLog::new(false);
        let at = UNIX_EPOCH + Duration::from_secs(3600 + 61);
        log.record(
            "claude",
            "project_info",
            &serde_json::json!({}),
            at,
            Duration::from_millis(3),
            None,
        );
        log.record(
            "claude",
            "element_delete",
            &serde_json::json!({"item": "Model/A"}),
            at,
            Duration::from_millis(5),
            Some("not found"),
        );
        let entries = log.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].tool, "project_info");
        assert!(!entries[1].ok);
        assert_eq!(
            entries[1].line(),
            "01:01:01 element_delete error 5ms client=claude: not found"
        );
        let big = serde_json::json!({ "text": "x".repeat(500) });
        assert!(summarize(&big).ends_with("..."));
    }
}
