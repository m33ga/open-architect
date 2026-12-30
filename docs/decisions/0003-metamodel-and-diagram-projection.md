# 0003 One metamodel and the projection of stored diagrams

Status: accepted. Extends D-04, D-05 and D-07; follows the merge of milestones M1 (model and storage) and M2 (rendering core).

## One notation source

M1 validated commands through a small `Notation` trait with `UmlNotation` rules in `oa-app`, while M2 kept element kinds, default sizes and shapes in the `oa-notation` registry. Both now live in the registry:

- `oa_notation::Metamodel`, held by `NotationRegistry`, lists element, connector and diagram types with their categories, default sizes (Table VIS-T4), nesting rules, the connection legality rules (FR-UML-356 to FR-UML-358, first matching rule wins), the notation that draws each type and the frame keyword of each diagram type (FR-VIS-298).
- Types are keyed by the **stored type names** (`t_object.Object_Type`, `t_connector.Connector_Type`, `t_diagram.Diagram_Type`), not by the `oa-model` enums. `oa-notation` stays independent of `oa-model` (decision 0001), no shared vocabulary crate is needed, and types added later by UML profiles and MDG technologies, which are strings, are entries of the same tables. A test in `oa-app` fails when the `oa-model` vocabularies and the metamodel tables drift apart.
- Rules are data (`EndRule`, `TypeSet`, `Nesting`) rather than code, so `metamodel_describe` and the toolbox can read them as they are.
- `Session` holds an `Arc<NotationRegistry>`; validation, default sizes of new diagram objects and diagram projection read it. New objects therefore take the Table VIS-T4 sizes (a Class is 90 x 70, not M1's 120 x 70).
- Element types without a native shape yet draw as `ElementKind::Placeholder`, a rectangle showing the stored type as a keyword; flows and transitions share the `Flow` connector notation (solid line, open arrowhead). Connector types without notation (Sequence, Assembly, Extension, Protocol Conformance) are not drawn, and the projection says so.

## Projection of a stored diagram

`Queries::diagram_scene` builds the renderer's `DiagramScene` from a stored diagram. Decisions taken there:

- Stored geometry is y-down in `oa-model`, so rectangles, bend points and attach points map one to one onto scene pixels. Objects without a positive stored width or height autosize in the renderer.
- Z-order: `Sequence` 1 is in front, so the scene `z` is the negated sequence.
- Link ends are found by the connector's element ids; `SOID`/`EOID` only choose between several placements of the same element, because 71 of 139 sample links carry values that match no placement (research section 5.3).
- `SX/SY/EX/EY` become scene anchors (offsets from the element centres); Direct, Custom Line and Bezier lines start at them. `TREE=V|H|LV|LH` selects the tree and lateral styles over `Mode`; stored lateral bends and stored self loops are followed.
- Label boxes: `HDN=1` hides a label, the link style `Hidden=1` hides all of them, and `OX/OY` move a label from its default position. The y sign of `OY` is read like the end offsets of the same string (positive is up); this is unverified and is one constant (`LABEL_OFFSET_Y`) to flip after calibration. Superseded by [0006](0006-uml-coverage.md): the sample files show the label offsets are y down.
- Diagram options: `HideAtts`, `HideOps`, `HideEStereo`, `HideStereo`, `HideProps`, `ShowTags`, `ShowCons`, `UseAlias` and `OpParams` from `PDATA`; `HideQuals`, `VisibleAttributeDetail`, `ShowOpRetType`, `SuppressBrackets`, `AttPkg`, `ShowNotes` and `SuppConnectorLabels` from `StyleEx`; the visible scopes from `AttPub`/`AttPro`/`AttPri`. `OpParams` is the position in the "Show Parameter Detail" list (0 None, 1 Type Only, 2 Full Details, 3 Name Only), so EA's default 1 gives `setName(String)` as in the guide's class diagram example.
- `ShowForeign` gives every element owned outside the diagram's package a `(from Package)` label (FR-VIS-144). "Show Namespace" (the `Namespace::` prefix of FR-VIS-142) is a different option whose storage is not established, so it stays off.
- Stereotypes are shown unqualified (`«entity»`, not `«Profile::entity»`); a stereotype that selects a connector notation (`trace`, `include`, `import`) is shown by that notation's keyword.
- Role names carry their visibility symbol (`+buyer`, FR-VIS-264); `{ordered}` joins the end constraints.
- Feature text follows FR-VIS-125 and FR-VIS-126 (`name: Type [0..*] = default {readOnly}`, `op(params): Return`); formatting lives in `oa-app` because it reads model data and diagram options, and the shapes draw the resulting lines.
- Notes text is plain: EA's formatting tags are removed and entities decoded; the formatting itself is not reproduced yet.
- The diagram theme (`StyleEx Theme=`) is not mapped onto profiles yet (FR-VIS-092), so the renderer default profile, Enterprise Architect's own look with no theme (`EA`), applies unless the export names one.

## Export

`open-architect export PROJECT --diagram REF -o FILE` and `--all --out-dir DIR` open the project read only. File names for `--all` are the diagram paths with every segment sanitised for Windows, macOS and Linux, joined by `__`, cut at 120 characters, with `-2`, `-3` added on case-insensitive collisions. `open-architect diagrams PROJECT` lists every diagram, including child diagrams of elements. Approximations of the projection are printed as `note:` lines.
