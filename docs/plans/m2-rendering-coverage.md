# M2 rendering core: requirement coverage

Milestone M2 (architecture section 6) delivers the text stack, the display list, the SVG and PNG back ends, the class diagram shapes and connectors, golden tests and `open-architect export --scene`. Design decisions are in [`docs/decisions/0001-rendering-core.md`](../decisions/0001-rendering-core.md); values found doubtful while rendering are in [`docs/research/vis-calibration-notes.md`](../research/vis-calibration-notes.md). Every value marked `inferred` or `[unverified]` in the SRS stays provisional until the calibration pass (FR-VIS-317).

## Implemented in M2

"Partial" means the rendering side exists but an option, preference or UI belongs to a later milestone.

### FR-VIS

| Area | Requirements |
|------|--------------|
| Renderer modes | FR-VIS-002, FR-VIS-003, FR-VIS-005 (Enhanced is the default mode), FR-VIS-006 |
| Fonts and text styles | FR-VIS-011, FR-VIS-012, FR-VIS-015 (element font override), FR-VIS-017, FR-VIS-018, FR-VIS-019, FR-VIS-020, FR-VIS-021, FR-VIS-022, FR-VIS-023, FR-VIS-024 (option), FR-VIS-026, FR-VIS-028, FR-VIS-029 |
| Paper | FR-VIS-031, FR-VIS-032 |
| Fill, gradient, border, shadow | FR-VIS-058, FR-VIS-059, FR-VIS-060, FR-VIS-061, FR-VIS-062, FR-VIS-063, FR-VIS-064 (per element width), FR-VIS-065, FR-VIS-066, FR-VIS-067, FR-VIS-068, FR-VIS-069, FR-VIS-070, FR-VIS-071, FR-VIS-073 |
| Standard colours and profiles | FR-VIS-076, FR-VIS-082, FR-VIS-093 (partial: VP-A to VP-D, no dark theme), FR-VIS-094 (VP-D provisional default), FR-VIS-097 (VP-B family colours) |
| Rectangle notation | FR-VIS-115, FR-VIS-116, FR-VIS-117, FR-VIS-118, FR-VIS-119 (partial: attributes, operations, literals, extension points, contents, tags, constraints, notes, custom), FR-VIS-120, FR-VIS-121, FR-VIS-122, FR-VIS-124, FR-VIS-125 (text supplied by the scene), FR-VIS-131, FR-VIS-132, FR-VIS-133, FR-VIS-137, FR-VIS-138, FR-VIS-139, FR-VIS-140, FR-VIS-142, FR-VIS-144 |
| Element geometry | FR-VIS-148, FR-VIS-149, FR-VIS-151, FR-VIS-152, FR-VIS-153, FR-VIS-154 |
| Structural notation | FR-VIS-156, FR-VIS-157, FR-VIS-158, FR-VIS-159, FR-VIS-160, FR-VIS-162 (partial: provided ball as Interface circle), FR-VIS-165 |
| Behavioural and annotation shapes | FR-VIS-173, FR-VIS-174, FR-VIS-189, FR-VIS-190, FR-VIS-191, FR-VIS-192, FR-VIS-201 |
| Connector styles | FR-VIS-220, FR-VIS-221, FR-VIS-222, FR-VIS-223, FR-VIS-224, FR-VIS-226 (curve; the per-type restriction belongs to editing), FR-VIS-227, FR-VIS-229, FR-VIS-230, FR-VIS-231, FR-VIS-232, FR-VIS-235, FR-VIS-236, FR-VIS-240, FR-VIS-241 |
| Markers and dashes | FR-VIS-242, FR-VIS-243, FR-VIS-244, FR-VIS-245, FR-VIS-246, FR-VIS-247, FR-VIS-250, FR-VIS-252, FR-VIS-253 |
| Connector labels and attachment | FR-VIS-255, FR-VIS-256, FR-VIS-257, FR-VIS-258, FR-VIS-262, FR-VIS-263 (partial: suppress all labels), FR-VIS-265, FR-VIS-267, FR-VIS-268, FR-VIS-273 |
| Export | FR-VIS-295 (file export), FR-VIS-296, FR-VIS-297, FR-VIS-298 (abbreviation taken from the scene), FR-VIS-299, FR-VIS-301 (partial: PNG and SVG), FR-VIS-303, FR-VIS-304, FR-VIS-306, FR-VIS-307, FR-VIS-308, FR-VIS-309, FR-VIS-311 |

### FR-UML (visual aspects)

FR-UML-018 and FR-UML-019 element and connector vocabulary of the Class diagram (shapes and notation, not the toolbox), FR-UML-255 (rectangle and circle notation), FR-UML-256 (no arrowhead on a realization to a circle-notation interface), FR-UML-259 (literals compartment), FR-UML-270 (instance name), FR-UML-300 (direction drawn as navigability arrows), FR-UML-301 (role names, multiplicities, navigability, constraints in the end labels), FR-UML-309 and FR-UML-310 (aggregation and reversed drawing), FR-UML-313, FR-UML-322, FR-UML-326, FR-UML-327 (conveyed items label), FR-UML-335, FR-UML-336, FR-UML-339, FR-UML-340, FR-UML-342, FR-UML-349, FR-UML-351, FR-UML-352.

## Tests

- Unit and property tests in each crate, named after the requirement where they check one (`fr_vis_nnn_...`).
- Golden SVG files in `tests/golden/` for every element kind, every connector kind, every line style and every visual profile (`crates/oa-render/tests/golden.rs`; refresh with `UPDATE_GOLDEN=1 cargo test -p oa-render --test golden`).
- Raster, determinism and pixel tests in `crates/oa-render/tests/render.rs`.
- End to end export of every showcase scene in `crates/oa-cli/tests/cli.rs`.
- `cargo xtask showcase` renders `tests/fidelity/scenes/*.json` to `target/showcase/`.

## P1 VIS requirements left for later milestones

| Area | Requirements | Planned |
|------|--------------|---------|
| Mode and smoothing options | FR-VIS-001, FR-VIS-004, FR-VIS-007, FR-VIS-008 (ClearType style text), FR-VIS-009 | M4, M6 calibration |
| Font preferences and fitting | FR-VIS-013, FR-VIS-014, FR-VIS-016, FR-VIS-025, FR-VIS-027, FR-VIS-030 | M4 |
| Canvas | FR-VIS-033 to FR-VIS-053 (paper gradient, tiles, page border, grid, zoom, diagram details, logo, watermark) | M4 |
| Gradient settings and connector shadows | FR-VIS-054 to FR-VIS-057, FR-VIS-072 | M4 |
| Colour preferences and themes | FR-VIS-075, FR-VIS-077 to FR-VIS-081, FR-VIS-083 to FR-VIS-092, FR-VIS-095, FR-VIS-098, FR-VIS-100 | M4, M6 |
| Selection and interaction visuals | FR-VIS-101 to FR-VIS-114 | M4 |
| Feature formatting options | FR-VIS-123, FR-VIS-126 to FR-VIS-130, FR-VIS-135, FR-VIS-141, FR-VIS-143, FR-VIS-145 | M4, M5 |
| Remaining structural notation | FR-VIS-150, FR-VIS-155, FR-VIS-161, FR-VIS-163, FR-VIS-164, FR-VIS-166 to FR-VIS-171 (ports, assembly, analysis icons, association classes, n-ary, qualifiers, templates) | M5 |
| Behavioural notation | FR-VIS-175 to FR-VIS-186, FR-VIS-188 | M5 |
| Frames, swimlanes, legends, hyperlinks, images | FR-VIS-193, FR-VIS-194, FR-VIS-196 to FR-VIS-200, FR-VIS-202, FR-VIS-203 | M5 |
| Drawing modes | FR-VIS-204, FR-VIS-205, FR-VIS-214 | M5 |
| Connector behaviour | FR-VIS-225, FR-VIS-228, FR-VIS-233, FR-VIS-234, FR-VIS-237, FR-VIS-238 (line jumps), FR-VIS-248, FR-VIS-251, FR-VIS-259 to FR-VIS-261, FR-VIS-264, FR-VIS-266, FR-VIS-269 to FR-VIS-272 | M4, M5 |
| Styles and appearance sources | FR-VIS-274 to FR-VIS-277 (the renderer takes resolved overrides; the precedence rules belong to the application) | M4 |
| Export formats and conformance | FR-VIS-302, FR-VIS-305, FR-VIS-312, FR-VIS-314 to FR-VIS-317 | M6 |

## Added when merging with M1

Exporting the diagrams of a project file (`open-architect export PROJECT --diagram | --all`, `open-architect diagrams`) and the projection of stored diagrams into scenes (docs/decisions/0003) move these rows forward: FR-VIS-126 to FR-VIS-130 and FR-VIS-145 (feature formatting from the diagram options, without the suppressed-name lists of FR-VIS-130), FR-VIS-259 (moved labels keep their offset; the y sign is unverified), FR-VIS-264 (role visibility prefix, the suppress option itself is a preference for M4), FR-VIS-271 (stored attach points) and FR-VIS-298 (abbreviation from the diagram type). Tests: `crates/oa-app/tests/scene.rs`, `crates/oa-cli/tests/export.rs` (golden `tests/golden/project-class-diagram.svg`).
