# VIS calibration notes from the M2 renderer

Observations made while rendering the M2 showcase (`cargo xtask showcase`) and comparing it with the public screenshots listed in `vis-measurements.md` (downloaded outside the repository). They point at SRS chapter 5 values that look wrong or incomplete when rendered; the chapter itself is unchanged and the values used by the renderer are provisional until the calibration pass (FR-VIS-317).

| Topic | SRS value | Observation | Value used in M2 |
|-------|-----------|-------------|------------------|
| Actor default size (Table VIS-T4) | 45 x 90 [unverified] | `d-actor.png` and `exampleofausecasediagram.png` show a figure about 30 px wide and 60 px tall; FR-VIS-173 head diameter "0.4 of the width" is too small next to `d-actor.png`, where the head is about half the figure width. | 30 x 60, head 0.5 of the width |
| System Boundary name (FR-VIS-192) | bold, top left | `d-boundarybox.png` shows the name in regular weight, centred at the top, with a white fill on cream paper and no shadow. | regular, centred, white fill, no shadow |
| Package tab height (Table VIS-T4) | "about 17 px (27 px at 125 percent)" | 27 / 1.25 is 21.6, not 17. One Calibri line (15 px) plus 6 px matches. In VP-A (`d-package.png`) the tab is one Tahoma line plus about 2 px. | line height + 6 (VP-B to VP-D), + 2 (VP-A) |
| Package tab width (FR-VIS-158) | 0.85 of the body | Holds for VP-B. In VP-A the tab is only as wide as the name plus padding (`d-package.png`). Enterprise Architect 17.2's default look uses neither: at least 110 px, else the name plus 21 px. | 110 px or the name (default look), 0.85 (VP-B to VP-D), name only (VP-A) |
| Dash pattern VP-B (FR-VIS-246) | "about 8 px dash and 2 px gap", measured 8.5 and 4 at 125 percent | The measurement converts to about 6.8 and 3.2 px at 100 percent (period 10 px), which contradicts the stated 8 and 2. | 7 on, 3 off (VP-B to VP-D); 8 on, 3 off (VP-A) |
| Line pitch (FR-VIS-138) | about 15 px at 9 pt Calibri | Confirmed by the GDI rule "Windows ascent plus descent rounded up": 14.65 px rounds to 15 px. Tahoma 8 pt gives 13 px, matching the VP-A screenshots. | rule, not a constant |
| Note text (FR-VIS-189) | left aligned, about 8 px padding | `d-note.png` shows the text vertically centred in a 60 px note, with about 5 px left padding. Long notes (`exampleofausecasediagram.png`) start near the top because they fill the note. | centred when it fits, 6 px padding |
| Name position without compartments | not stated | Component (`d-component.png`) centres the name vertically; Node (`d-node.png`) and Object (`d-object.png`) keep it at the top. | centred, except Node and Object |
| Bold element names (FR-VIS-018) | default on, "every profile screenshot" | Several classic screenshots (`d-node.png`, `d-object.png`, `d-usecase.png`) show regular names while `d-actor.png` and `exampleofaclassdiagram.png` show bold ones; the guide's screenshots were taken with different settings. | on |
| End label offsets (FR-VIS-258) | 5 to 15 px along, 4 px across | `exampleofaclassdiagram.png` ("+IsAccessedBy", "1" at the Account end) shows the label box starting about 3 px from the attach point and about 5 px from the line. | 3 px along, 5 px across |
| Use Case default size (Table VIS-T4) | 90 x 50 [unverified] | The ellipse in `d-usecase.png` measures about 100 x 67 px. | 90 x 50 (kept until calibrated) |
| Empty compartments (FR-VIS-121) | an empty band of one line height plus padding [unverified] | `shownmsps.png` shows bands of about 8 to 10 px at 100 percent, but Enterprise Architect 17.2's default look draws no empty compartment at all (vis-measurements.md, feature compartments). | none drawn |
| Note link and other connectors on top | not stated | All screenshots draw connectors above elements. | connectors after elements |
| Tahoma substitute | not stated | No openly licensed metric compatible Tahoma exists. DejaVu Sans Condensed is within 2 percent on a reference string; installed Tahoma is preferred when present. | DejaVu Sans Condensed |
| Text smoothing (FR-VIS-008) | ClearType fringes | The renderer uses grey-scale anti-aliasing; coloured fringes are not reproduced yet, so text pixels differ from the screenshots at glyph edges. | grey-scale |
| Element fonts (FR-VIS-015) | face only; size not read (unit unknown), styles not read | `fontsz` in tenths of a point; size, `bold`, `italic`, `ul` apply only with a face, to the name and the features; a face without a size is 10 pt (with the diagram font at 8 pt) | as measured |
| List layout in notes (FR-VIS-189) | marker 4 px into a 16 px indent per level, text at the indent | marker at the left edge plus 11 px per nested level, text 30 px in at every level | as measured |
| Break tags in notes | `<br>` starts a line | `<br>` and `<br/>` shown as text | as measured |
| Feature column with an element font (FR-VIS-124) | 17 px whatever the font | grows with the element font, by a rule that is not the extent of a fixed string (vis-measurements.md) | 3.8 average lowercase advances of the element font |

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

## Fidelity round (decision 0007)

Every diagram family is now mirrored by a scene in `tests/fidelity/uml/` at its screenshot's own pixel coordinates and compared by side by side images and pixel overlays (tools and images outside the repository). The rows of the M5a table above on lifeline head names, transition labels, labels on two segment routes and word wrapping are superseded by the rules below and SRS chapter 5.

### Corrected values

| Topic | Before | Measured | Value used now |
|-------|--------|----------|----------------|
| Em size (FR-VIS-017) | 10.67 px for Tahoma 8 pt, design advances rounded | Tahoma names and features of `exampleofaclassdiagram.png` have exactly the `hdmx` widths at 10 px | floor(pt x 96 / 72); `hdmx` widths where present |
| Line pitch (FR-VIS-138) | ceil(ascent + descent): 13 / 15 px | 13 px (Tahoma 10 px), 17 px (Calibri 13 px, `compartmented-element.png`), 19 px (Calibri 15 px) | round(ascent + descent) + 1: Tahoma 8 pt 13 px, Calibri 9 pt 16 px |
| Classic name compartment | 7 + 13 + 7 px | 27 px in `exampleofaclassdiagram.png` and `associationclassdiagram.png`, name 9 px down | 9 above, 5 below |
| Classic attribute colour | black | #800000 (`classemployee.png`), core #870008 with ClearType | #800000 |
| Classifier name padding | 6 px each side | the bold 90 px "ws101 :Computer" fits a 100 px Object (`exampleobjectdiagram.png`) | 4 px |
| State divider | name + 7 px padding | 16 px below the top | right under the name |
| Middle labels on vertical lines | left of the line | centred on the line, bottom at the mid-point | centred, 4 px gap |
| Two segment labels | centred on the shared vertex | centred on the segment holding the half-way point, 5 px clear of the bend | as measured |
| Multi-line labels | centred lines | left aligned | left aligned |
| Opaque labels | whole bounding box | each line hides only its own text | per line |
| End labels beside vertical lines | 5 px | 7 to 9 px | 8 px |
| Sequence heads | rectangle heads regular, icons bold | icons bold and underlined, actor regular, actor figure 11 x 31 px, rectangle names 3 px down | as measured |
| Self message | 20 px reach from the nested bar | 40 px from the bar edge, label 3 px right of the bar | as measured |
| Delete | cross at the message | 10 px activation, 11 x 10 px cross 30 px below | as measured |
| Join bars | lines to the bar centre | lines meet the bar at right angles | right angles |
| Activity parameter labels | 2 px above, 6 px past the left end, from the middle on the right | 5 px above, 5 px past the left end, 4 px past the middle | as measured |
| Communication messages | 20 px arrows, 8 x 7 heads, 10 px off the link, across bends | 23 px, 9 x 11 heads, 14 to 17 px off, parallel to a segment, group colours #921B7D, #810401, #017501 | 23 px, 9 x 11, 15 px, label segment, `message_colors` |
| Use Case name width | 0.8 of the ellipse | at least 0.865 | 0.9 |
| Collaboration dash | 5 on, 3 off | 7 on, 4 off | 7 / 4 |
| Boundary icon | 1.2 aspect | 47 x 42 px | 47 / 42 |
| Actor (stand alone) | 0.5 aspect, head 0.5 width | 31 x 75 px, head 22, arms 28, hip 44 (`d-actor.png`) | as measured |
| Interaction Use | tab filled only | body filled with the gradient | body filled |
| Run state values | black, 6 px in | attribute colour, 23 px in | attribute colour, feature column |

### Remaining differences

Numbers at 100 percent. "EA" is the screenshot, "ours" the mirrored scene rendered at scale 1.

| Family (screenshot) | Difference | EA | Ours |
|---------------------|------------|----|------|
| all | Glyph stems: GDI hints Tahoma stems onto whole pixel columns; our outlines are unhinted | 1 px stems with fringes | stems often spread over 2 columns |
| all, ClearType | Text smoothing gamma and filter are inferred | GDI ClearType | 1-2-3-2-1 filter, contrast 0.8 |
| class (`exampleofaclassdiagram.png`) | Attribute compartment of a one-attribute class | 26 px (4 above, 9 below) | 21 px (4 / 4); `classemployee.png` shows 21 px, so not changed |
| class | Self association labels | "#Parent 1" above the loop, "+Child 0..*" below, role and multiplicity on one line | four separate labels around the loop |
| class | End labels at the AddressBook / ContactGroup composition | 20 px along the line from the end | 3 px (the rule of the other ends) |
| sequence (`exampleofasequencediagram.png`) | Lifeline dash | 6 on, 3 off (aliased capture) | 6 on, 4 off; `d-lifeline.png` shows 7 / 4 |
| sequence | Note text | starts 14 px below the top | centred (as `d-note.png` and `exampleofausecasediagram.png`) |
| sequence | Self message return | 16 px lower for "check" | 15 px |
| state machine (`exampleofastatemachineorstatechart.png`) | Pseudostate label distance | 15, 6 and 11 px below the node (user placed) | 3 px |
| state machine | Short vertical [Send] label | 2.5 px above the mid-point | 4 px |
| state machine | Two line transition label | 2 to 3 px higher | |
| activity (`activity-decision-6260.png`) | Bent [Order Rejected] guard | 7 px right of the segment centre (125 percent capture) | segment centre |
| use case (`exampleofausecasediagram.png`) | Actor in a use case diagram | 40 x 77 figure stretched to its box, head 27 px, arms 33 px down, hip 54 px, no head shadow | 31 / 75 proportions of `d-actor.png`, head shadow |
| use case | Shadows | 2 px soft (#C0BFBE, #EFE7DE) | 3 px #C0C0C0 |
| use case | Note | gradient flat to the middle, fold 12 px with a #D0D4CD triangle, text 24 px down | full width gradient, fold 11 px, text centred |
| object (`exampleobjectdiagram.png`) | Rectangle corners | solid black | anti-aliased #3F3D39 |
| deployment (`exampleofadeploymentdiagram.png`) | Node front face | vertical gradient, darkest at the top over 20 px; no shadow; top face unfilled; no divider under the name | horizontal gradient, shadow, top face filled, divider |
| deployment | Name breaks | after the colon ("216.239.46.96 :" / "Ethernet Adaptor") | before it |
| deployment | Stereotype icons (server, padlock, monitor) | drawn | not drawn |
| deployment | Frame | covers the canvas; title regular, 5 px in | fits the content; title bold, 7 px in |
| communication (`exampleofacommunicationdiagram.png`) | Object names | bold, not underlined | bold, underlined (Objects are underlined in `exampleobjectdiagram.png`; these elements are probably not Objects) |
| communication | Segment a message sits on | first or second segment, no rule found | the label segment |
| communication | Messages on the Actor link | 9 px dashes without heads, message 1 on top, 25 to 27 px apart, link line hidden | arrows 14 px apart, message 1 nearest the link |
| interaction overview (`exampleofaninteractionoverviewdiagram.png`) | `ref` tab | 33 x 19 px | 37 x 16 px |
| interaction overview | `ref` name | 10 px right of centre, 7 px above | centred |
| interaction overview | Flow names | beside the line near an end (user placed) | straddling the line at its middle |
| package (`package-diagram-8220.png`, 125 percent) | Content row pitch | 18 px | 19.2 px |
| package | Content icons | 12 x 15 class icon with coloured bands, folder icon for packages | 11 x 12 box, class icon for every item |
| package, component | Shadow | #C6C2C2 then #D1D1D1 twice | #D1D1D1 |
| package, component | Export frame | follows the diagram extent | fits the content |
| package, component | Lines at 125 percent | crisp | routes snap to half pixels at 100 percent and blur at 125 percent |
| component (`hyperlinkexample-9026.png`) | UML 1.x component notation | two 25 x 12 px rectangles on the left edge | corner icon |
| component | Ball interfaces | connector coloured border (#69738C), fill #FAF1EC, no shadow | element border and shadow |
| composite structure (`collaborationarrangement.png`) | Collaboration name with parts inside | at the top, 19 px down | centred |
| sample projects | Element sizes stored by other tools or EA versions (lutaml, ea-idl) | not verifiable: no baseline image of the samples | features clip where the stored size is smaller than our layout |

### Timing diagrams

Timing diagrams are drawn by the rules measured in Enterprise Architect 17.2 itself, recorded in [timing-diagrams.md](timing-diagrams.md). The first estimate from `exampleofatimingdiagram.png` (bands 160, 90 and 90 px, a 19 px ruler, ticks every 23.9 px) is superseded: that image is the same example diagram drawn at a different size.

## Enterprise Architect 17.2 (milestone M6)

With Enterprise Architect installed, its exports replace the documentation screenshots as the reference. `cargo xtask ea compare` exports the same diagram from both programs and compares them pixel by pixel; the raw values are in [vis-measurements.md](vis-measurements.md) ("Saved images" and "Default appearance"). The profile measured this way, `EA`, is the default (FR-VIS-094). VP-A to VP-D stay as they were: none of Enterprise Architect's 39 built-in diagram themes is its default look, and mapping stored themes onto profiles is FR-VIS-092.

| Topic | Before (VP-D default) | Measured in Enterprise Architect 17.2 | Value used now |
|-------|--------|----------|----------------|
| Element fill (FR-VIS-058) | flat #FDFAF7 | #FCF2E3, flat over the left 20 percent, then linear to lightness minus 0.07 | as measured, user fills too |
| Borders, names (FR-VIS-065) | #5A5A5A, #3C3C3C | #000000 | #000000 |
| Attributes, operations | #3C3C3C | #3C3C3C | #3C3C3C |
| Shadow (FR-VIS-068) | none | #AEAEAE, 3 px right and down, 1 px short at the far ends; none on notes | as measured |
| Corners | rounded 4 px | square | square |
| Font (FR-VIS-011) | Calibri 9 pt | Calibri 8 pt | Calibri 8 pt |
| Connectors (FR-VIS-236) | #5A5A5A | #4B4B4B, note links #B0B0B0 | as measured |
| Dashes (FR-VIS-246) | 7 / 3 scaled with the image | 7 / 4 at 100 percent, each growing by 2 px per added pen width; note links 4 / 3 | as measured |
| Notes (FR-VIS-024) | upright, centred, #000000 border | italic, from the top left (14 px down, 4 px in), #B0B0B0 border, folded corner #D4D0D4 | as measured |
| Frame and title tab | grey line, grey tab | black line, white tab, regular title | as measured |
| Name compartment (FR-VIS-139) | 8 px above and below the name | 9 above, 5 below; with a stereotype or keyword line above the name, 3 above and 6 below (class, interface, enumeration, data type) | as measured |
| Classifiers without compartments | name centred in the body | name at the top, as in the name compartment | at the top |
| Simple states | name centred | name 3 px below the top, no divider | as measured |
| Node faces (FR-VIS-160) | top: fill 60 percent towards white; right: gradient middle times 0.92 | the fill plus and minus 35 per channel (#FFFFFF and #D9CFC0 for #FCF2E3) | as measured, every profile |
| Diagrams showing their frame (FR-VIS-300) | the owner drawn as an element inside the export frame (sequence diagrams: the owner hidden) | `SF=1`: the owner placed on its own diagram is the frame, titled with the diagram's kind and name, tab #F7F3F7, regions in brackets, grown over elements sticking out of it; no export frame | as measured; sequence diagrams unchanged |
| Event subtype | NType 0 accept, 1 send (the user guide) | 0 drawn as a send signal, 1 as an accept event | as measured, read and written |
| Send and accept pentagons | inside the bounds | stroked through the corners, the point and bottom line on the right and bottom edges; name 2 px right, 1 px up | as measured |
| Fork and Join bars (Table VIS-T4) | black, the stored thickness, no shadow | #404040, 6 px at the top or left whatever the stored thickness, the element shadow | as measured |
| Decision names (FR-VIS-155) | right of the diamond | centred above it, the baseline 4 px above the top corner | as measured |
| Activities | radius 10, name centred below 90 px height | radius 15, name always at the top | as measured |
| Lanes (FR-VIS-186) | vertical when subtype 1, 19 px band, 1 px lines inside the bounds | vertical when the placement has `VPartition=1`, 20 px band, bold vertical names, 1.3 px lines on the edges shared by adjoining lanes | as measured |
| Frame keywords (FR-VIS-298) | dep, obj, cmp for composite structures | deployment, object, composite structure, custom | as measured |
| Exposed interfaces (FR-VIS-162) | ball or socket centred in the box | at the box's far end from the owner, the stem running to it; the ball with the gradient and a shadow | as measured |
| Ports (FR-VIS-161) | flat fill, label centred below | the gradient and a shadow; labels beside the Port's middle on the left and right sides, above and right of it on the top | as measured |
| Assembly (FR-VIS-163) | ball 12 px, socket 18 px, white ball at the route's middle | ball 13 px and socket 21 px apart (outline pixels), the ball filled with the element fill, at the middle of the middle segment | as measured |
| Circle notation (FR-VIS-165) | never read; ball the bounds' width | `Lollipop=1` in the placement's style; ball at most the height less 14 px, with the gradient | as measured |
| Parts in their classifier | gradient and shadow | flat, no shadow, a line above them closing the classifier's compartments | as measured |
| Page extent with Port labels (FR-VIS-303) | the drawn label text | the label's stored box, nearer the element | as measured |
| Component and Artifact names | centred in the whole width | centred clear of the corner icon, wrapped within the width less 42 px | as measured |
| Conjugated Port | `name: Type` | `name: ~Type` | as measured |
| Package contents icons (FR-VIS-137) | class, component, interface and folder drawn from rectangles, the class icon for every other kind | an icon per kind, drawn by Open Architect as the plain UML symbol at the cell size, offsets and colours measured on the exports (not copied from them) | as measured |
| Package edges and width (FR-VIS-156, FR-VIS-158) | right and bottom lines inside the stored bounds, the stored width | lines a pixel outside; at least the tab plus 10 px or the widest contents line plus 3 px | as measured |
| Deployment icons | a black outlined document for Artifacts; «server» and «DeploymentSpecification» as keywords | blue document icon, server icon, «deployment spec» | as measured |
| Text in saved images (FR-VIS-304) | the 100 percent layout scaled (13.67 px em at 137 percent) | laid out again at the em rounded (14 px), whole pixel origins | as measured |
| Text smoothing (FR-VIS-008) | ClearType: analytic coverage at three samples per pixel, 1-2-3-2-1 filter, contrast exponent 0.8; unhinted outlines | GDI ClearType: six bilevel samples per pixel across, one down; each stripe counts a one pixel window (seven levels); blend at gamma 1.2; black on white levels 00, 3A, 66, 90, B6, DB, FF; glyphs hinted by the font | as measured; hinted for the sub-pixel target without vertical supersampling |
| Auto Routing (FR-VIS-223) | an L from the centres, horizontal first | from the exit to the entry of the straight line between the attach points; an L across a horizontal and a vertical side, a Z through the middle of the gap otherwise | as measured |
| Orthogonal lines without line points (FR-VIS-232) | Auto Routing | vertical through the exit, horizontal level with the entry, cut back to the elements | as measured |
| Orthogonal Rounded radius (FR-VIS-232) | 10 px, corners not on whole pixels | 6 px, straight parts on whole pixels | as measured |
| Tree styles (FR-VIS-227) | bus 20 px from the target | bus 50 px before the target's side facing the source, the end in that side's middle | as measured |
| Lateral styles (FR-VIS-230) | Lateral Vertical leaving vertically | Lateral Vertical entering vertically (across first) | as measured |
| Line jumps (FR-VIS-238) | radius 4 px, up on horizontal lines, left on vertical ones | radius 6 px, to the right-hand side of travel | as measured |
| End markers (FR-VIS-243 to FR-VIS-245) | arrowhead half-width 5.5; triangle 15 by 14; diamond 20 by 11; hollow ones white | arrowhead half-width 6; triangle 16 by 12; diamond 19 by 10; hollow ones #FCF2E3 | as measured |
| Aggregation arrowheads (FR-VIS-244) | at the part when the direction points to it | at a navigable end the direction points to; beyond the diamond at the whole | as measured |
| Middle labels (FR-VIS-257) | 4 px from the line, lines left-aligned and stacked upwards | 2 px; the first line in place, further lines below; centred unless the label stores `ALN=0` or `ALN=2` | as measured |
| End labels (FR-VIS-258) | by the line's slope: 3 px along, 5 px beside horizontal and 8 px beside vertical lines | by the side of the element the end lies on (see the measurements) | as measured, within 0 px in ten directions |
| Public role scope (FR-VIS-264) | always `+` | only with `SPT=1` in the diagram's `StyleEx` | as measured |

Icons are drawn by Open Architect at the measured geometry, not copied: the type icons of Package contents, the Artifact and «server» corner icons and the «subsystem» fork are plain UML symbols built from rectangles, lines and ellipses (`type_icons.rs`). Only their cell size, offsets and colours come from the exports, which are third party material (decision D-12). They match Enterprise Architect on the probe diagrams about as well as copied pixels would: q-tabs 0.9595 exact, against 0.9600 for the exported pixels.

### Remaining differences in text

Measured on the showcase model at 137 percent (`cargo xtask ea compare`). Where a string sits at the same place in both images, most of its text pixels are now identical: 97 percent of the bold "Order" name's, 78 percent of the Order class's attribute and operation text (the rest mostly the visibility marks' different places). The remaining text differences have three causes.

| Difference | Enterprise Architect | Open Architect | Why not matched |
|------------|----------------------|----------------|-----------------|
| Glyph shapes across | GDI runs the font's instructions that move points across: some stems come out wider or shifted by one or two of the six samples, most visibly in the 15 px frame title at 137 percent, whose stems are 10 samples wide | the hinting target ignores those instructions, as FreeType's sub-pixel hinting does; title stems 7 or 8 samples | an interpreter that runs them as GDI does is not available in Rust; the title row's pixels differ by a sample at stem edges, not in placement |
| Frame title glyph positions | glyphs of the title drift up to 2 px left of Open Architect's over "class Domain model", the run starting 1 px further right | positions from the title's whole pixel advances | the tab width (the advance total) matches; GDI's per glyph rounding for this run is not identified yet |
| Strings placed differently | visibility marks, stereotype lines and some connector labels sit a pixel or more away | | layout, not rasterization: see the notation differences per family |
| Feature indent with an element font | the feature text starts after the visibility mark at a distance that grows with the element's font: 17 px for Calibri 8 pt, 21 px for Arial 10 pt, 25 px for Arial 12 pt, 31 px for Calibri 14 pt, 28 px for Courier New 9 pt (100 percent) | 3.8 average lowercase advances of the element font, rounded: within 2 px for Calibri at every probed size, 2.7 px off on average over nine faces, up to 9 px for Verdana and Arial at 20 pt | the column is not the GDI extent of any fixed string of up to five glyphs, not a multiple of GDI's average character width (it is for monospaced faces: 4 advances) and not proportional to the em; the approximation fits the 72 probe columns best of the simple models tried |
