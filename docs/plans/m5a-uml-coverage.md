# M5a remaining UML notations: requirement coverage

Milestone M5a draws the UML diagram families M2 left as placeholders. Design decisions and every inferred stored form are in [`docs/decisions/0006-uml-coverage.md`](../decisions/0006-uml-coverage.md); differences found against the baseline screenshots are in [`docs/research/vis-calibration-notes.md`](../research/vis-calibration-notes.md). Values marked `inferred` or `[unverified]` in the SRS stay provisional until the calibration pass (FR-VIS-317).

"Partial" means the rendering exists but an option, a stored form or an editing behaviour is missing; the gap is named.

## Implemented

### FR-VIS

| Area | Requirements |
|------|--------------|
| Element geometry | FR-VIS-148 (Table VIS-T4 sizes for every new kind), FR-VIS-151 (minimum sizes), FR-VIS-153 (fixed proportion figures), FR-VIS-154 (labels below icons), FR-VIS-155 (Decision label upper right) |
| Structural notation | FR-VIS-161 (Ports; partial: the "Show Port Classifiers" option is not mapped, the classifier is always shown when known), FR-VIS-162 (ball, socket and stem), FR-VIS-163 (Assembly), FR-VIS-164, FR-VIS-166 (analysis icons; partial: "Classes honor analysis stereotypes" is taken as on), FR-VIS-168 (Association Class link), FR-VIS-169 (n-ary diamond), FR-VIS-170 (qualifier boxes; partial: shading and suppression options not mapped), FR-VIS-171 (template parameter box; partial: stored template parameters are not read, see gaps) |
| Behavioural notation | FR-VIS-175, FR-VIS-176, FR-VIS-177, FR-VIS-178, FR-VIS-180, FR-VIS-181 (width from the scene; the preference itself belongs to M4), FR-VIS-182, FR-VIS-183, FR-VIS-184, FR-VIS-186, FR-VIS-188 |
| Frames and lanes | FR-VIS-193 (Normal appearance only), FR-VIS-197 (lanes are drawn behind other elements by z-order) |
| Connectors | FR-VIS-237, FR-VIS-238 (line jumps), FR-VIS-241 (self messages), FR-VIS-248 (lifeline dash), FR-VIS-251 (Interrupt Flow), FR-VIS-259 (label offset sign settled, see decision 0006), FR-VIS-265 (guards; transitions in the name position), FR-VIS-266 (message numbers when `ShowSN`) |

### FR-UML (visual aspects and stored data the projection reads)

FR-UML-062 (notes linked to connectors), FR-UML-064 (Use Case rectangle notation from `UCRect`), FR-UML-072 (partial: lane orientation; the diagram flow direction does not stretch lanes), FR-UML-079, FR-UML-080, FR-UML-088 (call behaviour rake), FR-UML-098, FR-UML-104, FR-UML-109, FR-UML-110, FR-UML-112, FR-UML-114, FR-UML-122, FR-UML-123 (partial: the mode keyword is drawn when the scene names it; its stored form is unknown), FR-UML-125, FR-UML-127, FR-UML-130 (guard; weight drawn when the scene has it, its storage is unknown), FR-UML-135, FR-UML-136 (behaviours from the State's operations), FR-UML-140 (regions drawn; stored regions not read), FR-UML-142, FR-UML-144, FR-UML-145, FR-UML-149, FR-UML-150 (submachine sign), FR-UML-151, FR-UML-155 (option), FR-UML-178, FR-UML-179, FR-UML-180, FR-UML-181 (synch, kind, return, lifecycle, arguments), FR-UML-185 to FR-UML-187, FR-UML-189, FR-UML-192 (group numbering), FR-UML-194 (delete only), FR-UML-205, FR-UML-206, FR-UML-207, FR-UML-209, FR-UML-211 (guard text), FR-UML-215, FR-UML-216, FR-UML-221, FR-UML-223 (flat numbering by `SeqNo`), FR-UML-245, FR-UML-246, FR-UML-264, FR-UML-270 (run state values), FR-UML-273, FR-UML-275, FR-UML-279 to FR-UML-282, FR-UML-312, FR-UML-314, FR-UML-317, FR-UML-319, FR-UML-332, FR-UML-337, FR-UML-338, FR-UML-343, FR-UML-344, FR-UML-346, FR-UML-350.

## Tests

- `oa-notation`: kind tables and the subtype notations (`types_map_to_their_notation`), every shape through the golden files.
- `oa-layout`: `sequence.rs` unit tests named after FR-VIS-180, FR-VIS-241, FR-UML-186 and FR-UML-192, and a property test that activations stay on their stems; `decor.rs` tests for FR-VIS-238 and FR-VIS-251.
- `oa-render`: golden SVGs `tests/golden/shape-*.svg` for the 43 new kinds, `connector-*.svg` for the six new connector kinds, and `scene-*.svg` for the eight scenes of `tests/fidelity/uml/` (sequence, sequence fragments, activity, activity with lanes and control nodes, state machine, composite structure, communication, interaction overview).
- `oa-app`: the projection tests in `tests/scene.rs` and `src/scene/uml.rs` (run states, note references, sequence messages from stored rows, see `fr_uml_181_stored_messages_project_to_scene_messages`).
- All sample projects export without failure (`crates/oa-cli/tests/export.rs` with `OA_SAMPLE_QEA_DIR`): the projection notes fell from 16 to 1 (the remaining one is an Association whose end is not on its diagram).

## Gaps against P1 rows

| Requirement | State |
|-------------|-------|
| FR-VIS-143 to FR-VIS-145, FR-VIS-167 | Not part of M5a. |
| FR-VIS-179, FR-UML-194 | GarbageCollect truncation is not drawn; only a delete Message ends a lifeline. |
| FR-VIS-185 | Sequence notes down the left edge are not drawn. |
| FR-VIS-187 | Timing diagrams are P2 for appearance; `TimeLine` elements stay placeholders, the FR-UML timing data rows (FR-UML-228 to FR-UML-244) are not projected. |
| FR-VIS-194 | A Diagram Frame shows its title only, not the scaled image of the referenced diagram. |
| FR-VIS-196 | Swimlane options (per lane colours, title bars, hidden lines) and the diagram swimlanes (`Swimlanes` string) are not drawn; Partition elements are. |
| FR-VIS-198, FR-VIS-199, FR-VIS-200 | Legends and hyperlinks are outside M5a. |
| FR-VIS-202, FR-VIS-203 | Images and label rotation are not implemented; embedded labels use fixed default positions (stored `LBL` boxes are not read). |
| FR-UML-118, FR-UML-121 | Loop and Conditional Node partitions are drawn when the scene has regions; their stored form (t_xref) is not read. |
| FR-UML-209, FR-UML-210 | Operands with guards are drawn from scene regions; stored operands live in t_xref, which `ModelRead` does not expose, so stored fragments show one operand. |
| FR-UML-190 | Activation overrides other than Start New Group and End Source/Target are not modelled; the `StateFlags` keys are not mapped. |
| FR-UML-252, FR-UML-255 | Interface circle notation from stored flags: the ObjectStyle key is not established; the scene field works. |
| FR-UML-218 | Fill opacity of fragments and partitions is not implemented. |
| Duration and time constraints | Not drawn on sequence diagrams. |
| Communication message colours | Messages are drawn in the label colour; group colours are not reproduced. |
