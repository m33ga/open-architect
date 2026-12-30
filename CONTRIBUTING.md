# Contributing to Open Architect

Thank you for helping build Open Architect. This guide covers the development setup, the quality gate every change must pass, the commit rules and the crate layering rule. The design itself is described in [`docs/architecture.md`](docs/architecture.md) and the requirements in [`docs/srs/`](docs/srs/README.md).

## Prerequisites

- **Rust.** The toolchain version is pinned in [`rust-toolchain.toml`](rust-toolchain.toml); `rustup` installs it automatically, together with `rustfmt` and `clippy`, the first time you run `cargo` in the repository.
- **Node.js** 24 or later (or 22.13 or a later 22.x) with npm, for the desktop front end.
- **cargo-deny** for the dependency audit: `cargo install cargo-deny --locked`.
- **Microsoft Edge** (Windows) or **Google Chrome** (macOS, Linux), already installed, for the canvas agreement test. Playwright drives the installed browser; nothing is downloaded. `OA_AGREEMENT_CHANNEL` picks another channel, for example `chromium` after `npx playwright install chromium`.
- **Platform libraries for Tauri 2**, as listed in the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/): on Windows the MSVC build tools and WebView2 (preinstalled on Windows 10 and 11), on macOS the Xcode command line tools, on Linux WebKitGTK 4.1 and its companions.

## Setup

```sh
git clone https://github.com/m33ga/open-architect.git
cd open-architect
cargo xtask setup
```

`cargo xtask setup` points git at the tracked hooks in [`.githooks/`](.githooks) (`git config core.hooksPath .githooks`) and installs the front end dependencies with `npm ci` in `apps/desktop`.

## Repository layout

| Path | Contents |
|------|----------|
| `crates/oa-*` | The Rust crates of the application, one responsibility each. |
| `apps/desktop/` | The desktop application: web user interface in `src/`, Tauri shell in `src-tauri/`. |
| `xtask/` | Developer tasks: the quality gate, hook logic and setup. |
| `site/` | The website: landing page and documentation, built from `docs/`. |
| `docs/` | Requirements, architecture and decision records. |

## Running the application

```sh
cd apps/desktop
npm run tauri dev                              # desktop app with hot reload
npm run tauri build -- --debug --no-bundle     # debug executable without an installer
```

The command line front end runs with `cargo run -p oa-cli -- --help`.

A plain `cargo build` or `cargo test` at the root covers every crate except the desktop application, because that crate embeds the built front end (`apps/desktop/dist`) at compile time. `cargo xtask check` and the `npm run tauri` commands build the front end first; to work on the desktop crate directly, run `npm run build` in `apps/desktop` once and then use `cargo build --workspace`.

## The quality gate

Every change must pass the local quality gate (decision D-11, NFR-145):

```sh
cargo xtask check
```

It stops at the first failure and runs, in order:

1. Front end (`apps/desktop`): `npm ci` when `node_modules` is missing, then type check (`tsc`, strict), lint (Biome), format check (Biome), unit tests (Vitest) and the production build that the desktop crate embeds.
2. The website (`cargo xtask site --offline`): `npm ci` in `site/` when `node_modules` is missing, then the documentation sync, `astro check`, the static build with the documentation link validator, and a check that every internal link of the built pages resolves. See [The website](#the-website).
3. `cargo fmt --all --check`.
4. `cargo clippy --workspace --all-targets --locked -- -D warnings`.
5. `cargo test --workspace --locked`. The generated parts of the documentation (the MCP tool reference, the client configurations, the diagram type table and the command line reference) are checked here; `UPDATE_DOCS=1` regenerates them, as each failing test says. The command tables of `docs/guide/shortcuts.md` are checked the same way by the front end unit tests.
6. The canvas agreement test (`cargo xtask agreement`): every fidelity scene is painted by the desktop canvas painter in a real Chromium engine and compared with the raster back end at 100, 125, 150 and 200 percent. Tolerances and measurements are in [`docs/decisions/0002-desktop-shell.md`](docs/decisions/0002-desktop-shell.md); the measurements of the last run are in `target/agreement/report.json`.
7. The desktop end to end test (`cargo xtask e2e`): builds the debug application, starts it with the web view's DevTools protocol on a free local port, and drives it like a user through `apps/desktop/e2e/editing.e2e.mjs` (create a project, a package and a class diagram, drop and connect two classes, rename one in place, add an attribute in the Inspector, move a class, undo and redo, close and reopen). It then checks the stored model with `open-architect show --json` and the diagram's canvas pixels against `open-architect export` at the display's scale. A screen tour (`apps/desktop/e2e/screens.e2e.mjs`) then visits every major screen of the shell in the light and the dark theme, saves screenshots to `target/e2e/screens/` and fails when a screen overflows the window at 1280 by 720 or at a small window size. It takes about half a minute after the build; screenshots go to `target/e2e/`. `cargo xtask e2e --no-build` reuses the last build. It drives the WebView2 web view, so it runs on Windows only; on macOS and Linux the gate says that it skipped it.
8. `cargo deny check` (advisories, licenses, bans and sources). The gate fails when cargo-deny is missing; `cargo xtask check --skip-deny` runs the rest and says that the audit was skipped.

The `pre-push` hook runs the same gate. GitHub Actions run it too (`.github/workflows/ci.yml`): on Linux for every pull request that changes more than documentation, and on Windows, macOS and Linux when started by hand or before a release. CI adds no checks of its own, so the gate on your machine is the gate (decision 0011).

Useful pieces on their own:

```sh
cargo xtask layering                 # crate dependency direction only
cargo xtask agreement                # canvas painter against the raster back end
cargo xtask e2e                      # drive the built desktop application end to end
cargo xtask site                     # build and check the website
cd apps/desktop && npm run format    # apply Biome formatting
cargo fmt --all                      # apply rustfmt
```

### The heavy work lock

`cargo xtask agreement`, `e2e`, `fuzz`, `perf` and `ea`, and the agreement and end to end steps of `cargo xtask check`, drive a browser, a window or Enterprise Architect. They never run twice at the same time on one machine: each takes a machine wide lock first, an operating system file lock on `%LOCALAPPDATA%\open-architect-heavy.lock` (the temporary directory where `LOCALAPPDATA` is not set), and says that it waits while another process holds it. The lock covers the whole file, so it also excludes scripts that lock a byte range of it (for example .NET's `FileStream.Lock(0, 1)`), and the operating system releases it when a task ends or crashes. A process started with `OA_HEAVY_LOCK_HELD=1` assumes its parent holds the lock and does not take it again.

### Rust rules

- Zero warnings. Workspace lints in [`Cargo.toml`](Cargo.toml) deny clippy `all` and `pedantic`, `unwrap` outside tests, `dbg!`, `todo!` and `unimplemented!`, and require documentation on public items.
- `unsafe` code is forbidden in every crate (NFR-142).
- New third party dependencies go into `[workspace.dependencies]` and must pass `cargo deny`.

### Front end rules

- TypeScript in strict mode with additional checks (`noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` and others in `tsconfig.json`).
- Biome is the only linter and formatter.
- The UI holds no model truth; it calls typed commands. The TypeScript types of command payloads in `apps/desktop/src/bindings/` are generated from Rust with `ts-rs` and must not be edited by hand. After changing a payload type, regenerate them with `cargo test -p open-architect-desktop -- --ignored regenerate`; a test fails while they are stale.
- The content security policy in `tauri.conf.json` allows no remote content and no inline scripts or styles. Keep it that way.

## The website

`site/` holds the project website: a landing page and the documentation, built with [Astro](https://astro.build) and [Starlight](https://starlight.astro.build) into static files for GitHub Pages (`.github/workflows/pages.yml`). The documentation has one source, the Markdown files under `docs/` (plus this file and `SECURITY.md`): `site/scripts/sync-docs.mjs` turns them into pages at build time, so edit the files under `docs/`, never the generated pages. Its `PAGES` list says which file becomes which page; a new page also needs an entry in the sidebar in `site/astro.config.mjs`. Write links between documentation files as relative `.md` links; they work on GitHub and on the site.

```sh
cargo xtask site                     # build and check into site/dist/
cd site && npm run dev               # live preview at http://localhost:4321/open-architect/
cd site && npm run preview           # serve the last build
```

The images on the landing page come from the application, never from a drawing program: `npm run showcase` in `site/` builds the example model through the MCP server and exports its diagrams with the command line (after `cargo build -p oa-cli`), and `npm run screenshots` takes the window screenshots from the debug desktop application (Windows only; after `npm run tauri build -- --debug --no-bundle` in `apps/desktop`). Commit the results in `site/src/assets/`. For a custom domain, build with `SITE_URL` and `BASE_PATH` set (see `site/site.config.mjs`); the Pages workflow takes both from the repository's Pages settings.

## The Enterprise Architect reference harness

Enterprise Architect 17.2 is the reference for what Open Architect stores and draws (milestone M6, decision [0013](docs/decisions/0013-enterprise-architect-reference.md)). `cargo xtask ea` drives a locally installed Enterprise Architect through its automation interface to measure Open Architect against it. It needs Windows and Enterprise Architect (the trial edition is enough), is never part of CI or of `cargo xtask check`, and says that it is unavailable anywhere else.

```sh
cargo xtask ea locate                          # where Enterprise Architect and its example models are
cargo xtask ea render <project> --out <dir>    # every diagram exported by Enterprise Architect
cargo xtask ea compare <project> --out <dir>   # Enterprise Architect against Open Architect, per diagram
cargo xtask ea corpus                          # build the standard corpus and compare all of it
cargo xtask ea dump <project>                  # how Enterprise Architect and Open Architect read a project
cargo xtask ea reference                       # every construct built by both, compared row by row
cargo xtask ea roundtrip <project>             # Enterprise Architect saves the project, Open Architect reads it back
cargo xtask ea seed                            # regenerate the rows of a new project from EABase.qea
```

- `render` copies the project into `<dir>/.work/` (Enterprise Architect may write to a project it opens, so the original is never opened), exports every diagram with Enterprise Architect's own image export to `<dir>/d<id>.png`, and writes `<dir>/index.json` with each diagram's id, GUID, browser path, name, type, image file and size. `index.json` also gives the extent of each diagram's objects and lists the diagrams Enterprise Architect failed on. `--diagram <GUID>` (repeatable) limits it to some diagrams, `--types Logical,Sequence` to some diagram types and `--sample <n>` to at most n diagrams of each type, spread evenly over them; `--timeout <seconds>` bounds the run (30 minutes by default).
- `compare` exports every diagram (or those `--diagram`, `--types` and `--sample` pick) with Enterprise Architect, captures the trial watermark, exports the same diagrams with `open-architect export` at the same scale and frame setting (`--scale` chooses another scale for Open Architect), paints the watermark under Open Architect's content and compares. Per diagram, `<dir>/d<id>/` holds `ea.png`, `oa.png`, `side.png` (side by side), `diff.png` (shape mismatches red, colour mismatches blue) and `overlay.png` (only in Enterprise Architect red, only in Open Architect cyan); `<dir>/report.json` has every number and `<dir>/report.html` shows the worst diagrams first. The numbers: image sizes, each image's content bounds, margins and measured scale (Enterprise Architect's varies with the diagram's extent), the offset at which the images match best when one is shifted, the exact, within tolerance and one pixel neighbourhood match ratios, the colour error over flat pixels (mean and largest per-channel difference, colour mismatches), and the shape mismatches with their connected regions. Decision 0013 explains each. `--reuse-ea` skips Enterprise Architect and reuses the images, index and watermark capture an earlier run left in the same `--out` directory (`--diagram` and `--types` pick from them): only Open Architect exports and compares again, in seconds and without the heavy work lock, which is the quick loop while changing how Open Architect draws.
- `corpus` copies Enterprise Architect's example model and base project, builds the website's showcase model and the MCP golden diagrams through the MCP server, compares each into `target/ea/compare/<name>/` (or `--out`), and writes `target/ea/compare/summary.html` and `summary.json` per diagram type; `--only showcase,mcp-diagrams` limits it to some projects, and `--types` and `--sample` pick diagrams as for `compare`. It needs Node.js. Enterprise Architect's example model has 1129 diagrams; `--sample 5` gives every diagram type in a fraction of the time of a full run.
- `dump` reads a copy of the project twice: with Enterprise Architect's automation interface (`xtask/ea/dump.ps1`, the way the program itself interprets the rows) and with `oa-repo`, which every Open Architect front end uses. Both views are keyed by GUID and compared property by property; `differences.md` lists every property the two read differently, next to `ea.json` and `oa.json`. The automation interface reads about 25 elements a second, so `--max-elements <n>` samples a large model such as `EAExample.qea`.
- `reference` builds one of every construct Open Architect supports, from the specification `xtask/ea/reference.json`: Enterprise Architect builds it in a copy of its base project `EABase.qea` through the automation interface (`xtask/ea/reference.ps1`, `ea.qea`) and Open Architect builds the same names and geometry through its MCP server (`oa.qea`). The two databases are compared table by table, row by row and column by column, with identifiers replaced by the natural key of the row they point at and GUIDs, dates and the author left out (`reference.md`, `reference.json`). `ea-log.json` lists the constructs the automation interface cannot build. It then compares a project made by `open-architect new` with `EABase.qea`: schema, seed rows and options (`baseline.md`). Enterprise Architect's side depends only on the specification, so `--reuse-ea` compares Open Architect's build again with the `ea.qea` of an earlier run in the same output directory, without starting Enterprise Architect: the quick loop while changing Open Architect's writers.
- `roundtrip` lets Enterprise Architect open a copy of a project, update and save every package, element, feature, connector and diagram, add one item of each main kind and run its model validator (`xtask/ea/roundtrip.ps1`). Open Architect then runs `check`, `diagrams`, `show` of every diagram and `export --all` on the saved copy. `roundtrip.md` lists the update errors, the commands that failed and every row Enterprise Architect changed. Enterprise Architect's Project Integrity Check cannot be run through the automation interface; run it by hand in Enterprise Architect on the saved copy when a change touches the stored forms.
- `seed` writes `crates/oa-repo/schema/seed.sql`, the rows a new project starts with, from a copy of Enterprise Architect's `EABase.qea`, leaving out the values [decision 0014](docs/decisions/0014-enterprise-architect-stored-forms.md) withholds. It reads the file with SQLite and does not start Enterprise Architect. The script is generated: never edit it by hand.
- `dump`, `reference` and `roundtrip` write to `target/ea/<command>/` unless `--out <dir>` is given. A difference names the table or property, the item, Enterprise Architect's value and Open Architect's value. Fix it in Open Architect's writer or reader with a test that builds its own input, and record the observed stored form in [`docs/file-format.md`](docs/file-format.md). Decision [0013](docs/decisions/0013-enterprise-architect-reference.md) explains how the comparison is made and what the automation interface cannot do.
- The Enterprise Architect side is PowerShell scripts in `xtask/ea/` that xtask runs; the module documentation of `xtask/src/ea/mod.rs` says how to add a command. Whatever happens, the automation server a run started (`EA.exe -Embedding`) is closed, and killed after 30 seconds if it does not exit; an automation server left over by a run that was killed is killed by the next one (every run holds the heavy work lock, so it belongs to no run). Enterprise Architect windows you opened yourself are never touched.
- Every run sets Enterprise Architect's image export options for itself ("Scale Saved Bitmaps" 137 percent and the frame on, its out of the box values; `--ea-scale` and `--ea-frame` choose others) while it holds the heavy work lock, and puts your own values back when Enterprise Architect has exited. The values used are in `index.json` and the report.
- Every Enterprise Architect run holds the [heavy work lock](#the-heavy-work-lock); Open Architect's exports and the comparisons run without it.
- A diagram Enterprise Architect fails to export is reported as failed. When Enterprise Architect breaks off a whole run (some diagrams of the example model make it stop answering), the diagram it was on is reported as failed and the export resumes in a new Enterprise Architect.
- Files that come from Enterprise Architect (its example model, the images it exports, projects it wrote) are third party material and never committed (decision D-12); keep them under `target/` or outside the repository.

## Releases and installers

`cargo xtask dist` builds the installers of your platform the way a release does, and `cargo xtask smoke` installs and checks them. The release procedure, the versioning policy and the signing secrets are in [`docs/releasing.md`](docs/releasing.md); installation for users in [`docs/install.md`](docs/install.md).

## Commit rules

Commits follow [Conventional Commits](https://www.conventionalcommits.org/) (NFR-146), checked by the `commit-msg` hook:

```
type(scope)!: description

optional body

optional footers
```

- `type` is one of `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `perf`, `build`, `ci`, `style`, `revert`.
- `scope` is optional; use lowercase letters, digits, `-`, `_`, `.` and `/`, typically a crate or app name such as `oa-geom` or `desktop`.
- `!` marks a breaking change; describe it in a `BREAKING CHANGE:` footer.
- The header is at most 100 characters, the description does not end with a period, and a blank line separates the header from the body.
- Git generated merge, revert, `fixup!` and `squash!` headers are accepted.

Examples: `feat(oa-geom): add rectangle union`, `fix(cli): report a missing project file`, `docs: describe the quality gate`.

## Crate layering rule

Dependencies point downward only (NFR-140). Each crate has a layer, and a crate may depend only on workspace crates of a strictly lower layer:

| Layer | Crates |
|-------|--------|
| 0 | `oa-geom` |
| 1 | `oa-text`, `oa-model` |
| 2 | `oa-repo`, `oa-notation`, `oa-layout` |
| 3 | `oa-render` |
| 4 | `oa-app` |
| 5 | `oa-mcp` |
| 6 | `oa-cli`, `open-architect-desktop` |
| 7 | `xtask` (tooling; nothing depends on it) |

In addition, only the desktop application may depend, directly or transitively, on Tauri, a web view or any other user interface toolkit (NFR-141).

The rule is enforced by a test (`cargo xtask layering`, also part of `cargo test`). A new crate must be added to the `LAYERS` table in [`xtask/src/layering.rs`](xtask/src/layering.rs) at the layer the architecture gives it; an unregistered crate fails the check. New functional areas arrive as new crates on top of `oa-app`, not as growth of the core crates (decision D-02).
