# Package manager manifests

Templates for the package managers Open Architect can be submitted to. They are **not submitted** yet. The package managers download the installers from the public GitHub Release.

The release workflow renders them for each release (`cargo xtask release-assets ... --manifests DIR`): it fills in the version, the download URLs and the SHA-256 of each installer, and uploads the result as the `package-manifests` artifact of the workflow run. Locally, after `cargo xtask dist` for every platform into one directory:

```sh
cargo xtask release-assets path/to/all-installers --manifests target/package-manifests
```

Placeholders: `@VERSION@`, `@PKGVER@` (the version with `_` for `-`), `@DATE@`, `@URL:<suffix>@` and `@SHA256:<suffix>@` for the release file `open-architect_<version>_<suffix>`, and `@SHA256:LICENSE@`. A template whose installer is missing from a release is skipped with a note.

| Manager | Template | Submit to | Notes |
|---------|----------|-----------|-------|
| winget | `winget/` (three files, schema 1.10) | Pull request to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) under `manifests/m/m33ga/OpenArchitect/<version>/`, or `wingetcreate submit` | Lists the per user NSIS installer and the per machine MSI. Check with `winget validate --manifest <dir>` and `winget install --manifest <dir>` in a Windows Sandbox before submitting. Unsigned installers are accepted but are scanned more strictly. |
| Scoop | `scoop/open-architect.json` | A bucket of the project (a repository named `scoop-bucket`), later the `extras` bucket | Installs from the MSI without running it (Scoop extracts it), so no administrator rights and no registry changes; `open-architect` lands on PATH through Scoop's shims, and the app gets a Start menu shortcut. `checkver` and `autoupdate` let Scoop's tooling follow new releases. |
| Homebrew | `homebrew/open-architect.rb` | A tap of the project (a repository named `homebrew-tap`); `brew install --cask m33ga/tap/open-architect` | homebrew/cask only accepts apps that pass Gatekeeper, so the official cask repository needs signed and notarised releases first; 0.1.0 is neither. The cask links `open-architect` into Homebrew's `bin`. |
| AUR | `aur/PKGBUILD` | The AUR package `open-architect-bin` (`git push` to `ssh://aur@aur.archlinux.org/open-architect-bin.git`) | Repackages the `.deb`. Run `makepkg --printsrcinfo > .SRCINFO` and test with `makepkg -si` on Arch before pushing. x86_64 only; releases also have an arm64 `.deb`, which the template does not use yet. |

Not offered:

- **Flatpak** (Flathub): the sandbox would have to be opened for exactly what the product does, agents starting `open-architect mcp` from other applications, the loopback MCP server and project files anywhere on disk, which Flathub reviews discourage; decision 0011.
- **Snap**: the same confinement questions, and the deb and AppImage already cover Ubuntu.
- **Chocolatey**: possible later; winget and Scoop cover Windows users who use a package manager.

## Third party notices

`notices/about.toml` and `notices/about.hbs` configure [cargo-about](https://github.com/EmbarkStudios/cargo-about), which `cargo xtask notices` (and `cargo xtask dist`) runs to collect the licence texts of the Rust crates in the desktop executable. Its accepted licences mirror `deny.toml`.
