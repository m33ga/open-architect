//! Enforcement of the crate dependency direction (NFR-140, NFR-141).
//!
//! Every workspace crate has a layer rank taken from `docs/architecture.md`
//! section 3. A crate may only depend on workspace crates of a strictly lower
//! rank, so dependencies point downward and crates of the same layer stay
//! independent. A crate that is missing from [`LAYERS`] is rejected, so a new
//! crate cannot join the workspace without being placed in the layering.
//!
//! Independently of rank, only the crates in [`WEB_VIEW_HOSTS`] may depend,
//! directly or transitively, on a web view or user interface toolkit.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use anyhow::{Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, PackageId};

/// Layer rank of every workspace crate. Lower ranks are closer to the bottom
/// of the architecture diagram.
pub(crate) const LAYERS: &[(&str, u32)] = &[
    ("oa-geom", 0),
    ("oa-text", 1),
    ("oa-model", 1),
    ("oa-repo", 2),
    ("oa-notation", 2),
    // Routing works on plain geometry (D-08) and the renderer draws routed
    // connectors, so layout sits below the renderer (docs/decisions/0001).
    ("oa-layout", 2),
    ("oa-render", 3),
    ("oa-app", 4),
    ("oa-mcp", 5),
    ("oa-cli", 6),
    ("open-architect-desktop", 6),
    // Developer tooling sits above everything and nothing may depend on it.
    ("xtask", 7),
];

/// Crates allowed to depend on a web view or user interface toolkit.
pub(crate) const WEB_VIEW_HOSTS: &[&str] = &["open-architect-desktop"];

/// Packages that count as a web view or user interface toolkit.
pub(crate) const UI_PACKAGES: &[&str] = &[
    "tauri",
    "tauri-runtime",
    "tauri-runtime-wry",
    "wry",
    "tao",
    "webview2-com",
    "webkit2gtk",
    "gtk",
    "egui",
    "eframe",
    "iced",
    "slint",
    "winit",
];

/// The part of the dependency graph that the layering rules look at.
#[derive(Debug, Default)]
pub(crate) struct Graph {
    /// For each workspace crate, the workspace crates it depends on directly
    /// (any dependency kind).
    pub(crate) direct: BTreeMap<String, BTreeSet<String>>,
    /// For each workspace crate, the names of every package it reaches
    /// through dependencies of any kind, on any target platform.
    pub(crate) reachable: BTreeMap<String, BTreeSet<String>>,
}

/// A broken layering rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Violation {
    /// A workspace crate has no entry in [`LAYERS`].
    Unranked(String),
    /// A crate depends on a crate of the same or a higher layer.
    Upward {
        /// The depending crate.
        from: String,
        /// The crate it must not depend on.
        to: String,
    },
    /// A crate outside [`WEB_VIEW_HOSTS`] reaches a user interface package.
    UiDependency {
        /// The offending workspace crate.
        krate: String,
        /// The user interface package it reaches.
        package: String,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unranked(krate) => write!(
                f,
                "`{krate}` has no layer; add it to LAYERS in xtask/src/layering.rs \
                 following docs/architecture.md"
            ),
            Self::Upward { from, to } => write!(
                f,
                "`{from}` (layer {}) must not depend on `{to}` (layer {}); dependencies \
                 must point to a lower layer",
                rank(from).unwrap_or(u32::MAX),
                rank(to).unwrap_or(u32::MAX)
            ),
            Self::UiDependency { krate, package } => write!(
                f,
                "`{krate}` depends on the user interface package `{package}`; only {} may",
                WEB_VIEW_HOSTS.join(", ")
            ),
        }
    }
}

/// Layer rank of a workspace crate.
pub(crate) fn rank(krate: &str) -> Option<u32> {
    LAYERS
        .iter()
        .find(|(name, _)| *name == krate)
        .map(|(_, rank)| *rank)
}

/// Checks a dependency graph against the layering rules.
pub(crate) fn check(graph: &Graph) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (krate, deps) in &graph.direct {
        let Some(own) = rank(krate) else {
            violations.push(Violation::Unranked(krate.clone()));
            continue;
        };
        for dep in deps {
            if rank(dep).is_none_or(|theirs| theirs >= own) {
                violations.push(Violation::Upward {
                    from: krate.clone(),
                    to: dep.clone(),
                });
            }
        }
    }
    for (krate, reachable) in &graph.reachable {
        if WEB_VIEW_HOSTS.contains(&krate.as_str()) {
            continue;
        }
        for package in reachable {
            if UI_PACKAGES.contains(&package.as_str()) {
                violations.push(Violation::UiDependency {
                    krate: krate.clone(),
                    package: package.clone(),
                });
            }
        }
    }
    violations
}

/// Builds the [`Graph`] of a workspace from `cargo metadata` output.
///
/// # Errors
///
/// Fails when the metadata has no resolved dependency graph.
pub(crate) fn graph_from_metadata(metadata: &Metadata) -> Result<Graph> {
    let resolve = metadata
        .resolve
        .as_ref()
        .context("cargo metadata returned no dependency resolution")?;
    let name_of: BTreeMap<&PackageId, &str> = metadata
        .packages
        .iter()
        .map(|package| (&package.id, package.name.as_str()))
        .collect();
    let deps_of: BTreeMap<&PackageId, Vec<&PackageId>> = resolve
        .nodes
        .iter()
        .map(|node| (&node.id, node.deps.iter().map(|dep| &dep.pkg).collect()))
        .collect();
    let members: BTreeSet<&PackageId> = metadata.workspace_members.iter().collect();

    let mut graph = Graph::default();
    for member in &members {
        let name = name_of[member].to_owned();
        let direct = deps_of
            .get(member)
            .into_iter()
            .flatten()
            .filter(|dep| members.contains(*dep))
            .map(|dep| name_of[dep].to_owned())
            .collect();

        let mut seen = BTreeSet::new();
        let mut stack = vec![*member];
        while let Some(id) = stack.pop() {
            for dep in deps_of.get(id).into_iter().flatten() {
                if seen.insert(*dep) {
                    stack.push(*dep);
                }
            }
        }
        let reachable = seen.into_iter().map(|id| name_of[id].to_owned()).collect();

        graph.direct.insert(name.clone(), direct);
        graph.reachable.insert(name, reachable);
    }
    Ok(graph)
}

/// Runs `cargo metadata` for the workspace and checks it.
///
/// # Errors
///
/// Fails when `cargo metadata` fails or any rule is broken.
pub(crate) fn check_workspace() -> Result<()> {
    let metadata = MetadataCommand::new()
        .manifest_path(crate::workspace_root().join("Cargo.toml"))
        .exec()
        .context("running cargo metadata")?;
    let violations = check(&graph_from_metadata(&metadata)?);
    if violations.is_empty() {
        return Ok(());
    }
    let list: Vec<String> = violations.iter().map(|v| format!("  - {v}")).collect();
    anyhow::bail!("crate layering violated:\n{}", list.join("\n"))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{Graph, Violation, check, check_workspace};

    fn graph(direct: &[(&str, &[&str])], reachable: &[(&str, &[&str])]) -> Graph {
        let to_map = |entries: &[(&str, &[&str])]| -> BTreeMap<String, BTreeSet<String>> {
            entries
                .iter()
                .map(|(name, deps)| {
                    (
                        (*name).to_owned(),
                        deps.iter().map(|d| (*d).to_owned()).collect(),
                    )
                })
                .collect()
        };
        Graph {
            direct: to_map(direct),
            reachable: to_map(reachable),
        }
    }

    /// NFR-140, NFR-141: the real workspace follows the architecture.
    #[test]
    fn workspace_follows_the_layering() {
        check_workspace().unwrap();
    }

    #[test]
    fn downward_dependencies_are_accepted() {
        let g = graph(
            &[("oa-app", &["oa-repo", "oa-geom"]), ("oa-cli", &["oa-mcp"])],
            &[("oa-app", &["oa-repo", "serde"])],
        );
        assert_eq!(check(&g), Vec::new());
    }

    #[test]
    fn upward_dependency_is_rejected() {
        let g = graph(&[("oa-model", &["oa-app"])], &[]);
        assert_eq!(
            check(&g),
            vec![Violation::Upward {
                from: "oa-model".to_owned(),
                to: "oa-app".to_owned(),
            }]
        );
    }

    #[test]
    fn same_layer_dependency_is_rejected() {
        let g = graph(&[("oa-notation", &["oa-layout"])], &[]);
        assert_eq!(check(&g).len(), 1);
    }

    #[test]
    fn unranked_crate_is_rejected() {
        let g = graph(&[("oa-new", &[])], &[]);
        assert_eq!(check(&g), vec![Violation::Unranked("oa-new".to_owned())]);
    }

    #[test]
    fn dependency_on_unranked_crate_is_rejected() {
        let g = graph(&[("oa-app", &["oa-new"])], &[]);
        assert_eq!(check(&g).len(), 1);
    }

    #[test]
    fn ui_dependency_outside_the_shell_is_rejected() {
        let g = graph(
            &[],
            &[
                ("oa-render", &["wry", "serde"]),
                ("open-architect-desktop", &["tauri", "wry"]),
            ],
        );
        let violations = check(&g);
        assert_eq!(
            violations,
            vec![Violation::UiDependency {
                krate: "oa-render".to_owned(),
                package: "wry".to_owned(),
            }]
        );
        assert!(violations[0].to_string().contains("open-architect-desktop"));
    }
}
