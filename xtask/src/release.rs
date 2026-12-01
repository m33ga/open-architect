//! `cargo xtask release-assets DIR`: the files a GitHub Release carries
//! besides the installers, written by the release workflow once the
//! installers of every platform are in one directory (docs/releasing.md).
//!
//! - `latest.json`, the updater manifest, from every bundle that has an
//!   updater signature (`.sig`). The updater looks up
//!   `{os}-{arch}-{installer}` first and `{os}-{arch}` second, so each
//!   bundle is listed under its installer and each platform's preferred
//!   bundle (NSIS, the app archive, the `AppImage`) also without one.
//! - `server.json`, the MCP registry entry of this release, with the
//!   download URL and SHA-256 of every MCP Bundle.
//! - `SHA256SUMS.txt` over all of them.
//!
//! It also renders the package manager manifests of `packaging/` (winget,
//! Scoop, Homebrew, AUR) with this release's URLs and hashes into
//! `--manifests DIR`, for the owner to submit (packaging/README.md).

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};

use crate::dist::{Kind, sha256_hex, write_checksums};
use crate::version;
use crate::workspace_root;

/// `cargo xtask release-assets DIR [--notes FILE] [--manifests OUT]`.
pub(crate) fn run(dir: &Path, notes: Option<&Path>, manifests: Option<&Path>) -> Result<()> {
    let root = workspace_root();
    let version = version::check(&root)?;
    let names: Vec<String> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let notes = match notes {
        Some(file) => {
            std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?
        }
        None => String::new(),
    };

    let mut signed = Vec::new();
    for name in &names {
        if let Some(base) = name.strip_suffix(".sig")
            && names.iter().any(|n| n == base)
        {
            let signature = std::fs::read_to_string(dir.join(name))?;
            signed.push((base.to_owned(), signature.trim().to_owned()));
        }
    }
    if signed.is_empty() {
        println!("no updater signatures: latest.json not written (unsigned release)");
    } else {
        let manifest = updater_manifest(&version, &notes, &rfc3339(SystemTime::now()), &signed);
        std::fs::write(
            dir.join("latest.json"),
            serde_json::to_string_pretty(&manifest)?,
        )?;
        println!(
            "latest.json lists {} platform entries",
            manifest["platforms"].as_object().map_or(0, Map::len)
        );
    }

    let mut bundles = Vec::new();
    for name in names.iter().filter(|n| {
        Path::new(n)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mcpb"))
    }) {
        bundles.push((name.clone(), sha256_hex(&dir.join(name))?));
    }
    ensure!(
        !bundles.is_empty(),
        "no MCP Bundles (.mcpb) in {}",
        dir.display()
    );
    let template = version::json(&root.join("server.json"))?;
    let server = server_entry(&template, &version, &bundles);
    std::fs::write(
        dir.join("server.json"),
        serde_json::to_string_pretty(&server)? + "\n",
    )?;
    write_checksums(dir)?;
    if let Some(out) = manifests {
        let date = rfc3339(SystemTime::now());
        render_manifests(&root, dir, out, &version, &date[..10])?;
    }
    Ok(())
}

/// The manifest templates under `packaging/`.
const MANIFEST_DIRS: [&str; 4] = ["winget", "scoop", "homebrew", "aur"];

/// Renders every template of `packaging/<manager>/` into `out/<manager>/`.
/// A template that needs an asset the release lacks (an architecture that
/// was not built) is left out with a note.
fn render_manifests(root: &Path, dir: &Path, out: &Path, version: &str, date: &str) -> Result<()> {
    let licence = sha256_hex(&root.join("LICENSE"))?;
    for manager in MANIFEST_DIRS {
        let templates = root.join("packaging").join(manager);
        let target = out.join(manager);
        std::fs::create_dir_all(&target)?;
        for entry in std::fs::read_dir(&templates)
            .with_context(|| format!("reading {}", templates.display()))?
        {
            let path = entry?.path();
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            let asset_hash = |suffix: &str| -> Result<Option<String>> {
                let asset = dir.join(format!("open-architect_{version}_{suffix}"));
                if asset.is_file() {
                    sha256_hex(&asset).map(Some)
                } else {
                    Ok(None)
                }
            };
            match render(&text, version, date, &licence, asset_hash)? {
                Ok(rendered) => std::fs::write(target.join(&name), rendered)?,
                Err(missing) => {
                    println!("{manager}/{name}: not rendered, the release has no {missing}");
                }
            }
        }
    }
    println!("package manager manifests rendered into {}", out.display());
    Ok(())
}

/// Replaces `@VERSION@`, `@PKGVER@` (the version with `_` for `-`, as
/// pacman needs), `@DATE@`, `@SHA256:LICENSE@` and, for an asset
/// `open-architect_<version>_<suffix>`, `@URL:<suffix>@` and
/// `@SHA256:<suffix>@`. The inner result is the name of a missing asset.
fn render(
    template: &str,
    version: &str,
    date: &str,
    licence_sha256: &str,
    asset_hash: impl Fn(&str) -> Result<Option<String>>,
) -> Result<std::result::Result<String, String>> {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('@') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('@') else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let token = &after[..end];
        let value = match token.split_once(':') {
            None if token == "VERSION" => Some(version.to_owned()),
            None if token == "PKGVER" => Some(version.replace('-', "_")),
            None if token == "DATE" => Some(date.to_owned()),
            Some(("SHA256", "LICENSE")) => Some(licence_sha256.to_owned()),
            Some(("SHA256", suffix)) => match asset_hash(suffix)? {
                Some(hash) => Some(hash),
                None => return Ok(Err(format!("open-architect_{version}_{suffix}"))),
            },
            Some(("URL", suffix)) => Some(version::asset_url(
                version,
                &format!("open-architect_{version}_{suffix}"),
            )),
            _ => None,
        };
        if let Some(value) = value {
            out.push_str(&value);
            rest = &after[end + 1..];
        } else {
            // Not a token, such as an e-mail address: keep the `@`.
            out.push('@');
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(Ok(out))
}

/// The `{os}-{arch}` part of the updater key of a release asset name
/// (`open-architect_<version>_<platform><suffix>`); a universal macOS
/// bundle serves both architectures.
fn updater_targets(version: &str, asset: &str) -> Vec<String> {
    let prefix = format!("open-architect_{version}_");
    let Some(rest) = asset.strip_prefix(&prefix) else {
        return Vec::new();
    };
    let Some(kind) = Kind::of(rest) else {
        return Vec::new();
    };
    let Some(platform) = rest.strip_suffix(kind.suffix()) else {
        return Vec::new();
    };
    let Some((os, arch)) = platform.split_once('-') else {
        return Vec::new();
    };
    let os = if os == "macos" { "darwin" } else { os };
    if arch == "universal" {
        vec![format!("{os}-x86_64"), format!("{os}-aarch64")]
    } else {
        vec![format!("{os}-{arch}")]
    }
}

/// The updater manifest of `version` from `(asset, signature)` pairs.
pub(crate) fn updater_manifest(
    version: &str,
    notes: &str,
    pub_date: &str,
    signed: &[(String, String)],
) -> Value {
    let mut platforms = Map::new();
    for (asset, signature) in signed {
        let Some(kind) = Kind::of(asset) else {
            continue;
        };
        let Some(installer) = kind.updater_installer() else {
            continue;
        };
        let entry = json!({
            "url": version::asset_url(version, asset),
            "signature": signature,
        });
        for target in updater_targets(version, asset) {
            platforms.insert(format!("{target}-{installer}"), entry.clone());
            if matches!(kind, Kind::Nsis | Kind::AppArchive | Kind::AppImage) {
                platforms.insert(target, entry.clone());
            }
        }
    }
    json!({
        "version": version,
        "notes": notes,
        "pub_date": pub_date,
        "platforms": platforms,
    })
}

/// The registry entry of `version`, one package per MCP Bundle.
pub(crate) fn server_entry(template: &Value, version: &str, bundles: &[(String, String)]) -> Value {
    let mut server = template.clone();
    server["version"] = version.into();
    server["packages"] = bundles
        .iter()
        .map(|(asset, sha256)| {
            json!({
                "registryType": "mcpb",
                "identifier": version::asset_url(version, asset),
                "version": version,
                "fileSha256": sha256,
                "transport": { "type": "stdio" },
            })
        })
        .collect();
    server
}

/// `time` as an RFC 3339 UTC timestamp, to the second.
pub(crate) fn rfc3339(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let rest = seconds % 86_400;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use serde_json::json;

    use super::{render, rfc3339, server_entry, updater_manifest};

    #[test]
    fn timestamps() {
        assert_eq!(rfc3339(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        assert_eq!(
            rfc3339(UNIX_EPOCH + Duration::from_secs(951_782_400 + 3_661)),
            "2000-02-29T01:01:01Z"
        );
        assert_eq!(
            rfc3339(UNIX_EPOCH + Duration::from_secs(1_798_761_599)),
            "2026-12-31T23:59:59Z"
        );
    }

    #[test]
    fn updater_manifest_lists_every_signed_bundle() {
        let signed: Vec<(String, String)> = [
            "open-architect_1.2.0_windows-x86_64-setup.exe",
            "open-architect_1.2.0_windows-x86_64.msi",
            "open-architect_1.2.0_macos-universal.app.tar.gz",
            "open-architect_1.2.0_linux-x86_64.AppImage",
            "open-architect_1.2.0_linux-x86_64.deb",
            "open-architect_1.2.0_linux-aarch64.rpm",
        ]
        .iter()
        .map(|a| ((*a).to_owned(), format!("sig of {a}")))
        .collect();
        let manifest = updater_manifest("1.2.0", "notes", "2026-12-01T00:00:00Z", &signed);
        let platforms = &manifest["platforms"];
        let url = |key: &str| {
            platforms[key]["url"]
                .as_str()
                .unwrap()
                .rsplit('/')
                .next()
                .unwrap()
                .to_owned()
        };
        assert_eq!(
            url("windows-x86_64"),
            "open-architect_1.2.0_windows-x86_64-setup.exe"
        );
        assert_eq!(
            url("windows-x86_64-nsis"),
            "open-architect_1.2.0_windows-x86_64-setup.exe"
        );
        assert_eq!(
            url("windows-x86_64-msi"),
            "open-architect_1.2.0_windows-x86_64.msi"
        );
        assert_eq!(
            url("darwin-aarch64"),
            "open-architect_1.2.0_macos-universal.app.tar.gz"
        );
        assert_eq!(
            url("darwin-x86_64-app"),
            "open-architect_1.2.0_macos-universal.app.tar.gz"
        );
        assert_eq!(
            url("linux-x86_64"),
            "open-architect_1.2.0_linux-x86_64.AppImage"
        );
        assert_eq!(
            url("linux-x86_64-deb"),
            "open-architect_1.2.0_linux-x86_64.deb"
        );
        assert_eq!(
            url("linux-aarch64-rpm"),
            "open-architect_1.2.0_linux-aarch64.rpm"
        );
        assert!(
            platforms["linux-aarch64"].is_null(),
            "no AppImage for arm64 here"
        );
        assert_eq!(
            platforms["windows-x86_64"]["signature"],
            "sig of open-architect_1.2.0_windows-x86_64-setup.exe"
        );
        assert_eq!(
            platforms["windows-x86_64"]["url"],
            "https://github.com/m33ga/open-architect/releases/download/v1.2.0/open-architect_1.2.0_windows-x86_64-setup.exe"
        );
        assert_eq!(manifest["version"], "1.2.0");
        assert_eq!(platforms.as_object().unwrap().len(), 11);
    }

    #[test]
    fn renders_manifest_templates() {
        let hash = |suffix: &str| -> anyhow::Result<Option<String>> {
            Ok((suffix == "windows-x86_64.msi").then(|| "abc".to_owned()))
        };
        let rendered = render(
            "v@VERSION@ @PKGVER@ @DATE@ @URL:windows-x86_64.msi@ @SHA256:windows-x86_64.msi@ @SHA256:LICENSE@ a@b.c",
            "1.2.0-rc.1",
            "2026-12-01",
            "lic",
            hash,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            rendered,
            "v1.2.0-rc.1 1.2.0_rc.1 2026-12-01 https://github.com/m33ga/open-architect/releases/download/v1.2.0-rc.1/open-architect_1.2.0-rc.1_windows-x86_64.msi abc lic a@b.c"
        );
        let missing = render("@SHA256:linux-aarch64.deb@", "1.0.0", "d", "l", hash).unwrap();
        assert_eq!(
            missing,
            Err("open-architect_1.0.0_linux-aarch64.deb".to_owned())
        );
    }

    #[test]
    fn registry_entry_per_bundle() {
        let template =
            json!({"name": "io.github.m33ga/open-architect", "version": "0", "packages": []});
        let server = server_entry(
            &template,
            "1.2.0",
            &[("open-architect_1.2.0_linux-x86_64.mcpb".into(), "ab".into())],
        );
        assert_eq!(server["name"], "io.github.m33ga/open-architect");
        assert_eq!(server["packages"][0]["fileSha256"], "ab");
        assert_eq!(server["packages"][0]["version"], "1.2.0");
        assert_eq!(server["packages"][0]["transport"]["type"], "stdio");
    }
}
