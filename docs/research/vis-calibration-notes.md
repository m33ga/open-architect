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
