# Releasing Open Architect

How a version of Open Architect is made, from the version number to the published GitHub Release. The design and the reasons are in [decision 0011](decisions/0011-distribution-and-hosted-ci.md); what users do with the result is in [install.md](install.md).

## Versioning

Open Architect follows [Semantic Versioning](https://semver.org). Before 1.0, a minor version (0.x.0) may change behaviour and file handling incompatibly, and a patch version (0.x.y) only fixes. From 1.0, a major version is needed for anything that breaks existing projects, the command line or the MCP tool schemas (NFR-148). Pre-releases are `1.2.0-beta.1`, `1.2.0-rc.1`; their GitHub Release is marked as a pre-release and the updater does not offer them.

The workspace version in the root `Cargo.toml` is the only place to change it; `cargo xtask version` checks and sets the copies (`apps/desktop/package.json`, `apps/desktop/package-lock.json`, `apps/desktop/mcpb/manifest.json`, `server.json`), and a test in the gate fails when they differ.

## Changelog

`CHANGELOG.md` and the release notes are generated from the Conventional Commits history by [git-cliff](https://git-cliff.org) with `cliff.toml`; never edit them by hand. `feat`, `fix`, `perf`, `revert`, `docs`, `refactor`, `build` and `ci` commits are listed, `chore`, `style` and `test` commits are not, and a `!` or `BREAKING CHANGE:` footer is marked as breaking. Write commit descriptions for the reader of the changelog.

Install git-cliff once: `cargo install git-cliff --locked`, or a binary from its releases page.

## Making a release

1. Start from an up to date `main` with a passing gate:

   ```sh
   git switch main && git pull --ff-only
   cargo xtask check
   ```

2. Choose the version from the commits since the last tag (`git cliff --unreleased` shows them), then set it and generate the changelog on a release branch:

   ```sh
   git switch -c release/v0.2.0
   cargo xtask version 0.2.0
   cargo check --workspace          # updates the versions in Cargo.lock
   git cliff --tag v0.2.0 -o CHANGELOG.md
   git add Cargo.toml Cargo.lock apps/desktop/package.json apps/desktop/package-lock.json \
           apps/desktop/mcpb/manifest.json server.json CHANGELOG.md
   git commit -m "chore(release): v0.2.0"
   ```

3. Merge the release branch into `main` the usual way, then tag the merged commit and push the tag:

   ```sh
   git switch main && git pull --ff-only
   git tag -a v0.2.0 -m "Open Architect 0.2.0"
   git push origin v0.2.0
   ```

   The tag starts `.github/workflows/release.yml`. It runs the gate on Windows, macOS and Linux, builds and smoke tests the installers of every platform, and creates a **draft** release with all files. It takes about an hour. A failed run can be repeated from the Actions tab, or with **Run workflow** and the tag name.

4. Open the draft on the Releases page. Check that every platform's files are there (see the table in [install.md](install.md)), read the generated notes, add a short summary at the top and say which signatures this release carries. Download one installer and check it starts. Then **Publish release**.

   Publishing makes the release the "latest" one, which the in-app updater reads (`releases/latest/download/latest.json`).

5. After publishing:
   - Download the `package-manifests` artifact of the workflow run and submit the manifests (see [packaging/README.md](../packaging/README.md)).
   - Publish the MCP registry entry: the release's `server.json` carries the hashes of the MCP Bundles. With the [MCP publisher](https://github.com/modelcontextprotocol/registry): `mcp-publisher login github` and `mcp-publisher publish server.json` (needs the repository to be public).

### Building locally

The release workflow only calls xtask; the same build runs on a developer machine for the machine's own platform:

```sh
cargo install cargo-about --locked --features cli   # once; third party notices
cargo xtask dist                                    # installers into target/dist/out/
cargo xtask smoke                                   # install, check and uninstall them
```

`cargo xtask dist --target universal-apple-darwin` builds the universal macOS app (after `rustup target add aarch64-apple-darwin x86_64-apple-darwin`); `--bundles nsis` limits the bundle types. Without signing variables the build is complete and unsigned.

## Secrets and variables

Every signature is optional: a release without a given secret is built and published unsigned in that respect. Add them under **Settings > Secrets and variables > Actions** of the repository. Secrets are encrypted and never shown in logs; variables are plain values.

### Update signing (needed for in-app updates)

Generate the key pair once, on your own machine, and keep the private key safe; it can never be replaced without breaking updates for every installed copy:

```sh
cd apps/desktop
npx tauri signer generate -w ~/.tauri/open-architect.key
```

| Name | Kind | Value |
|------|------|-------|
| `OA_UPDATER_PUBKEY` | variable | The public key it prints (the contents of `open-architect.key.pub`). |
| `TAURI_SIGNING_PRIVATE_KEY` | secret | The contents of `open-architect.key`. |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | secret | The password you chose. |

With both halves, the build compiles the public key into the application, signs every installer for the updater and the release gets a `latest.json`. With only one, the build warns and makes no update artifacts. Never commit the private key; `.gitignore` does not protect a file you add on purpose.

### Windows code signing (optional)

Without it, SmartScreen warns on every download. Two routes suit an open source project:

- **Azure Artifact Signing** (formerly Trusted Signing), about USD 10 a month, for individuals and organisations that pass Microsoft's identity validation. Create an Artifact Signing account and a public trust certificate profile, and an app registration with the "Artifact Signing Certificate Profile Signer" role on it. Then add:

  | Name | Kind | Value |
  |------|------|-------|
  | `AZURE_CLIENT_ID` | secret | The app registration's client ID. |
  | `AZURE_CLIENT_SECRET` | secret | A client secret of it. |
  | `AZURE_TENANT_ID` | secret | The directory (tenant) ID. |
  | `OA_AZURE_SIGNING_ENDPOINT` | variable | The account's endpoint, such as `https://weu.codesigning.azure.net`. |
  | `OA_AZURE_SIGNING_ACCOUNT` | variable | The account name. |
  | `OA_AZURE_SIGNING_PROFILE` | variable | The certificate profile name. |

  The Windows build then installs `artifact-signing-cli` and Tauri signs the executables and both installers with it.

- **SignPath Foundation**: free code signing for open source projects, once the repository is public and meets their conditions. SignPath signs through its own GitHub app after the build; adopting it means adding its signing step to the Windows job instead of the Azure variables.

### macOS signing and notarisation (optional)

Without it, Gatekeeper refuses the app until the user allows it (see install.md). It needs an Apple Developer Program membership (USD 99 a year).

| Name | Kind | Value |
|------|------|-------|
| `APPLE_CERTIFICATE` | secret | Your "Developer ID Application" certificate exported as `.p12`, base64 encoded (`base64 -i cert.p12`). |
| `APPLE_CERTIFICATE_PASSWORD` | secret | The export password of the `.p12`. |
| `APPLE_SIGNING_IDENTITY` | secret | The certificate's name, such as `Developer ID Application: Your Name (TEAMID)`. |
| `APPLE_ID` | secret | Your Apple ID e-mail. |
| `APPLE_PASSWORD` | secret | An app-specific password for it (appleid.apple.com). |
| `APPLE_TEAM_ID` | secret | Your team ID. |

`tauri build` imports the certificate into a temporary keychain, signs with the hardened runtime and submits the app for notarisation.

## What the workflows need from the repository

- **Actions enabled**, with "Read repository contents" as the default token permission; the workflows ask for more where they need it.
- **Public repository** for: the in-app updater and the download links to work for users; build provenance and SBOM attestations (GitHub Free and Pro attest only public repositories); free arm64 Linux runners; the MCP registry and the package managers, which download from the releases. While the repository is private the release workflow still runs and drafts releases, without arm64 builds and attestations.
- **Hosted minutes**: a release runs the gate on three systems and four builds, roughly 3 to 4 runner hours, of which macOS minutes count ten times against a private repository's quota. Pull request CI runs on Linux only.

## When something goes wrong

- **The tag does not match the version**: the build job stops at once. Delete the tag (`git push origin :refs/tags/v0.2.0`, `git tag -d v0.2.0`), fix the version, tag again.
- **A platform fails**: the draft is not created. Fix on `main`, delete and recreate the tag on the fixed commit (nothing was published yet).
- **A bad release was published**: publish a new patch version. Do not delete a published release that users may have updated from; mark it as a pre-release instead, which takes it out of "latest".
