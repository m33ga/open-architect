# 0006 Remaining UML notations (milestone M5a)

Status: accepted. Extends D-07 and D-08 and docs/decisions/0003; follows milestone M2 (rendering core).

Milestone M5a draws the UML element, connector and diagram kinds that M2 left as placeholders: sequence, activity, state machine, composite structure, communication and interaction overview diagrams. Coverage against the SRS rows is in [`docs/plans/m5a-uml-coverage.md`](../plans/m5a-uml-coverage.md); observations against the baseline screenshots are in [`docs/research/vis-calibration-notes.md`](../research/vis-calibration-notes.md).

## Notation data

- `ElementKind` gains 43 kinds (Part, Port, exposed interfaces, Collaboration, analysis icons, n-ary diamond, Information Item, Action, Activity, signal pentagons, Accept Time Event, Object Node, Pin, Expansion Node, Datastore, Central Buffer, control nodes, pseudostates, Partition, dashed regions, State, Lifeline, Combined Fragment, Interaction Use, Continuation, Message Endpoint, Gate, Diagram Frame). The enum is declared from one table row per kind (`element_kinds!`), so the name, the family and `ALL` cannot drift apart.
- Shapes that share a drawing are one parameterised shape: `IconShape` draws every fixed figure with an outside label (control nodes, pseudostates, hourglass, endpoint, gate, analysis icons), `FrameShape` every frame with a title tab (fragments, `ref`, `sd`), `ActionShape` Actions and Activities.
- `ElementContent` gains `regions` (fragment operands, State regions, structured node partitions), `vertical` (lane orientation, side by side regions), `composite` (rake, submachine sign), `side` (where an embedded element sits on its owner), `template_parameters` and `rectangle_notation`. `ShapeOptions` gains `state_compartment`.
- Element families gain Activity and Control Node, whose VP-B colours are measured (`activity-decision-6260.png`); profiles gain the Fork/Join bar colour.
- The metamodel maps every stored type with an M5a shape to its notation, and `MetaElementType::subtype_kinds` selects the notation by `t_object.NType` where the type is shared: the `StateNode` pseudostates (3, 4, 5, 6, 10 to 15, 100 to 102) and `Event` senders (1) and receivers (0). The tables are data in `uml_shapes.rs`, applied after the M2 rows.
- Connector kinds gain Interrupt Flow, Assembly, Connector, Role Binding, Represents and Occurrence; `Dependency` stereotypes `represents`, `occurrence` and `rolebinding` select the last three.

## Sequence diagrams

- A scene element with `lifeline` is drawn as a lifeline: its notation in a head box at the top of its bounds (default 50 px, `d-lifeline.png`), a dashed stem (6 on, 4 off, FR-VIS-248) from below everything the head draws to the bottom of the bounds. The stored rectangle of a sequence element spans head and stem (sample `ea-idl_nafv4.qea`, diagram `p6`: 90 x 355 Parts); stored attach points stay relative to the whole rectangle.
- Messages are a scene list of their own (`DiagramScene::messages`), not connectors, because they are positioned by a y value between lifelines rather than routed between outlines. `oa_layout::layout_sequence` computes activations, routes, destruction points and numbers on plain geometry (D-08). The rules are inferred from the public screenshots and reproduce `exampleofasequencediagram.png` bar for bar: a message from outside the current call chain (or flagged Start New Group, or found) starts a new group and ends all open bars at the group's last message plus 10 px; a call activates the receiver, nested half a bar to the right when it is already active; a call from lower in the chain implicitly returns from the bars above; a reply ends the sender's bar 10 px below the reply; a reply to an idle lifeline shows a 10 px bar; a self message returns 15 px lower into a short nested bar; a bar reaches 10 px below every bar nested in it, so a callback or self message that ends a group never leaves its outer bar ending level with the nested one (`sdinteractionfragment.png` "tallyItem" and "retrieveChange"); a delete ends the stem with a cross.
- A ref (Interaction Use) or Continuation is drawn in front of the lifelines it covers, hiding their stems and bars, as the baseline draws it (`interactionocc.png`, and the Interaction Occurrence page's Fill Opacity: at the default 100% what is behind it is hidden); a new one is placed in front of everything on a sequence diagram. It spans the lifelines it covers with a 10 px border: the ones named when it is placed (`covers` in `diagram_build` and `diagram_add_elements`), otherwise every lifeline that exists at its height (not one created below it or destroyed above it). Its height of 50 px is the least that centres the name below the `ref` tab. Combined Fragments stay transparent (the Combined Fragment page: "a transparent window") and span the lifelines their messages join, widened to the right for self message loops and to the left for the tab and guards; the operand divider or fragment border below a self message clears its nested bar.
- Numbers are `group.position` from 0 (`d-message.png` "1.2", `sequencediagramselfmessages.png` "1.0"); deeper hierarchical numbering is not reproduced.
- Message arrowheads are 11 x 9 px (`exampleofasequencediagram.png`), smaller than connector arrowheads.

### Stored form of Messages

Observed in `ea-idl_nafv4.qea` (three messages on `p6`): Messages are `t_connector` rows of type `Sequence` with `DiagramID` set and no `t_diagramlinks` row; `SeqNo` orders them; `PtStartY`/`PtEndY` hold the line's y (negative, so y = -PtStartY) and `PtStartX`/`PtEndX` the x of the activation edges (lifeline centre plus or minus 5 for a 10 px bar, which matches the layout above); `PDATA1` is `Synchronous` or `Asynchronous`; `PDATA2` holds `retval=..;params=..;`; `StyleEx paramvalues=` the arguments; `PDATA5` uses the link geometry grammar, whose `LMT` label box carries the moved name label. `SY` in `PDATA5` equals the gap to the previous message minus 35 px on all three samples; it is only used when `PtStartY` is missing (then a 40 px pitch).

Inferred, not observed: `PDATA4 = 1` marks a reply (Is Return), after EA's XMI `privatedata4`; `SubType` `New`/`Delete` marks the lifecycle; the `StateFlags` keys (`Activation`, `EndActivation`, `StopActivation`, coregions) are not mapped, because the sample values could not be tied to their dialog options. Communication Messages are taken to be `Collaboration` connectors bound to the diagram the same way and are drawn along the link joining their ends.

### Other inferred stored forms

- `InteractionFragment` subtype 0 to 11 is the operator in UML order (subtype 0 `alt` observed). Operand guards and sizes are the `Partitions` cross reference, observed since M6 (see below).
- `ActivityPartition` subtype 1 is a vertical lane; 0 the default horizontal lane.
- An Action whose classifier is an Activity, Interaction or State Machine is a call behaviour Action and shows the rake; a State of subtype 8 or with a classifier shows the submachine sign.
- State internal behaviours are the State's operations, shown as `stereotype / name`.
- Transition labels: `PDATA1` trigger (a community schema source), `PDATA2` guard, `PDATA3` effect; transitions show `trigger [guard]` and `/effect` on a second line in the name position (`exampleofastatemachineorstatechart.png`), flows keep the guard below the line (`activity-decision-6260.png`).
- Analysis stereotypes draw as icons on instances always and on Classes when the diagram's `ShowIcons` is on (FR-VIS-166).
- Notes of subtype 1 or 2 attach to the connectors their `PDATA4 idrefN=` values name (observed on `p6`); the renderer exposes the middle of every connector and Message as an attach point for such note links.
- An Association Class is a Class of subtype 17 whose `PDATA4` names the association (research section 7.2).

## Partitions (operands, regions, sections)

Added in milestone M6; the observations are in [`docs/research/sequence-storage.md`](../research/sequence-storage.md).

- Combined Fragment operands, State regions and Loop and Conditional Node sections are the `Partitions` cross reference, stored **bottom first** with a `Size` and a `GUID` on every part, as Enterprise Architect 17.2 reads and writes it. `oa_repo::partitions` returns the parts top first and `oa_repo::partitions_text` writes them bottom first, so the stored order is turned around in `oa_repo::xref` only and everything above it sees one order (as for timing states, below).
- Open Architect writes a `Size` on every part: a fragment's operand heights add up to the fragment's height (equal shares when it is placed, then the sequence layout's), a Loop or Conditional Node section gets 40 px, the size Enterprise Architect writes for one without, and a State region keeps `Size=0`, which Enterprise Architect keeps too and draws as an even share. An element with regions or sections is placed as tall as Enterprise Architect draws it: its name compartment (21 px on a State, 34 px on a node) plus at least 40 px per part. A part without a name is written `<anonymous>` and read without one.
- Open Architect 0.1 stored the list top first and wrote no `Size` on the last part (and none at all on regions and sections). A stored list cannot say its own order, but that last missing `Size` can: Enterprise Architect writes a `Size` on every part, so **a list whose last part has no `Size` is read top first**, any other list bottom first. This keeps every fragment, region and section of a 0.1 project in the order it was made, with no migration step on open; the next change to the element writes the observed form. When Enterprise Architect saves such a list it adds `Size=0` to the parts without one and keeps the stored order, so from then on both programs read it bottom first and agree, as they must, on what Enterprise Architect draws.

## Timing diagrams

Added in milestone M6 after Enterprise Architect 17.2 became available; the observations are in [`docs/research/timing-diagrams.md`](../research/timing-diagrams.md).

- A lifeline's states are the `Partitions` cross reference (`@PAR;Name=..;Size=40;GUID=..;@ENDPAR;`, bottom to top) and its transitions its `RunState` (`@VAR;Variable=<state>;Value=<time>;Op==;Event=..;TConst=..;DConst=..;@ENDVAR;`, latest first); the axis is the diagram's `StyleEx` (`TDurLow`, `TDurHigh`, `TDurUnit`, `TDurHide`, `StartPos`); a Message's times are its `StyleEx` `SEQTS`, `SEQTE` and `SEQTX`. Open Architect writes exactly this, so Enterprise Architect opens its timing diagrams with their timelines, and reads it, so timing diagrams made in Enterprise Architect draw in Open Architect.
- Open Architect 0.1 wrote a form inferred from the documentation (a `Timeline` cross reference, `StartTime` and `EndTime` message keys). It is still read when the observed form is absent, because projects saved by 0.1 exist and reading them costs one fallback, and it is never written: the next change to a lifeline replaces it with the observed form and deletes the old row. No migration step runs on open, so opening a project changes nothing.
- The scene keeps the states top to bottom and the transitions in time order (`oa_notation::Timeline`); the stored orders are turned around in `oa_repo::xref` only, so the renderer, the MCP views and the desktop application see one order.
- The ruler is drawn below the lowest lifeline's rectangle, as Enterprise Architect draws it, rather than inside it: rectangles keep Enterprise Architect's sizes (390 x 90 for a new lifeline) and stack sharing a border.
- A lifeline that does not say how it starts starts in its first state at time 0 (MCP tools), and a new lifeline from the Toolbox has one state, `Default`, entered at time 0, as in Enterprise Architect: without a first transition Enterprise Architect draws no line.

## Rendering

- Embedded elements carry their `owner` and `side`; exposed interfaces get a stem to the owner's edge, labels of Ports, Pins and parameters sit outside the owner.
- Swimlane names on horizontal lanes read upwards. The display list has no rotated text, so these names are emitted as filled glyph outline paths rotated in the shape (`icons::rotated_text`); every back end and the canvas painter draw them without change.
- Line jumps (FR-VIS-237) are on by default (`DiagramOptions::line_jumps`): a later solid polyline hops over earlier connectors with a 4 px semicircle, upwards on horizontal and leftwards on vertical segments. Dashed connectors and Messages do not jump.
- Interrupt Flows get a lightning bolt on their longest segment; Assembly connectors a ball and socket at the middle; qualifiers a box on the element edge with the line moved to its outer side.

## Label offset sign

Decision 0003 read the stored label offset `OY` as y up, like the end offsets `SX/SY/EX/EY`, and left the sign as one constant to flip after calibration. The sample files settle it the other way: of the 28 moved labels in `lutaml_basic.qea`, `ea-idl_nafv4.qea` and `pymdg_sample.qea`, read y down every multiplicity label (`LLB`, `LRB`, the side below the line) moves further below the line (`OY` +3 to +7), every name label (`LMT`, above the line) further above it (`OY` -2 to -18) and the role labels stay within 2 px, so EA's nudges move labels away from the line. Read y up, all of them would move toward and across the line, and the name labels of four diagrams built from one template (`OY` -15 to -18) would land below the line. `LABEL_OFFSET_Y` is therefore +1 (y down). The end attach offsets stay y up, as measured in research section 14.2.

## Fidelity scenes

The scenes of the new diagram families live in `tests/fidelity/uml/`, each mirroring a public baseline screenshot where one exists, with golden SVGs `tests/golden/scene-*.svg`. They are kept apart from `tests/fidelity/scenes/` because that set is also bundled by the desktop application (`apps/desktop/src-tauri/src/samples.rs`), which belongs to the desktop milestone; moving them over is a one line change per scene there. `cargo xtask showcase` renders both sets.
