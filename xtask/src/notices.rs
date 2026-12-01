//! `cargo xtask notices`: the third party notices shipped with every
//! installer and shown in the application's About dialog
//! (docs/decisions/0011).
//!
//! One plain text file in three parts: the bundled fonts with their licence
//! texts, the JavaScript packages compiled into the front end (the
//! production dependency tree of `apps/desktop`), and the Rust crates of
//! the desktop executable, which `cargo about` collects with their licence
//! texts (`packaging/notices/`). It is generated, never edited: a release
//! build always writes it from the dependency graph it was built from.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::check::{ensure_node_modules, npm};
use crate::workspace_root;

/// File name of the notices inside an installation.
pub(crate) const FILE_NAME: &str = "THIRD-PARTY-NOTICES.txt";

/// `cargo xtask notices --out FILE`.
pub(crate) fn run(out: Option<PathBuf>) -> Result<()> {
    let root = workspace_root();
    let out = match out {
        Some(out) => out,
        None => crate::showcase::target_dir(&root)?.join(FILE_NAME),
    };
    generate(&root, &out)?;
    println!("third party notices written to {}", out.display());
    Ok(())
}

/// Writes the notices to `out`.
pub(crate) fn generate(root: &Path, out: &Path) -> Result<()> {
    let mut text = String::from(
        "Open Architect is licensed under the Apache License, Version 2.0\n\
         (LICENSE.txt). It includes the third party material listed below, each under\n\
         its own licence.\n",
    );
    text.push_str(&section("1. Fonts"));
    text.push_str(&fonts(root)?);
    text.push_str(&section("2. JavaScript packages of the user interface"));
    text.push_str(&javascript(&root.join("apps").join("desktop"))?);
    text.push_str(&section("3. Rust crates"));
    text.push_str(&rust(root)?);
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    std::fs::write(out, normalise(&text)).with_context(|| format!("writing {}", out.display()))
}

fn section(title: &str) -> String {
    let rule = "=".repeat(80);
    format!("\n{rule}\n{title}\n{rule}\n\n")
}

/// Line endings and trailing spaces as one convention, whatever the
/// sources use.
fn normalise(text: &str) -> String {
    let mut out: String = text
        .replace("\r\n", "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    out.push('\n');
    out
}

fn fonts(root: &Path) -> Result<String> {
    let dir = root.join("crates").join("oa-text").join("fonts");
    let mut licences: Vec<PathBuf> = std::fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("LICENSE-"))
                && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt"))
        })
        .collect();
    licences.sort();
    if licences.is_empty() {
        bail!("no font licence files (LICENSE-*.txt) in {}", dir.display());
    }
    let mut text = String::from(
        "Diagram text uses these fonts, compiled into the program, when the original\n\
         font of a diagram is not installed. Details: THIRD_PARTY_LICENSES.md in the\n\
         source repository.\n",
    );
    for licence in licences {
        let name = licence
            .file_stem()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("LICENSE-"))
            .unwrap_or("font");
        let body = std::fs::read_to_string(&licence)
            .with_context(|| format!("reading {}", licence.display()))?;
        let _ = write!(text, "\n--- {name} ---\n\n{body}\n");
    }
    Ok(text)
}

/// A JavaScript package in the shipped front end.
#[derive(Debug, PartialEq, Eq)]
struct Package {
    name: String,
    version: String,
    path: Option<PathBuf>,
}

/// The production dependency tree of `npm ls --omit=dev --all --json
/// --long`, without extraneous packages, one entry per name and version.
fn packages(tree: &Value) -> Vec<Package> {
    fn walk(deps: &Value, found: &mut BTreeMap<(String, String), Option<PathBuf>>) {
        let Some(deps) = deps.as_object() else { return };
        for (name, dep) in deps {
            if dep["extraneous"].as_bool() == Some(true) {
                continue;
            }
            let Some(version) = dep["version"].as_str() else {
                continue;
            };
            let path = dep["path"].as_str().map(PathBuf::from);
            let key = (name.clone(), version.to_owned());
            if let std::collections::btree_map::Entry::Vacant(slot) = found.entry(key) {
                slot.insert(path);
                walk(&dep["dependencies"], found);
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(&tree["dependencies"], &mut found);
    found
        .into_iter()
        .map(|((name, version), path)| Package {
            name,
            version,
            path,
        })
        .collect()
}

fn javascript(desktop: &Path) -> Result<String> {
    ensure_node_modules(desktop)?;
    let output = npm(desktop)
        .args(["ls", "--omit=dev", "--all", "--json", "--long"])
        .output()
        .context("running npm ls")?;
    // `npm ls` exits non-zero for extraneous packages, which are skipped.
    let tree: Value = serde_json::from_slice(&output.stdout).context("parsing npm ls output")?;
    let packages = packages(&tree);
    if packages.is_empty() {
        bail!(
            "npm ls found no production packages in {}",
            desktop.display()
        );
    }
    let mut text = String::new();
    for package in packages {
        let dir = package.path.as_deref().with_context(|| {
            format!(
                "npm ls gave no path for {}@{}",
                package.name, package.version
            )
        })?;
        let manifest: Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("package.json"))
                .with_context(|| format!("reading {}", dir.join("package.json").display()))?,
        )?;
        let licence = manifest["license"].as_str().unwrap_or("UNKNOWN");
        let body = licence_file(dir)?.with_context(|| {
            format!(
                "{}@{} ships no licence file in {}",
                package.name,
                package.version,
                dir.display()
            )
        })?;
        let _ = write!(
            text,
            "\n--- {}@{} ({licence}) ---\n\n{body}\n",
            package.name, package.version
        );
    }
    Ok(text)
}

/// The text of a package's licence files (`LICENSE`, `LICENCE`, `COPYING`,
/// with or without an extension, and `LICENSE-MIT` style files of dual
/// licensed packages), all of them in name order.
fn licence_file(dir: &Path) -> Result<Option<String>> {
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    let upper = n.to_ascii_uppercase();
                    ["LICENSE", "LICENCE", "COPYING"].iter().any(|stem| {
                        upper == *stem
                            || upper.starts_with(&format!("{stem}."))
                            || upper.starts_with(&format!("{stem}-"))
                    })
                })
        })
        .collect();
    candidates.sort();
    if candidates.is_empty() {
        return Ok(None);
    }
    let mut text = String::new();
    for file in &candidates {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(
            &std::fs::read_to_string(file)
                .with_context(|| format!("reading {}", file.display()))?,
        );
    }
    Ok(Some(text))
}

fn rust(root: &Path) -> Result<String> {
    let notices = root.join("packaging").join("notices");
    // Written to a file: cargo-about refuses to write to a redirected
    // standard output on Windows, for fear of a shell re-encoding it.
    let out = crate::showcase::target_dir(root)?.join("cargo-about.txt");
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(root)
        .arg("about")
        .arg("generate")
        .arg("--locked")
        .arg("--manifest-path")
        .arg(
            root.join("apps")
                .join("desktop")
                .join("src-tauri")
                .join("Cargo.toml"),
        )
        .arg("--config")
        .arg(notices.join("about.toml"))
        .arg("--output-file")
        .arg(&out)
        .arg(notices.join("about.hbs"))
        .output()
        .context("starting `cargo about`")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("no such command") {
            bail!(
                "cargo-about is not installed; install it with \
                 `cargo install cargo-about --locked --features cli`"
            );
        }
        bail!("`cargo about generate` failed:\n{stderr}");
    }
    std::fs::read_to_string(&out).with_context(|| format!("reading {}", out.display()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;

    use super::{Package, normalise, packages};

    #[test]
    fn production_packages_without_extraneous_or_duplicates() {
        let tree = json!({
            "dependencies": {
                "react": {"version": "19.3.1", "path": "/n/react"},
                "react-dom": {"version": "19.3.1", "path": "/n/react-dom", "dependencies": {
                    "react": {"version": "19.3.1", "path": "/n/react"},
                    "scheduler": {"version": "0.28.0", "path": "/n/scheduler"}
                }},
                "tslib": {"version": "2.9.1", "extraneous": true, "path": "/n/tslib"}
            }
        });
        let names: Vec<String> = packages(&tree)
            .into_iter()
            .map(|p| format!("{}@{}", p.name, p.version))
            .collect();
        assert_eq!(
            names,
            ["react@19.3.1", "react-dom@19.3.1", "scheduler@0.28.0"]
        );
        assert_eq!(
            packages(&json!({"dependencies": {"a": {"version": "1.0.0"}}})),
            [Package {
                name: "a".into(),
                version: "1.0.0".into(),
                path: None::<PathBuf>
            }]
        );
    }

    #[test]
    fn normalises_line_endings_and_trailing_spaces() {
        assert_eq!(normalise("a  \r\nb\n\n"), "a\nb\n\n");
    }
}
