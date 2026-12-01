//! One version for everything that ships (docs/decisions/0011).
//!
//! The workspace version in the root `Cargo.toml` is the source. The
//! desktop bundle takes it from Cargo (`tauri.conf.json` has no version),
//! and the files below repeat it because their own tools read them:
//! the front end's `package.json` and `package-lock.json`, the MCP Bundle
//! manifest and the MCP registry entry, whose download URL names the
//! release tag. A test keeps them equal; `cargo xtask version X.Y.Z` sets
//! all of them.

use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use crate::workspace_root;

/// The repository releases are published from.
pub(crate) const REPOSITORY: &str = "m33ga/open-architect";

/// Name of the MCP Bundle asset of a release for `platform` (`windows-x86_64`,
/// `macos-universal`, `linux-x86_64`, ...).
pub(crate) fn mcpb_asset(version: &str, platform: &str) -> String {
    format!("open-architect_{version}_{platform}.mcpb")
}

/// Download URL of a release asset.
pub(crate) fn asset_url(version: &str, asset: &str) -> String {
    format!("https://github.com/{REPOSITORY}/releases/download/v{version}/{asset}")
}

/// The workspace version from the root `Cargo.toml`.
pub(crate) fn workspace_version(root: &Path) -> Result<String> {
    let manifest = read(&root.join("Cargo.toml"))?;
    cargo_version(&manifest).context("finding `version` in [workspace.package] of Cargo.toml")
}

/// `version` of `[workspace.package]`.
fn cargo_version(manifest: &str) -> Option<String> {
    let section = manifest.split("\n[workspace.package]").nth(1)?;
    let section = section.split("\n[").next()?;
    section.lines().find_map(|line| {
        let value = line.trim().strip_prefix("version")?.trim_start();
        let value = value.strip_prefix('=')?.trim();
        Some(value.trim_matches('"').to_owned())
    })
}

/// Whether `version` is `MAJOR.MINOR.PATCH` with an optional pre-release
/// such as `-beta.1`.
pub(crate) fn is_semver(version: &str) -> bool {
    let (core, pre) = version
        .split_once('-')
        .map_or((version, None), |(c, p)| (c, Some(p)));
    let numbers: Vec<&str> = core.split('.').collect();
    let number = |n: &&str| {
        !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
            && (n.len() == 1 || !n.starts_with('0'))
    };
    numbers.len() == 3
        && numbers.iter().all(number)
        && pre.is_none_or(|p| {
            !p.is_empty()
                && p.split('.').all(|part| {
                    !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
        })
}

/// Every place that repeats the version, as found in the repository.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) file: &'static str,
    pub(crate) field: &'static str,
    pub(crate) value: String,
}

const PACKAGE_JSON: &str = "apps/desktop/package.json";
const PACKAGE_LOCK: &str = "apps/desktop/package-lock.json";
const MCPB_MANIFEST: &str = "apps/desktop/mcpb/manifest.json";
const SERVER_JSON: &str = "server.json";

/// The versions the other files state.
pub(crate) fn found(root: &Path) -> Result<Vec<Found>> {
    let mut all = Vec::new();
    let package = json(&root.join(PACKAGE_JSON))?;
    all.push(found_at(PACKAGE_JSON, "version", &package["version"]));
    let lock = json(&root.join(PACKAGE_LOCK))?;
    all.push(found_at(PACKAGE_LOCK, "version", &lock["version"]));
    all.push(found_at(
        PACKAGE_LOCK,
        "packages[\"\"].version",
        &lock["packages"][""]["version"],
    ));
    let mcpb = json(&root.join(MCPB_MANIFEST))?;
    all.push(found_at(MCPB_MANIFEST, "version", &mcpb["version"]));
    let server = json(&root.join(SERVER_JSON))?;
    all.push(found_at(SERVER_JSON, "version", &server["version"]));
    for package in server["packages"].as_array().map_or(&[][..], Vec::as_slice) {
        all.push(found_at(
            SERVER_JSON,
            "packages[].version",
            &package["version"],
        ));
    }
    Ok(all)
}

fn found_at(file: &'static str, field: &'static str, value: &Value) -> Found {
    Found {
        file,
        field,
        value: value.as_str().unwrap_or("<missing>").to_owned(),
    }
}

/// Fails unless every file states the workspace version and the registry
/// entry points at that release.
pub(crate) fn check(root: &Path) -> Result<String> {
    let version = workspace_version(root)?;
    ensure!(
        is_semver(&version),
        "the workspace version {version} is not a semantic version"
    );
    let wrong: Vec<String> = found(root)?
        .into_iter()
        .filter(|f| f.value != version)
        .map(|f| format!("{} {} is {}", f.file, f.field, f.value))
        .collect();
    ensure!(
        wrong.is_empty(),
        "versions differ from the workspace version {version}: {}; run `cargo xtask version {version}`",
        wrong.join(", ")
    );
    let server = json(&root.join(SERVER_JSON))?;
    for package in server["packages"].as_array().map_or(&[][..], Vec::as_slice) {
        let identifier = package["identifier"].as_str().unwrap_or_default();
        let prefix = asset_url(&version, "");
        ensure!(
            identifier.starts_with(&prefix)
                && Path::new(identifier)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("mcpb")),
            "server.json package {identifier} is not an MCP Bundle of release v{version} ({prefix}...)"
        );
    }
    Ok(version)
}

/// `cargo xtask version [NEW]`: prints the version, or sets it everywhere.
pub(crate) fn run(new: Option<&str>) -> Result<()> {
    let root = workspace_root();
    let Some(new) = new else {
        println!("{}", check(&root)?);
        return Ok(());
    };
    ensure!(
        is_semver(new),
        "{new} is not a semantic version such as 1.2.3 or 1.2.3-beta.1"
    );
    set(&root, new)?;
    println!("version set to {new}; run `cargo check` to update Cargo.lock");
    check(&root).map(drop)
}

fn set(root: &Path, new: &str) -> Result<()> {
    let old = workspace_version(root)?;
    let cargo = root.join("Cargo.toml");
    let manifest = read(&cargo)?;
    let from = format!("[workspace.package]\nversion = \"{old}\"");
    if !manifest.contains(&from) {
        bail!("Cargo.toml does not start [workspace.package] with `version = \"{old}\"`");
    }
    write(
        &cargo,
        &manifest.replacen(
            &from,
            &format!("[workspace.package]\nversion = \"{new}\""),
            1,
        ),
    )?;

    edit_json(&root.join(PACKAGE_JSON), |v| v["version"] = new.into())?;
    edit_json(&root.join(PACKAGE_LOCK), |v| {
        v["version"] = new.into();
        v["packages"][""]["version"] = new.into();
    })?;
    edit_json(&root.join(MCPB_MANIFEST), |v| v["version"] = new.into())?;
    edit_json(&root.join(SERVER_JSON), |v| {
        v["version"] = new.into();
        if let Some(packages) = v["packages"].as_array_mut() {
            for package in packages {
                let platform = package["identifier"]
                    .as_str()
                    .and_then(|id| id.rsplit('_').next())
                    .and_then(|tail| tail.strip_suffix(".mcpb"))
                    .unwrap_or("windows-x86_64")
                    .to_owned();
                package["version"] = new.into();
                package["identifier"] = asset_url(new, &mcpb_asset(new, &platform)).into();
            }
        }
    })
}

fn edit_json(path: &Path, change: impl FnOnce(&mut Value)) -> Result<()> {
    let mut value = json(path)?;
    change(&mut value);
    let mut text = serde_json::to_string_pretty(&value)?;
    text.push('\n');
    write(path, &text)
}

pub(crate) fn json(path: &Path) -> Result<Value> {
    serde_json::from_str(&read(path)?).with_context(|| format!("parsing {}", path.display()))
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<()> {
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::{cargo_version, check, is_semver, mcpb_asset};
    use crate::workspace_root as root;

    /// Every file that repeats the version agrees with Cargo.toml, and the
    /// MCP registry entry downloads that release's bundle.
    #[test]
    fn versions_agree() {
        check(&root()).unwrap();
    }

    #[test]
    fn reads_the_workspace_version() {
        let manifest = "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"1.2.3\"\nedition = \"2024\"\n\n[x]\nversion = \"9\"\n";
        assert_eq!(cargo_version(manifest).as_deref(), Some("1.2.3"));
        assert_eq!(cargo_version("[package]\nversion = \"1\"\n"), None);
    }

    #[test]
    fn semantic_versions() {
        for good in ["0.1.0", "1.20.300", "1.0.0-beta.1", "2.0.0-rc-1"] {
            assert!(is_semver(good), "{good}");
        }
        for bad in [
            "1.0",
            "v1.0.0",
            "01.0.0",
            "1.0.0-",
            "1.0.0-be..ta",
            "1.a.0",
            "",
        ] {
            assert!(!is_semver(bad), "{bad}");
        }
    }

    #[test]
    fn asset_names() {
        assert_eq!(
            mcpb_asset("1.2.3", "linux-x86_64"),
            "open-architect_1.2.3_linux-x86_64.mcpb"
        );
    }
}
