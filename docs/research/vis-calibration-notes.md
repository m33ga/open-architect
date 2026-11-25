# VIS calibration notes from the M2 renderer

Observations made while rendering the M2 showcase (`cargo xtask showcase`) and comparing it with the public screenshots listed in `vis-measurements.md` (downloaded outside the repository). They point at SRS chapter 5 values that look wrong or incomplete when rendered; the chapter itself is unchanged and the values used by the renderer are provisional until the calibration pass (FR-VIS-317).

| Topic | SRS value | Observation | Value used in M2 |
|-------|-----------|-------------|------------------|
| Actor default size (Table VIS-T4) | 45 x 90 [unverified] | `d-actor.png` and `exampleofausecasediagram.png` show a figure about 30 px wide and 60 px tall; FR-VIS-173 head diameter "0.4 of the width" is too small next to `d-actor.png`, where the head is about half the figure width. | 30 x 60, head 0.5 of the width |
| System Boundary name (FR-VIS-192) | bold, top left | `d-boundarybox.png` shows the name in regular weight, centred at the top, with a white fill on cream paper and no shadow. | regular, centred, white fill, no shadow |
| Package tab height (Table VIS-T4) | "about 17 px (27 px at 125 percent)" | 27 / 1.25 is 21.6, not 17. One Calibri line (15 px) plus 6 px matches. In VP-A (`d-package.png`) the tab is one Tahoma line plus about 2 px. | line height + 6 (VP-B to VP-D), + 2 (VP-A) |
| Package tab width (FR-VIS-158) | 0.85 of the body | Holds for VP-B. In VP-A the tab is only as wide as the name plus padding (`d-package.png`). | 0.85 (VP-B to VP-D), name only (VP-A) |
| Dash pattern VP-B (FR-VIS-246) | "about 8 px dash and 2 px gap", measured 8.5 and 4 at 125 percent | The measurement converts to about 6.8 and 3.2 px at 100 percent (period 10 px), which contradicts the stated 8 and 2. | 7 on, 3 off (VP-B to VP-D); 8 on, 3 off (VP-A) |
| Line pitch (FR-VIS-138) | about 15 px at 9 pt Calibri | Confirmed by the GDI rule "Windows ascent plus descent rounded up": 14.65 px rounds to 15 px. Tahoma 8 pt gives 13 px, matching the VP-A screenshots. | rule, not a constant |
| Note text (FR-VIS-189) | left aligned, about 8 px padding | `d-note.png` shows the text vertically centred in a 60 px note, with about 5 px left padding. Long notes (`exampleofausecasediagram.png`) start near the top because they fill the note. | centred when it fits, 6 px padding |
| Name position without compartments | not stated | Component (`d-component.png`) centres the name vertically; Node (`d-node.png`) and Object (`d-object.png`) keep it at the top. | centred, except Node and Object |
| Bold element names (FR-VIS-018) | default on, "every profile screenshot" | Several classic screenshots (`d-node.png`, `d-object.png`, `d-usecase.png`) show regular names while `d-actor.png` and `exampleofaclassdiagram.png` show bold ones; the guide's screenshots were taken with different settings. | on |
| End label offsets (FR-VIS-258) | 5 to 15 px along, 4 px across | `exampleofaclassdiagram.png` ("+IsAccessedBy", "1" at the Account end) shows the label box starting about 3 px from the attach point and about 5 px from the line. | 3 px along, 5 px across |
| Use Case default size (Table VIS-T4) | 90 x 50 [unverified] | The ellipse in `d-usecase.png` measures about 100 x 67 px. | 90 x 50 (kept until calibrated) |
| Empty compartment height (FR-VIS-121) | one line height plus padding [unverified] | `shownmsps.png` shows bands of about 8 to 10 px at 100 percent, much less than one line. | 10 px |
| Note link and other connectors on top | not stated | All screenshots draw connectors above elements. | connectors after elements |
| Tahoma substitute | not stated | No openly licensed metric compatible Tahoma exists. DejaVu Sans Condensed is within 2 percent on a reference string; installed Tahoma is preferred when present. | DejaVu Sans Condensed |
| Text smoothing (FR-VIS-008) | ClearType fringes | The renderer uses grey-scale anti-aliasing; coloured fringes are not reproduced yet, so text pixels differ from the screenshots at glyph edges. | grey-scale |

## Milestone M5a (UML coverage)

Observations made while rendering `tests/fidelity/uml/` (`cargo xtask showcase`) and comparing each scene side by side with the public screenshot it mirrors (`exampleofasequencediagram.png`, `simpleactivitydiagram.png`, `exampleofastatemachineorstatechart.png`, `exampleofacommunicationdiagram.png`, `activity-decision-6260.png`, the `d-*.png` element images). Montages were written outside the repository.

| Topic | SRS value | Observation | Value used in M5a |
|-------|-----------|-------------|-------------------|
| Pseudostate size (Table VIS-T4) | 20 x 20 [unverified] | Initial, Final, Flow Final, History, Junction, Entry, Exit and Synch all measure 21 x 21 dark pixels in their `d-*.png` images (20 px plus anti-aliasing). | 20 x 20 |
| Terminate size | 20 x 20 [unverified] | `d-terminate.png`: the cross measures 31 x 31. | 30 x 30 |
| Accept Time Event size | 20 x 30 [unverified] | `d-timer.png`: the hourglass measures 41 x 41. | 40 x 40 |
| Activity Final | outer ring, dot about 10 px | `d-final.png`: ring filled with the element fill, black border, dot about half the diameter; VP-B ring green (`credit-card-problem.bmp.png`). | dot at 0.48 of the diameter, ring in the Control Node family fill |
| Decision label (FR-VIS-155) | upper right [unverified] | `d-decision.png`: the label starts 5 px right of the right vertex, its baseline about at the diamond's centre line. | 5 px right, bottom on the centre line |
| Lifeline activations (FR-VIS-180) | 10 px [unverified] | `exampleofasequencediagram.png`: bars 10 px wide; callers stay active to their group's last message plus about 12 px; a reply ends the sender's bar about 12 px below it; a reply to an idle lifeline draws a 10 px square. | rules of decision 0006 with a 10 px tail; bars match the screenshot within 3 px |
| Message arrowheads | Table VIS-T5 "filled closed arrowhead" | `exampleofasequencediagram.png`: filled heads 11 px long, 9 px wide, smaller than connector arrowheads. | 11 x 9 |
| Lifeline head names (FR-VIS-182) | not bold in VP-A | `exampleofasequencediagram.png` shows rectangle heads regular, analysis icon heads bold and underlined, the actor regular. | rectangle heads regular in VP-A; icon heads use the element name style (bold) |
| Message numbering (FR-VIS-266) | "1.2" | `d-message.png` "1.2", "1.3"; `sequencediagramselfmessages.png` "1.0", "1.1": numbering within a group starts at 0. | `group.position`, position from 0 |
| State corner radius | about 16 px [unverified] | `d-state.png` VP-A only; no other profile measured. | 16 px in every profile |
| State compartment | divider when on | `exampleofastatemachineorstatechart.png` shows the divider under every name with the option on; `d-state.png` without it. | option, default off |
| Transition labels | Table VIS-T6 (guard middle bottom) | `exampleofastatemachineorstatechart.png`: transition labels lie above horizontal lines and left of vertical ones (the name position), the effect on its own line written `/SendMessage`; Control Flow guards lie below the line (`activity-decision-6260.png`). | transitions in the middle top slot, flows in the middle bottom slot |
| Labels on two segment routes (FR-VIS-256) | shared vertex [unverified] | The bent transition of `exampleofastatemachineorstatechart.png` starts its label at the vertex and extends right; ours is centred on the vertex. The scene moves it with a stored offset. | centred on the vertex (unchanged) |
| Activity parameter labels | outside the parent | `simpleactivitydiagram.png`: parameters on the left show their name above, ending just past the node's left end; on the right above, starting at the node's middle. `expansion-region-6262.png` puts Pin labels below. | parameter convention for Pins and Ports on the left and right sides; below on the bottom side |
| Communication messages (Table VIS-T5) | short arrow parallel to the link | `exampleofacommunicationdiagram.png`: arrows about 20 px long with small filled heads, the label reading up to the arrow's tail on horizontal links and beside the arrow on vertical ones, several messages on one link stacked 14 px apart; messages coloured by group (purple, dark red, green). | as observed; group colours not reproduced |
| Partition (FR-VIS-186) | name band | `d-partition.png`, `activity-partitions.png`: lanes are open at their far end, transparent, the name of a horizontal lane reads upwards in a band about one line plus 6 px wide. | as observed |
| Combined Fragment tab (FR-VIS-183) | chamfered tab | `d-fragment.png`: tab about one line plus 4 px high with a 5 px vertical part before the chamfer; text bold. | as observed |
| Word wrapping | not stated | `exampleofacommunicationdiagram.png` and the sample `p6` heads: names wider than their box are clipped by EA rather than broken inside a word ("OrderSystem" stays whole); our wrapper breaks long words ("OrderSyste/m", "«ResourceRole/»"), most visible with the wider DejaVu substitute for Tahoma. | unchanged (oa-text wrapping; follow-up) |
| Line jump (FR-VIS-238) | radius about 4 px [unverified] | `expansion-region-6262.png` shows one hop of about 8 px across, bulging up on a near horizontal line. | 4 px radius |
