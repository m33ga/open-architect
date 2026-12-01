//! The MCP activity log (FR-MCP-103): every tool call with time, client,
//! tool, a summary of the arguments, the result status, the duration and
//! the model items it changed. The headless server prints each entry to
//! standard error; the desktop application shows the same entries in its
//! Agents panel through a listener.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

/// Entries kept in memory.
const CAPACITY: usize = 1000;
/// Longest argument summary.
const SUMMARY: usize = 160;
/// Most changed items kept per entry.
const ITEMS: usize = 200;

/// A model item a call created or changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActivityItem {
    /// `element`, `connector`, `diagram` or `package`.
    pub kind: String,
    /// GUID.
    pub id: String,
}

/// One tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Activity {
    /// Sequence number, from 1.
    pub seq: u64,
    /// Start time, milliseconds since the Unix epoch.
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
    /// Items the call created or changed.
    pub items: Vec<ActivityItem>,
}

impl Activity {
    /// The entry as one log line.
    pub fn line(&self) -> String {
        let secs = self.time / 1000 % 86_400;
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

/// A finished call, as the server reports it.
#[derive(Debug, Clone)]
pub struct Call<'a> {
    /// Client name.
    pub client: &'a str,
    /// Tool name.
    pub tool: &'a str,
    /// Arguments.
    pub arguments: &'a serde_json::Value,
    /// Start time.
    pub started: SystemTime,
    /// Duration.
    pub elapsed: Duration,
    /// Error message of a failed call.
    pub error: Option<&'a str>,
    /// Items created or changed.
    pub affected: Vec<ActivityItem>,
}

type Listener = Arc<dyn Fn(&Activity) + Send + Sync>;

#[derive(Default)]
struct Inner {
    entries: VecDeque<Activity>,
    next: u64,
    listeners: Vec<Listener>,
}

/// A shared, bounded activity log.
#[derive(Clone, Default)]
pub struct ActivityLog {
    inner: Arc<Mutex<Inner>>,
    echo: bool,
}

impl std::fmt::Debug for ActivityLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActivityLog")
            .field("echo", &self.echo)
            .finish_non_exhaustive()
    }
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
            inner: Arc::default(),
            echo,
        }
    }

    /// Calls `listener` with every new entry.
    pub fn listen(&self, listener: impl Fn(&Activity) + Send + Sync + 'static) {
        self.lock().listeners.push(Arc::new(listener));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records a finished call.
    pub fn record(&self, call: Call<'_>) {
        let mut items = call.affected;
        items.truncate(ITEMS);
        let (entry, listeners) = {
            let mut inner = self.lock();
            inner.next += 1;
            let entry = Activity {
                seq: inner.next,
                time: call
                    .started
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX)),
                client: call.client.to_owned(),
                tool: call.tool.to_owned(),
                arguments: summarize(call.arguments),
                ok: call.error.is_none(),
                error: call.error.map(str::to_owned),
                millis: u64::try_from(call.elapsed.as_millis()).unwrap_or(u64::MAX),
                items,
            };
            if inner.entries.len() == CAPACITY {
                inner.entries.pop_front();
            }
            inner.entries.push_back(entry.clone());
            (entry, inner.listeners.clone())
        };
        if self.echo {
            eprintln!("oa-mcp: {}", entry.line());
        }
        for listener in listeners {
            listener(&entry);
        }
    }

    /// The entries, oldest first.
    pub fn entries(&self) -> Vec<Activity> {
        self.lock().entries.iter().cloned().collect()
    }

    /// Forgets the entries (the panel's "clear").
    pub fn clear(&self) {
        self.lock().entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, UNIX_EPOCH};

    use super::{ActivityItem, ActivityLog, Call, summarize};

    /// FR-MCP-103: calls are logged in order with status and duration.
    #[test]
    fn fr_mcp_103_calls_are_logged_in_order() {
        let log = ActivityLog::new(false);
        let heard = Arc::new(Mutex::new(Vec::new()));
        {
            let heard = heard.clone();
            log.listen(move |a| heard.lock().unwrap().push(a.seq));
        }
        let at = UNIX_EPOCH + Duration::from_secs(3600 + 61);
        let call = |tool, args, error| Call {
            client: "claude",
            tool,
            arguments: args,
            started: at,
            elapsed: Duration::from_millis(5),
            error,
            affected: vec![ActivityItem {
                kind: "element".to_owned(),
                id: "{A}".to_owned(),
            }],
        };
        let (empty, item) = (
            serde_json::json!({}),
            serde_json::json!({"item": "Model/A"}),
        );
        log.record(call("project_info", &empty, None));
        log.record(call("element_delete", &item, Some("not found")));
        let entries = log.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].tool, "project_info");
        assert_eq!(entries[0].items[0].id, "{A}");
        assert!(!entries[1].ok);
        assert_eq!(
            entries[1].line(),
            "01:01:01 element_delete error 5ms client=claude: not found"
        );
        assert_eq!(*heard.lock().unwrap(), vec![1, 2]);
        log.clear();
        assert_eq!(log.entries().len(), 0);
        let big = serde_json::json!({ "text": "x".repeat(500) });
        assert!(summarize(&big).ends_with("..."));
    }
}
