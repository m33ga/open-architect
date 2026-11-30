//! The MCP evaluation suite (FR-MCP-092): modeling tasks given to a model
//! connected over MCP, and a scorer that checks the resulting project.
//!
//! The tasks live in `crates/oa-mcp/eval/tasks.json`. A run gives each
//! task's prompt to a model connected to `open-architect mcp <task>.qea
//! --create` and then scores the project file with [`score`] (the
//! `mcp_eval` example does both halves that need no external service:
//! listing the tasks and scoring projects). This crate never calls a model
//! itself.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use oa_app::{ConnectorDetails, Ref, SearchKind, SearchQuery, Session};

/// One check of a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "check", rename_all = "snake_case", deny_unknown_fields)]
pub enum Check {
    /// An element of a type with a name exists (anywhere).
    Element {
        /// Element type (stored name).
        #[serde(rename = "type")]
        element_type: String,
        /// Name.
        name: String,
    },
    /// An element is abstract.
    Abstract {
        /// Element name.
        element: String,
    },
    /// An element has an attribute, optionally of a type.
    Attribute {
        /// Element name.
        element: String,
        /// Attribute name.
        name: String,
        /// Attribute type, case insensitive.
        #[serde(default, rename = "type")]
        type_name: Option<String>,
    },
    /// An element has an operation.
    Operation {
        /// Element name.
        element: String,
        /// Operation name.
        name: String,
    },
    /// A connector of a type joins two elements; for Aggregation the
    /// aggregation kind of the whole end can be required.
    Connector {
        /// Connector type (stored name, `Realisation` for realization).
        #[serde(rename = "type")]
        connector_type: String,
        /// Source element name.
        source: String,
        /// Target element name.
        target: String,
        /// `shared` or `composite` at the target, for aggregations.
        #[serde(default)]
        aggregation: Option<String>,
        /// Multiplicity required at the target end.
        #[serde(default)]
        target_multiplicity: Option<String>,
    },
    /// At least `at_least` elements of a type whose names start with
    /// `prefix` exist (tasks that code mode solves in one script).
    Count {
        /// Element type (stored name).
        #[serde(rename = "type")]
        element_type: String,
        /// Name prefix.
        prefix: String,
        /// How many at least.
        at_least: usize,
    },
    /// A diagram of a type exists and shows the named elements, without
    /// overlapping objects.
    Diagram {
        /// Diagram type (stored name, `Logical` for class diagrams).
        #[serde(rename = "type")]
        diagram_type: String,
        /// Elements it must show.
        #[serde(default)]
        shows: Vec<String>,
    },
}

/// A task of the suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// Identifier.
    pub id: String,
    /// The request given to the model.
    pub prompt: String,
    /// What the resulting project must contain.
    pub checks: Vec<Check>,
}

/// The result of one check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckResult {
    /// The check.
    pub check: Check,
    /// `true` when it passed.
    pub passed: bool,
}

/// The score of one task.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Score {
    /// Task identifier.
    pub task: String,
    /// Passed checks divided by all checks, 0 to 1.
    pub score: f64,
    /// Every check with its result.
    pub checks: Vec<CheckResult>,
}

/// The built-in tasks.
///
/// # Errors
///
/// Fails only if the embedded task file is malformed, which the tests
/// rule out.
pub fn tasks() -> Result<Vec<Task>, serde_json::Error> {
    serde_json::from_str(include_str!("../eval/tasks.json"))
}

fn elements_named(session: &Session, name: &str) -> Vec<oa_app::ElementDetails> {
    let query = SearchQuery {
        text: name.to_owned(),
        kinds: vec![SearchKind::Element],
        limit: 1000,
        ..SearchQuery::default()
    };
    session
        .query()
        .search(&query)
        .unwrap_or_default()
        .into_iter()
        .filter(|h| h.name.eq_ignore_ascii_case(name))
        .filter_map(|h| session.query().element(&Ref::Guid(h.guid)).ok())
        .collect()
}

fn connector_matches(
    c: &ConnectorDetails,
    connector_type: &str,
    source: &str,
    target: &str,
    aggregation: Option<&str>,
    target_multiplicity: Option<&str>,
) -> bool {
    c.connector_type.eq_ignore_ascii_case(connector_type)
        && c.source.element.name.eq_ignore_ascii_case(source)
        && c.target.element.name.eq_ignore_ascii_case(target)
        && aggregation.is_none_or(|a| {
            let kind = match c.target.aggregation {
                oa_model::Aggregation::Shared => "shared",
                oa_model::Aggregation::Composite => "composite",
                _ => "none",
            };
            kind.eq_ignore_ascii_case(a)
        })
        && target_multiplicity.is_none_or(|m| c.target.multiplicity == m)
}

fn run_check(session: &Session, check: &Check) -> bool {
    match check {
        Check::Element { element_type, name } => elements_named(session, name)
            .iter()
            .any(|e| e.summary.item_type.eq_ignore_ascii_case(element_type)),
        Check::Count {
            element_type,
            prefix,
            at_least,
        } => {
            let query = SearchQuery {
                text: prefix.clone(),
                kinds: vec![SearchKind::Element],
                limit: 100_000,
                ..SearchQuery::default()
            };
            let hits = session.query().search(&query).unwrap_or_default();
            let count = hits
                .iter()
                .filter(|h| h.name.starts_with(prefix.as_str()))
                .filter(|h| h.item_type.eq_ignore_ascii_case(element_type))
                .count();
            count >= *at_least
        }
        Check::Abstract { element } => elements_named(session, element)
            .iter()
            .any(|e| e.is_abstract),
        Check::Attribute {
            element,
            name,
            type_name,
        } => elements_named(session, element).iter().any(|e| {
            e.attributes.iter().any(|a| {
                a.name.eq_ignore_ascii_case(name)
                    && type_name
                        .as_ref()
                        .is_none_or(|t| a.type_name.eq_ignore_ascii_case(t))
            })
        }),
        Check::Operation { element, name } => elements_named(session, element).iter().any(|e| {
            e.operations
                .iter()
                .any(|o| o.name.eq_ignore_ascii_case(name))
        }),
        Check::Connector {
            connector_type,
            source,
            target,
            aggregation,
            target_multiplicity,
        } => elements_named(session, source).iter().any(|e| {
            e.connectors.iter().any(|l| {
                session
                    .query()
                    .connector(&Ref::Guid(l.guid.clone()))
                    .is_ok_and(|c| {
                        connector_matches(
                            &c,
                            connector_type,
                            source,
                            target,
                            aggregation.as_deref(),
                            target_multiplicity.as_deref(),
                        )
                    })
            })
        }),
        Check::Diagram {
            diagram_type,
            shows,
        } => session
            .query()
            .diagrams()
            .unwrap_or_default()
            .iter()
            .any(|d| {
                if !d.item_type.eq_ignore_ascii_case(diagram_type) {
                    return false;
                }
                let Ok(details) = session.query().diagram(&Ref::Guid(d.guid.clone())) else {
                    return false;
                };
                let names: HashSet<String> = details
                    .objects
                    .iter()
                    .map(|o| o.element.name.to_ascii_lowercase())
                    .collect();
                let objects = &details.objects;
                let overlapping = objects.iter().enumerate().any(|(i, a)| {
                    objects[i + 1..].iter().any(|b| {
                        a.x < b.x + b.width
                            && b.x < a.x + a.width
                            && a.y < b.y + b.height
                            && b.y < a.y + a.height
                    })
                });
                !overlapping
                    && shows
                        .iter()
                        .all(|s| names.contains(&s.to_ascii_lowercase()))
            }),
    }
}

/// Scores the project a model produced for `task`.
pub fn score(session: &Session, task: &Task) -> Score {
    let checks: Vec<CheckResult> = task
        .checks
        .iter()
        .map(|check| CheckResult {
            passed: run_check(session, check),
            check: check.clone(),
        })
        .collect();
    let passed = checks.iter().filter(|c| c.passed).count();
    #[expect(clippy::cast_precision_loss, reason = "check counts are small")]
    let score = if checks.is_empty() {
        0.0
    } else {
        passed as f64 / checks.len() as f64
    };
    Score {
        task: task.id.clone(),
        score,
        checks,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use oa_model::{ConnectorType, DiagramType, ElementType};

    use super::{Check, tasks};

    /// FR-MCP-092: at least 30 tasks, unique ids, checks that name types
    /// the metamodel knows.
    #[test]
    fn fr_mcp_092_suite_has_thirty_valid_tasks() {
        let tasks = tasks().unwrap();
        assert!(tasks.len() >= 30, "{}", tasks.len());
        let ids: HashSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.len(), tasks.len(), "ids are unique");
        for t in &tasks {
            assert!(!t.checks.is_empty(), "{}", t.id);
            assert!(t.prompt.len() > 40, "{}", t.id);
            for c in &t.checks {
                match c {
                    Check::Count { element_type, .. } => {
                        assert!(!ElementType::parse(element_type).is_other(), "{}", t.id);
                    }
                    Check::Element { element_type, .. } => {
                        assert!(!ElementType::parse(element_type).is_other(), "{}", t.id);
                    }
                    Check::Connector { connector_type, .. } => {
                        assert!(!ConnectorType::parse(connector_type).is_other(), "{}", t.id);
                    }
                    Check::Diagram { diagram_type, .. } => {
                        assert!(!DiagramType::parse(diagram_type).is_other(), "{}", t.id);
                    }
                    _ => {}
                }
            }
        }
    }
}
