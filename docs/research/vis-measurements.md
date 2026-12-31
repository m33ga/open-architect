# VIS raw measurement notes

Raw notes behind `docs/srs/05-diagram-appearance.md` (area VIS). Written for the calibration pass against a live Enterprise Architect install. No images are stored in the repository; every source is referenced by URL only.

## Method and source access

- Guide baseline: the public guide root `https://sparxsystems.com/enterprise_architect_user_guide/` redirects to version **17.2** (redirect observed through the Internet Archive on 2026-10-20). Version 18.0 paths return 404 for images, so 17.2 is the current public release.
- The HTML guide pages are behind a Cloudflare browser challenge and could not be fetched directly. Text was read from Internet Archive copies of the **17.1** HTML pages (`https://web.archive.org/web/<timestamp>id_/https://sparxsystems.com/enterprise_architect_user_guide/17.1/...`) and from the **17.2 PDF user guide series** (`https://sparxsystems.com/resources/user-guides/17.2/...`, cover date 2026-05-28), which are not challenge-protected.
- Guide images are not challenge-protected and were downloaded from `https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/<name>.png` (fallback 17.1). Further screenshots were extracted from the embedded rasters of the 17.2 PDFs (`basics/user-interface.pdf`, `modeling/modeling-fundamentals.pdf`, `model-domains/uml-models.pdf`, `model-domains/bpmn-models.pdf`, `model-domains/languages/archimate.pdf`, `model-domains/sysml-models.pdf`, `model-domains/requirement-models.pdf`, `guidebooks/software-modeling-fundamentals.pdf`). PDF image references below use the form `<pdf>#p<page>_<index>`.
- Tools: Node 24 with pngjs, jpeg-js and pdfjs-dist in the scratch folder `D:\univer\sem7\experiments\oa-research\vis\` (outside the repository). Measurements are single-pixel row/column scans (run-length listings of exact RGB values), darkest-pixel clustering for text colour, and dark-pixel bounding boxes.
- Caveat on text colour: screenshots use ClearType sub-pixel rendering, so glyph edges carry coloured fringes. Text colours below are the most frequent neutral core value, not the fringe values.
- Caveat on scale: the newer screenshots (file names with a numeric suffix such as `-8220`, `-9026`, and the PDF extracts of the same era) appear to be captured at **125 percent** (120 DPI): a Class measures 112 x 86 px where the documented default is 90 x 70, the grid pitch measures 12.5 px where the usual default is 10, and an open arrowhead measures 19 x 14 px versus 15 x 10 px in the classic 100 percent shots. Values from these images are given raw and, where marked, divided by 1.25.

## Palette profiles found in the screenshots

Four distinct appearance profiles occur in the guide images. The guide does not name the theme used for each screenshot.

| Profile | Where seen | Diagram paper | Element fill | Element border | Name text | Connector | Shadow | Gradient |
|---|---|---|---|---|---|---|---|---|
| A "classic" | most `d-*.png` UML reference images, `exampleofa*diagram.png` | #FFFBF0 / #FEFAEF (light cream, gradient) | #FCF2E3 / #FBF2E3 | #000000, 1 px | #000000, Tahoma-like 8 pt | #000000 | #C0BFC0, 3 px | horizontal, flat left part then darker to right edge, end colour about #E5DBCC |
| B "group style" | `package-diagram-8220.png`, `hyperlinkexample-9026.png`, `take-orders-status-colors-5723.png`, `activity-decision-6260.png`, `activity-merge-6261.png`, `bi-directional-information-flow--3.png`, ArchiMate `example-*-96xx.png`, BPMN PDF p33 | #FFFFFF | per element type (table below) | #9A8484, 1 px | #595959, Calibri-like 9 pt bold | #69738C | #C6C2C2 then #D1D1D1 x2 (3 px at 125 percent) | horizontal, left light to right darker across the whole width |
| C "grey line" | `compartmented-element.png` | white | #FDFAF7 top to #F2E0CE bottom | #6D6D6D | #3C3C3C | n/a | #BCBCBC, #CACACA, #CACACA, #DEDEDE (4 px) | vertical, flat top third then darker downwards |
| D "flat" | SysML PDF p3 to p44 (for example `sysml-models.pdf#p42_0`) | #FFFFFF | #FDFAF7 solid (blocks), #DAEAFC, #F1FBEF, #F5EDD8, #FAF9E6 for other kinds | #5A5A5A, 1 px | #3C3C3C | not measured | none | none; corners rounded radius about 4 px |

## Profile B (group style) colours per element type

All from screenshots at an apparent 125 percent; colours are scale independent.

| Element | Fill start (left) | Fill end (right) | Border | Source |
|---|---|---|---|---|
| Class | #FDFAF7 | #F6EADE | #9A8484 | bi-directional-information-flow--3.png row 50 |
| Package body | #FAF3F0 (solid) | #FAF3F0 | #9A8484 | package-diagram-8220.png row 130 |
| Package tab | #FAF3F0 | #F2E1D9 | #9A8484 | package-diagram-8220.png row 70 |
| Component | #F9EAEA | #F2D2D2 | #9A8484 | hyperlinkexample-9026.png row 120 |
| Requirement | #F1FBEF | #DCF5D7 | #9A8484 | take-orders-status-colors-5723.png row 100 |
| Activity / Action | #FDF1D9 | #FBE6BC | #9A8484 | activity-decision-6260.png row 222 |
| Decision / Merge | #CCE2A0 | #BFDB8A | #9A8484 (antialiased) | activity-decision-6260.png row 221 |
| Initial node | #9A8484 solid | | #9A8484 | activity-decision-6260.png row 221 |
| Provided interface ball | #FAF1EC | | #69738C | hyperlinkexample-9026.png row 183 |
| Note | none (white) | | #658A99 | take-orders-status-colors-5723.png row 200 |
| Legend | #F0F0F0 | | #D7D7D7, rounded | take-orders-status-colors-5723.png row 380 |
| BPMN Task | #FBF7DB | (gradient) | #9A8484 | bpmn-models.pdf#p33_0 row 150 |
| BPMN Start Event | #FCC5C2 | | #BD9C9B | bpmn-models.pdf#p33_0 row 158 |
| BPMN End Event | #FCC5C2 | #FAACA8 | #9A8484, 3 px | bpmn-models.pdf#p33_0 row 223 |
| BPMN Gateway | #CCE2A0 | | #9A8484 | bpmn-models.pdf#p33_0 row 157 |
| ArchiMate Business layer | #FFFFC0 solid | | #9A8484 | example-25--business-passive-structure-elements-9637.png histogram |
| ArchiMate Application layer | #C0FFFF solid | | #9A8484 | example-27--application-active-structure-element-9638.png |
| ArchiMate Technology / Physical | #C0FFC0 solid | | #9A8484 | archimate.pdf extracts (2 images with #C0FFC0) |
| ArchiMate Motivation | #C0C0FF solid | | #9A8484 | example-18..20-926x.png |
| ArchiMate Strategy | #FFC080 solid | | #9A8484 | example-21--capability--resource--and-course-of-action-9636.png |
| Requirement status bar Validated | #80FF80 | | #9A8484 | take-orders-status-colors-5723.png |
| Requirement status bar Approved (blue) | about #4F7FFF | | | same image, visual |
| Requirement status bar Proposed (yellow) | about #FFFF99 | | | same image, visual |
| Requirement status bar Mandatory (magenta in image) | about #FF00FF | | | same image, visual |

Other profile B text colours: element names #595959; connector guard/labels #595959; hyperlink text #00578C (hyperlinkexample-9026.png "Sample Diagrams : Class Diagram"); legend title and entries #003060; Note text #3C3C3C.

Profile B text in class compartments of `compartmented-element.png` (profile C): attribute text core about #8C4A2C (brown), operation text core about #375B1F (dark green), notes compartment text #696969 italic, compartment headings ("requirements", "constraints", "tags", "discussions") italic centred. Feature visibility symbols in a left column with feature names indented to about x=30 px from the element edge.

## Geometry measurements

| Item | Measurement | Source |
|---|---|---|
| Class default size | 90 x 70 px documented; 112 x 86 px measured at 125 percent | modeling-fundamentals.pdf p. "Autosize" ("for a Class, 90 x 70 pixels at 100% zoom"); bi-directional-information-flow--3.png |
| Element border | 1 px | all profiles |
| Element shadow, classic | 3 px band right and bottom, core #C0BFC0, outer pixels lighter | d-state.png row 37: 131 #98938F (antialias), 132 #AAA8A8, 133 #C0BFC0 |
| Element shadow, profile B | 3 px at 125 percent: #C6C2C2, #D1D1D1, #D1D1D1 (activity: #C0B9B9, #D1D1D1, #D1D1D1, #E2E2E2) | take-orders...5723.png, activity-decision-6260.png |
| Shadow offset | starts immediately at the border, offset equals band width, so a shape copy displaced by about 3 px right and down | same |
| Classic gradient | State 120 px wide: flat #FBF2E3 for x 12 to 70 then linear to #E5DBCC at x 129 (right 50 percent); Use Case similar | d-state.png row 37, d-usecase.png row 41 |
| Profile B gradient | linear across full width left to right, about 5 to 8 percent darker at the right | rows above |
| Profile C gradient | vertical; flat top portion then linear to the bottom | compartmented-element.png col 30 |
| Lifeline head | 90 x 50 px | d-lifeline.png col 57 (y 8 to 57), row 20 (x 12 to 101) |
| Lifeline dashed line | dash 6 to 7 px, gap 4 px, period 11 px, 1 px black | d-lifeline.png col 57 from y 59 |
| Dependency / realization dash (classic, 100 percent) | dash 8 px, gap 3 px, period 11 px | d-realizeclass.png row 43 |
| Dependency dash (profile B, 125 percent) | dash about 8.5 px, gap about 4 px, period 12.6 px (about 10 px at 100 percent) | package-diagram-8220.png row 117 |
| Open arrowhead (classic) | tip on element edge, wings 15 px back, half-width 5 px (half-angle about 18 degrees), 1 px strokes | d-dependencyclass.png x 152 to 167, y 46 to 56 |
| Open arrowhead (profile B, 125 percent) | 19 px long, half-width 7 px | package-diagram-8220.png x 344 to 363, y 110 to 125 |
| Composition diamond (classic) | 20 px long (tip on element edge), 11 px high, solid black | d-compose.png x 161 to 180, y 35 to 45 |
| Nesting circle-plus (profile B, 125 percent) | outer diameter 22 to 23 px (about 18 px at 100 percent), cross to the rim, fill #DFD9DA | package-diagram-8220.png col 454, row 182 |
| Provided interface ball (profile B, 125 percent) | diameter 20 px (about 16 px at 100 percent) | hyperlinkexample-9026.png row 183, col 361 |
| Component port rectangles (profile B, 125 percent) | 33 x 16 px, straddling the left edge, 5 px apart | hyperlinkexample-9026.png col 540, row 120 |
| Package tab (profile B, 125 percent) | tab height 27 px, tab width 150 px where body width 177 px | package-diagram-8220.png col 60, row 70 |
| Initial node (classic) | diameter 20 px, solid black | d-initial.png row 27 (x 21 to 40) |
| Activity Final (classic) | outer 21 to 22 px, inner solid dot about 10 px | d-final.png row 20 |
| Decision (classic) | 40 x 40 px diamond | d-decision.png row 30 (x 12 to 51), col 33 (y 10 to 50) |
| Fork/Join bar (classic) | 6 px thick, #3F3F3F / #404040 | d-forkjoinacross.png col 45 (y 13 to 18) |
| Fork/Join bar (later theme) | #464646 / #5A5A5A | credit-card-problem.bmp.png |
| Note dog-ear (classic) | fold size 11 px on a 123 x 60 note | d-note.png row 7 (top edge ends x 116), col 127 (right edge starts y 18) |
| Note fill (classic) | #F7F3F6 to #E0DCE0 horizontal gradient | d-note.png row 20 |
| State corner (classic) | top edge straight part begins 11 px in from the left edge at 1 px below the top, which fits a corner radius of about 16 to 17 px on a 120 x 60 State | d-state.png row 9 |
| Flat block corner (profile D) | radius about 4 px | sysml-models.pdf#p42_0 rows 80 to 86 |
| Object | 90 x 50 px (classic bbox) | d-object.png |
| Node / Device | 90 x 90 px including 3D depth (classic bbox 91 x 91) | d-node.png, d-device.png |
| Data Store | 90 x 50 px | d-datastore.png |
| Use Case | about 105 x 70 px bounding including label (classic) | d-usecase.png |
| Actor figure | 29 px wide figure; head circle about 21 px; arms at about 0.33 of the height | d-actor.png |
| Diagram frame on export (profile B, 125 percent) | frame line at x=8, y=8 from the image edge, 1 px black; title tab 26 px high; tab right side vertical for 7 px then a 45-degree chamfer of about 18 px; title text black, starts 7 px from the frame | activity-decision-6260.png rows 8 to 34 |
| Diagram frame on export (profile D) | frame 1 px #5A5A5A; tab fill #DCDCDC, tab height 30 px, chamfer about 18 x 22 px; header text "bdd [package] Name [Name]" with the kind keyword bold | sysml-models.pdf#p42_0 |
| Selection | 8 x 8 px handles, white fill with border in the element line colour, placed outside the element at corners and edge mid-points; hatched band 8 px wide outside the element, 1 px black diagonal lines every 4 px | modeling-fundamentals.pdf#p81_1 (125 percent capture) |
| Grid | dots #BFBFBF, single pixel, pitch 12 to 13 px at 125 percent (10 px at 100 percent) | modeling-fundamentals.pdf#p81_0 |

## Documented values (for cross-reference)

- Renderer options Basic (GDI32, no anti-aliasing, no gradients), Enhanced-1, Enhanced-2 (GDI+): user-interface.pdf "Diagram Appearance Options".
- Element Border Width 1, 2 or 3 px; Default Appearance border width 1 to 5; style panel line width 1 to 5: same page, "Set an Element's Default Appearance", "Style Panel".
- Connector Pen Width 1 to 4 px; default routing Direct, Routed, Custom, Square or Rounded: "Connector Display Options".
- Gradient Fill Amount default 80 percent; Tint Amount default 0 percent, range -50 to +50: "Diagram Gradients and Background".
- Page border styles Solid (default), Dash, Dash (with white line), Dot, Dot (with white line), Chiselled: same page.
- Handle size Small 8 px (default), Medium 12, Large 16; handle colours White, Light Gray, Dark Gray, Black, Use Highlight; highlight default Aqua; Rect Style Normal or Thin; handle position Outside, Inside or Hidden: "Diagram Behavior Options".
- Hand Drawn font default Segoe Print: "Diagram Appearance Options".
- Scale Saved Bitmaps default 137 percent, choices 100 to 400 percent; image memory limit default 48 MB; image clipped to the bounding rectangle of all elements: "Diagram Options", "Save Diagram Image to File".
- Save formats: BMP, GIF, EMF, WMF (placeable), PNG, JPG, TGA, SVG: "Save Diagram Image to File".
- Requirement status default colours: Proposed yellow, Approved blue, Validated green, Mandatory orange, Implemented black: "Color Coded Requirements Status".
- Communication message colours: group 1 black, 2 red, 3 green, 8 groups then repeat: "Communication Message Colors". Enterprise Architect 17.2 draws nine before repeating (see "Communication messages" below).
- Shape Script methods and attributes: modeling-fundamentals / mdg-technologies "Drawing Methods", "Shape Attributes", "Color Queries", "Sub-Shapes", "Reserved Names".
- Custom Draw Style: shapes Rectangle, Rounded rectangle, Ellipse, Diamond, Triangle, Polygon 5 to 10 sides; opacity 0, 25, 50, 75, 100 percent; icons 16, 24, 32 (default) px; stacks 1 to 4, direction NE default: "Custom Diagram Styles".
- Sequence focus-of-control width 0 to 20 points: "Sequence Diagram Options".
- Zoom step 10 percent per click: "Pan and Zoom a Diagram".

## Not found in public sources

- Names and exact contents of the built-in Diagram Themes (no guide page lists them).
- Default diagram font face and size (inferred Calibri 9 pt for profiles B to D and Tahoma 8 pt for profile A from glyph shapes).
- Element Group Style colours for element types not shown in any measured screenshot.
- Default sizes for most elements other than Class.
- Exact gradient formula, tint and fill-amount mapping.

## Fidelity round measurements (100 percent unless noted)

Taken while mirroring the screenshots in `tests/fidelity/uml/` (decision 0007). Rows and columns are screenshot pixels.

| Item | Measurement | Source |
|---|---|---|
| Text em size and widths | Tahoma regular and bold names and features have exactly the `hdmx` advances of Tahoma at 10 px em: "getPrimaryContactMethod() : String" 163 px (ink 39..199), "getEmailAddress() : String" 118 px, bold "AddressBook" 67 px (ink 65), "ContactGroup" 68, "Account" 40 | exampleofaclassdiagram.png rows 326 to 429 |
| Calibri widths | "Crumple Zones on front and rear" ink 172 px, bold "Bodywork" ink 54 px: rounded design advances at 13 px em (174, 55); mono hinted advances would be 178 | compartmented-element.png rows 166 to 182 |
| Calibri widths, 125 percent | "NetAbstract" ink 67, bold "Controller" ink 58, "+ ConnSeg" ink 56: design advances at 14 px em | package-diagram-8220.png |
| Feature pitch | 13 px (Tahoma 10 px em); 17 px (Calibri 13 px em) | exampleofaclassdiagram.png, compartmented-element.png |
| Classic name compartment | 27 px high (border to divider), name cap 12 px below the top border | exampleofaclassdiagram.png col 60, 590; associationclassdiagram.png col 20, 330; classemployee.png col 100 |
| Classic feature compartments | operations 4 px above the first and 4 px below the last line; attributes 4 above and 9 below (one class example) or 4 / 4 (`classemployee.png`) | as above |
| Classic attribute text | #800000 exact; ClearType core #870008 / #890000 | classemployee.png, exampleofaclassdiagram.png, associationclassdiagram.png |
| Vertical transition labels | label box 13 px high centred on the line, bottom 1 px above the line's mid-point, line hidden behind the box (opaque labels) | exampleofastatemachineorstatechart.png col 34, 205, 276 |
| Bent transition labels | "[Send]" 105..137 centred on the horizontal segment 69..172; "Account Limit Reached [HighPriority]" starts at 332, 5 px right of its bend at 327, second line left aligned | same |
| State divider | 16 px below the top border (top 88, divider 104) | same, col 40 |
| Sequence actor head | figure 11 x 31 (x 21..31, y 15..45), head 10 px, arms row 30, hip row 35; aliased | exampleofasequencediagram.png |
| Sequence boundary head | bar at x 113, circle 42 px (117..159 x 15..56), 2 px shadow #C0BFC0 | same |
| Sequence entity head | circle 43 x 42 with the underline row 57 (512..554) | same |
| Sequence head names | ":Order Screen", ":Order", ":Payment" bold with underline 2 rows below the baseline; ":Customer", ":Shopping Cart" regular, no underline; rectangle names cap 6 px below the top | same |
| Self message | bar 611..620, loop from 621 to 662 at y 482, down to 498, back to the nested bar 616..625 x 498..508; "check" label box 624..652 x 469..481 | same |
| Delete | message at y 298, activation 298..308, cross 428..438 x 334..343, stem ends at the cross | same |
| Lifeline dash, aliased capture | 6 on, 3 off | same, col 26, 433 |
| Message label | bottom of the 13 px line box on the message line | same, "getCart" |
| Communication message arrows | 23 px including a filled head 9 long and 11 wide, 14 to 17 px from the link; colours #921B7D, #810401, #017501 for groups 1 to 3 (lines measured, not text) | exampleofacommunicationdiagram.png col 193, row 136, row 360 |
| Collaboration dash | 7 on, 4 off along the top of the ellipse | d-collaboration.png row 9 |
| Activity parameter labels | 5 px above the node; left side label ends 5 px past the node's left end; right side label starts 4 px past the node's middle | simpleactivitydiagram.png |
| Stand alone actor | figure 31 x 75 (x 11..41, y 8..82), head 22 px, arms row 36, hip row 52 | d-actor.png |
| Object name | bold and underlined, 90 px wide in a 100 px Object | exampleobjectdiagram.png |
| Deployment node instance names | bold, every wrapped line underlined; run state values #8B0000 core, 23 px from the node's left | exampleofadeploymentdiagram.png |

## Saved images (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect 17.2's own image export (`Project.PutDiagramImageToFile`, PNG) of probe projects built for the purpose: one 100 x 70 class at (100, 100), classes of 30 x 30 in rows and columns 100 px apart over diagrams of 230 to 2330 px, exported with "Scale Saved Bitmaps to" (`IMG_SCALE_FACTOR3`) at 100, 110, 125, 137, 150, 175, 200, 250 and 300 percent, and "Frame saved images" (`SAVE_IMAGE_FRAME`) on and off. Each value was set for the export and restored after it. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Page at 100 percent, frame on | image = content + 70 x 73 px; content from x = 35, y = 43; frame line 1 px at x = y = 6 and at width - 6, height - 6; tab bottom line at y = 26 (20 px below the frame line) | class at (100, 100): image 170 x 143, border pixels x 35 to 134, y 43 to 112 |
| Page at 100 percent, frame off | image = content + 20 x 20 px; content from x = y = 10 | probe diagrams |
| Content | elements' bounds, connector routes and labels; shadows are not counted | the shadow of the last class lies inside the right margin |
| Image size at scale s | round(s x page side) in most diagrams; about one diagram in three is one pixel less in height or width (277 instead of 278.11, 825 instead of 826.11; 232 instead of 232.9), a rounding inside Enterprise Architect not reproduced | sizes of 16 probe diagrams at 137 percent |
| Content scale | the scale rounded to sixtieths: 41/30 (1.3667) at 137 percent, the scale itself at 110, 125, 150, 175, 200, 250 and 300 percent; element corners at round(page coordinate x content scale), half up | border positions of 24 x 17 boxes in each probe diagram |
| Frame at scale s | 1 px line in image pixels at round(6 s) and at round((page side - 6) s): x = 6, 7, 8, 8, 9, 11, 12, 15, 18 for the scales above | same |
| Title tab at scale s (8 point Calibri) | height 20, 21, 23, 26, 29, 35, 38, 48, 57; vertical part of the right side 6, 5, 6, 7, 8, 10, 10, 13, 15, then a 45 degree chamfer; title em 10, 11, 13, 15, 15, 18, 20, 25, 30 px; title origin 5, 5, 5, 6, 7, 7, 9, 13, 15 px right of the frame line; line box top 3, 3, 3, 3, 5, 5, 6, 8, 9 px below it; the tab's right side 20, 22, 24, 26, 30, 35, 40, 49, 61 px after the title's advance width | title "class s300" at every scale |
| Title weight | regular, in the diagram font; kind and name in one run ("class Domain model") | stem widths at 300 percent match regular Calibri |
| Text smoothing | GDI ClearType in the PNG itself, not grey: orange fringes left of dark stems, blue right, no grey rows at horizontal edges. Black on white uses only the channel values 00, 3A, 66, 90, B6, DB, FF (0 to 6 sixths of a pixel wide window of samples, six samples per pixel). #3C3C3C text on the element gradient gives per channel the values of those levels blended at gamma 1.2 with that channel's background (C1, A2, 82 on #FC; 5B on the blue channel's #E1) | frame titles of the seven showcase diagrams; "placedAt: DateTime" in the Domain model |
| Stems at 137 percent | the "l" of the 15 px title: FFB666 000000 66B6FF (10 samples); the "l" of 14 px attribute text: 7 samples | same |
| Element borders at scale s | as wide as s (1.37 px at 137 percent), centred on the pixel column round(x x content scale) for widths under 2 px; a 2 px or wider pen covers its whole pixels to the left and right of that column as GDI pens do | border coverage at every scale |
| Shadow | the element's rectangle moved 3 px right and down at 100 percent (3 s px at scale s), one pixel short at its right and bottom ends, #AEAEAE; at 137 percent the pixel next to the border is #8E8E8E where the border's anti-aliasing covers it | probe exports |

## Default appearance (Enterprise Architect 17.2, measured locally)

Enterprise Architect's look with no diagram theme chosen. That is the out of the box state: no theme key in `HKCU\Software\Sparx Systems\EA64\EA\OPTIONS`, and diagrams stored with `Theme=:119` or no theme in `t_diagram.StyleEx`. It is measured from its exports of the probe project's diagrams at 100 and 137 percent, of the website showcase model, and of Enterprise Architect's example model. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Paper | #FFFFFF | every export |
| Element fill | #FCF2E3, flat over the left 20 percent of the element, then linear to the right edge. The gradient is horizontal only; every row is the same | class 100, 200 and 1000 px wide: first change at 20, 41 and 203 px, last change 2 to 25 px before the right border |
| Gradient end | the fill with its HSL lightness lowered by 0.07, hue and saturation kept: #FCF2E3 to #F9E3C3 | 16 classes filled #FF0000, #00FF00, #0000FF, #808080, #FFFFFF, #000000, #FCF2E3, #FAF1EC, #C0C0C0, #FFFF00, #804000, #E0E0FF, #99CCFF, #FFCC99, #F7F3F7, #DCDCDC (`BCol` in `t_diagramobjects.ObjectStyle`): every end colour within 0 of lightness minus 0.07 (white ends at #EDEDED, #808080 at #6E6E6E) |
| User fill | the same gradient from the user's colour; a user line colour (`LCol`) colours the border | probe class with `BCol` light blue and `LCol` red |
| Element border | #000000, as wide as the scale (1 px at 100 percent, 1.37 px at 137) | probe exports |
| Shadow | #AEAEAE, the element's rectangle moved 3 px right and down and 1 px short at its right and bottom ends; notes have none | probe class: shadow columns 135 and 136 right of a border at 134, rows from 46; showcase note |
| Element names | #000000, bold, Calibri 8 pt (10 px em at 100 percent) | showcase and probe |
| Attributes, operations | #3C3C3C | showcase "email: String", probe Customer |
| Connectors | #4B4B4B, as wide as the scale: a 1 px #4B4B4B line at 100 percent, at 137 percent #4B4B4B with #DDDDDD sides. Dashes 7 px with 4 px gaps at 100 percent, 7.7 and 4.7 at 137, 9 and 6 at 200: each grows by twice the added pen width | probe dependency at 100, 137 and 200 percent: periods 11, 12.5 and 15 px |
| Connector labels | #000000 | showcase multiplicities |
| Note | fill #F7F3F7 (solid), border #B0B0B0, folded corner filled #D4D0D4, text #000000 italic starting at the top left; note links #B0B0B0, dashes 4 px with 3 px gaps at 100 percent (periods 7, 8.4 and 11 px at 100, 137 and 200 percent). Text line top 14 px below the note's top, 4 px in from its left | probe and showcase notes |
| Initial and final nodes | #000000 | example model activity diagrams (harness baseline) |
| Large containers (composite activities and states) | the gradient's flat part is narrower: #FBEDD8 at the left edge to #F9E3C3 | example model d38 (harness baseline) |
| Frame | black lines, title tab filled white | probe exports |
| Note styles | `StyleEx` `NS` of the Note element. `NS=0` or none: the folded corner. `NS=3`: a plain rectangle with a pin, a disc of 19 to 20 px centred on the middle of the top edge 5 px below it, #C0C0C0 with a #6C6C6C rim, a #E3E3E3 disc 6.5 px in radius 1 px left of and 0.5 px above its centre and a white highlight 4 to 5 px in radius 2 px up and left; the text 3 px lower than on a folded note. `NS=4`: a plain rectangle with a band from #E9DEE9 2 px below the top edge to the note colour 12 px lower, the text 8 px lower. `NS=5`: a plain rectangle with a grey (#898B8D) paper clip over the top left edge, 12 to 30 px from the left and 3 px above to 15 px below the top, the text 8 px lower. `NS=1` and `NS=2` add a "Modified" date header (not drawn by Open Architect) | probe notes at 100 percent; the example model has about 100 `NS=3` and 20 `NS=5` notes |
| Lifeline heads | rectangle heads `name: Classifier` regular, not underlined; analysis icon heads a circle 5/6 of the head's smaller side (42 px in a 50 px head) centred at the top of the head, the boundary bar 4 to 5 px to its left and spanning all but 7 percent of the circle at each end, the control arrowhead's tip at the top of the circle with arms 0.16 of the diameter long and 0.14 up and down; stems dashed 7 px on, 4 px off, down to the lowest lifeline bottom | probe heads at 100 and 137 percent, `docs/research/sequence-storage.md` section 5 |
| Fragments | Combined Fragment tab 20 px high (its bottom line 20 px below the top line), filled with the element gradient, bold operator and name 5 px from the left; its right side runs 7 px down and then 12 px left to the bottom, 4 px right of the text (`ref` 32 px wide, `loop n` 44); the text baseline 13 px below the top. Body transparent. A one pixel #5D5D5D shadow right of the right edge from 2 px below the top and below the bottom edge from 2 px right of the left. First guard 2 px below the tab (its text 6 rows lower), the others 5 px below their divider, 5 px from the left. Operand dividers black, dashed 4 px on, 3 off | probe fragments at 100 percent |
| Interaction Uses | the `ref` tab as on fragments; the body filled flat with the element fill (#FCF2E3), no gradient, and the element shadow; the name bold, centred across, its line box 3/10 of the height plus 1 px below the top (the cap 14, 20 and 30 px below the top of refs 30, 50 and 80 px high) | probe refs at 100 percent |
| Communication messages | every Message at the middle of its link, moved by the offset of its diagram link (`SX` right, `SY` up in `t_diagramlinks.Geometry`, which wins over a stale `PDATA5`; Enterprise Architect stores 20 px steps); the label's left edge half its width (in whole pixels) left of that point; the label centred there, its middle 1 px below the arrow, coloured with the arrow. Beside a level link the arrow runs on the line, 24 px long, its tail 13 px past the label's half width in whole pixels in the way the Message goes (14 px past the ink); beside an upright link it runs 10 px off the line on the right when going down (left going up), from 35 to 12 px before the label's middle, the label on the other side of the line. A sloping link places its Messages by its rise over run: up to 0.3 as a level link, the arrow turned to follow the link; up to 0.5 the label on the link and the arrow parallel to it below the link, going down pointing at the label's lower near corner from 5 px before it and 5 px below the point (below the label instead, its tail 35.5 px before and 18 px below the point, once its tail would be more than 55 px from the point), going up ending 8 px before and 17 px below the point; up to 1.5 the label beside the link as on an upright link and the arrow 11 px off the link on the left of the way it goes, ending 8.5 px before the point on a link falling to the right and 19.5 px on one rising to the right (with labels narrower than about 45 px, 33 px at 45 degrees, Enterprise Architect places it beside or below the label instead); steeper, as on an upright link, the tip 10 px across from the link at its height (9 px right going down, 11 px left going up). Arrows along a sloping link are 22 px long. Heads filled, 8 px long and 10 wide; replies dashed 8 px on, 3 off, then drawn through an open head. Colours by the group the number starts with, repeating after nine: black, #800000, #008000, #000080, #FF0000, #00FF00, #0000FF, #808000, black. Participants drawn as analysis icons use a circle 5/6 of the smaller side, at the top, as lifeline heads do | probe communication diagrams at 100 percent, example model diagram 140 |

The built-in diagram themes are stored in EA.exe as `<DiagramThemes>` XML (39 themes, colours as COLORREF 0x00BBGGRR). "Enterprise Architect 17", for example, is Paper #FFFFFF, fill #FAF1EC, line #9A8484, text #595959, Carlito 8 pt, `GRADSTART` 80 and `GRADLUM` 51. None of them is the default above: with no theme chosen, Enterprise Architect draws its own built-in look.

## Feature compartments (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 percent of probe projects built for the purpose (classes, interfaces, enumerations, objects and components with and without features, stereotyped features, abstract and static features) and of the example model's class, composite structure and deployment diagrams. The default look and no diagram options changed. Offsets are from the element's left border; baselines are the bottom row of a line's ink. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Empty compartments | none: a Class, Interface, Enumeration, Data Type or Component without attributes draws no Attributes compartment, and without operations no Operations compartment. A featureless classifier is a name compartment only | probe classes Base, Sub, Real (no features), Alpha (attributes only); example model "Stock", "Books", "Computer" (composite structure properties) |
| Feature lines | first baseline 13 px below the divider, 13 px pitch, compartment 8 px below the last baseline (21 px for one line) | probe Statics, Groups |
| Visibility symbol | ink from 5 px | probe Statics: `+`, `#`, `~` at 40 for a border at 35 |
| Feature text | from 22 px after a visibility column | probe Statics: 57 for a border at 35 |
| Static features | underlined, the underline 3 px below the baseline, as wide as the text | probe Statics `count: int`: baseline 83, underline row 86 |
| Abstract | an abstract Class's name and abstract operations are italic; an Interface's name and operations are upright though Enterprise Architect stores every Interface with `Abstract = 1` | probe AbstractOne, IOps, IFace |
| Stereotyped features | grouped: the features without a stereotype first, then one heading `«stereotype»` per stereotype in name order, the features with it below and without the stereotype in their own line. The heading starts 12 px in, in the compartment's text colour; its baseline is 17 px below the previous baseline (4 px more than the pitch), the features below it keep the 13 px pitch. Operations are grouped the same way | probe Groups: `plain: int`, `«column»` (baseline 100 after 83), `col: String`, `«id»`, `idA: int`, `idB: int`; operations `run(): void`, `«Create»`, `make(): void`; probe Holder with one `«enum»` attribute |
| Enumeration | every attribute is a literal: its name only, no visibility, stereotype, type or initial value, 22 px in, where the attributes go (operations follow in their own compartment), whatever its literal flag (`IsLiteral` in `t_attribute.StyleEx`), stereotype or type | probe Mixed: a flagged literal, `+ typed: int` and `- priv: String` all shown by name; example model OrderStatus, whose literals are private `«enum»` attributes typed `Integer` |
| Instance names | `name: Classifier`, the colon on the instance name and one space after it, for Objects, Parts, Node, Device and Execution Environment instances and Lifelines | probe acc1 ("acc1: Account"), web1 ("web1: Server", underlined); example model "BookStock: Book[BookCount]", "records: Computer"; sequence head "web: WebShop" |
## Feature column with an element font (Enterprise Architect 17.2, measured locally)

A probe of 72 classes, each with one private attribute `nnnn` and its own font (`FontName`, `FontSize` through automation): Calibri, Arial, Tahoma, Verdana, Segoe UI, Times New Roman, Courier New, Consolas and Georgia at 8, 9, 10, 11, 12, 14, 16 and 20 pt, exported at 100 percent without a frame. The text origin is the first ink column minus GDI's hinted left side bearing of `n` (`GetCharABCWidths` at that size). The images are not stored (decision D-12).

- The font's em is the point size times 96 / 72 cut to whole pixels (8 pt 10 px, 11 pt 14 px, 14 pt 18 px, 20 pt 26 px), as for the diagram font.
- The visibility symbol stays 5 px in (4 to 6 px of ink with the symbol's own side bearing).
- The column from the symbol's origin to the text's origin, in px, at 8 / 9 / 10 / 11 / 12 / 14 / 16 / 20 pt:

| Face | Column |
|---|---|
| Calibri | 16, 21, 21, 24, 28, 31, 34, 45 |
| Arial | 17, 20, 21, 22, 25, 29, 34, 40 |
| Tahoma | 22, 28, 30, 31, 36, 40, 44, 55 |
| Verdana | 26, 30, 33, 34, 39, 43, 50, 64 |
| Segoe UI | 17, 20, 22, 24, 27, 32, 35, 44 |
| Times New Roman | 19, 21, 24, 25, 28, 32, 36, 46 |
| Courier New | 24, 28, 31, 31, 39, 44, 52, 64 |
| Consolas | 20, 28, 28, 32, 36, 40, 47, 56 |
| Georgia | 18, 23, 26, 26, 30, 33, 38, 48 |

- Monospaced faces give 4 advances (GDI's `tmAveCharWidth` there) within a pixel. Proportional faces do not follow 4 `tmAveCharWidth`, the alphabet average of `GdiGetCharDimensions`, the em, or the GDI extent of any fixed string of up to five glyphs (an exhaustive search over printable ASCII finds none for Calibri, Arial or Segoe UI alone).
- 3.8 times the average lowercase advance at the em fits best of the simple models tried: Calibri within 2 px at every size, 2.7 px off on average, worst Verdana 20 pt (9 px narrower) and Arial 20 pt (8 px wider).
- The diagram font's column is 16 px for Calibri 8 pt here too; Open Architect keeps its calibrated 17 px for elements without a font of their own.

## Packages (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 and 137 percent of probe projects: Packages 120 to 300 px wide with a one letter name, two long names, a stereotyped Package, and Packages listing classes, components, interfaces, actors, use cases, requirements, artifacts, data types, enumerations, nodes, objects, signals and a child Package. Offsets are from the Package's left border and the tab's top at 100 percent. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Tab width | 110 px for every short name, whatever the body width; a longer name gets its width plus 20 px (ink from 5 px, 15 px of space after it); the tab's right line lies at the tab width from the left line | tabs of 110 px over bodies of 120, 130 and 300 px; "Wide package name here" 123 px, "A rather long package name" 134 px |
| Least body width | the tab plus 10 px, or the widest contents line plus 3 px: Enterprise Architect draws a Package stored narrower than that wider | Packages stored 60, 90, 100 and 110 px wide drawn 120, 120, 144 and 149 px wide |
| Edges | the right and bottom border lines lie at the stored width and height from the left and top lines, one pixel further out than a Class's | probe "P" bodies 120 px wide: lines at x 135 and 255, rows 43, 63 and 103 |
| Tab height | 20 px for a name (the tab's bottom line is the body's top line), the text line 3 px below the top and 5 px in; 36 px with a stereotype line, the stereotype line 3 px below the top | "Empty": lines at 43 and 63; "Stereo" with «framework»: lines at 223 and 259 |
| Fill | the tab has the element gradient over its own width (flat over its left 20 percent); the body is #FCF2E3 throughout | rows through the tab and body of each probe Package |
| Shadow | the outline of tab and body together | probe Packages |
| Contents | one line per child, by name ignoring case, 16 px apart from 4 px below the tab; a 16 px icon cell 2 px in and starting a pixel above the line; "+ Name" from 23 px; Interfaces in italics; a child Package with a folder icon and "+" | probe "Full", "Items", "Kinds", "Sub" |
| Icons | 16 px cells; Open Architect draws its own symbols at the measured geometry and colours (`crates/oa-notation/src/shapes/type_icons.rs`): class and other classifiers, component, interface, package folder, actor, use case, requirement, artifact, data type, enumeration, node, object and signal | probe "Full", "Items", "Kinds", "Sub" |
| «subsystem» | the keyword gives way to a fork icon (13 x 17 px) 28 px before the tab's right line and a pixel below its top; the tab is 25 px tall, the name where it is in a plain tab | probe "Stereotyped": legs at x 638 and 648 under a tab line at 665 |

## Deployment elements (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 percent of probe Nodes, Devices, Execution Environments, Artifacts and Deployment Specifications. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Artifact icon | a 12 x 14 px document framed #577AC1 on #DDF8F0 with grey lines and a folded corner, 18 px before the right edge and 7 px below the top | probe app.jar: x 137 to 148, rows 230 to 243 on a box from x 35 to 154 and row 223 |
| Deployment Specification | «deployment spec» over the name, which is bold italic | probe web.xml, spec |
| «server» Node | a 9 x 14 px server icon, black outline on white with blue and red marks, 26 px before the right edge and 15 px below the top, in place of the keyword; the name stays where it is without a keyword | probe Stereo: x 550 to 558, rows 378 to 391 on a Node from x 415 to 575 and row 363 |
| Node edges | the front face's right line on the depth faces' left edge (152 px from the left of a Node 160 px wide), its bottom line at the stored bottom | probe Server: lines at x 187 and 195, row 143 |
| Stereotype spelling | the first stereotype as the element row spells it: «executable» and «service» although the profile names them Executable and Service | probe stereo.jar and Stereo |

## Ports and exposed interfaces (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 percent of probe Components with Ports and provided and required interfaces on every side, an Assembly between a Port's provided interface and a Component, and Interfaces in circle notation of 10 x 10 to 100 x 40 px. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Port | stored 15 x 15 px, centred on the owner's border, with the element gradient and a shadow | probe pTop: x 104 to 118, y 83 to 97 on a border at 91, shadow columns 119 and 120 |
| Port label | left side: below, its right end 9 px before the Port's right edge; right side: below, from 3 px past the middle; top side: from 3 px right of the Port, its line 8 px above the Port's top; bottom side: below, centred; the line 3 px below the Port on the bottom, left and right sides | probe p1, p2, pTop, pBottom |
| Exposed interface box | 40 x 13 px along the owner's side (13 x 40 on top and bottom), from the owner's edge outwards | `t_diagramobjects` rectangles Enterprise Architect writes |
| Ball | 13 px across at the far end of the box, the element gradient, black outline, a shadow; the stem a 1 px black line from the owner's edge | probe ILeft: ball x 35 to 48, stem x 49 to 74 on row 137 |
| Socket | a half circle of 13 px at the far end, opening away from the owner, the stem up to it | probe IRight: arc x 260 to 267, rows 131 to 144 |
| Interface label | left and right sides: below the box (line 3 px below), its end 3 px inside the owner's edge on the left side and its start 4 px outside it on the right; top side: above the ball, centred, the line ending 1 px above it; bottom side: below, centred (line 2 px below) | probe ILeft, IRight, ITop, IBottom |
| Assembly | ball 14 px across with its outline (outline pixels 13 apart), filled flat #FCF2E3, inside a socket 21 px across, centred on the pixel corner before the middle of the middle segment (the second of two) | probe p-components: ball outline at x 278 and 291 and rows 441 and 454, socket outline at x 295 |
| Interface in circle notation | `Lollipop=1;` in `t_diagramobjects.ObjectStyle`; a ball at the top of the bounds, as wide as them but at most the height less 14 px (outline pixels that far apart), centred, with the element gradient and a shadow; the name right under it, bold | probe p-ball: IBall in 40 x 20 px (outline 7 px), IBig in 100 x 40 px (outline x 502 to 528, name cap at row 73 under the outline at 69) |
| Exposed interface on a Port | the box runs out from the Port's edge as from a Component's; a wide box stands on the left or right, a tall one on the top or bottom | probe p-components: IP2 right of Port pp |
| Conjugated Port | `name: ~Type`; stored as the custom property `isConjugated` (`true`, or `-1` in older projects) in the Port's `CustomProperties` cross reference | probe r-ports: conj; example model PowerSubsystem ports |
| Label on the page | the page of a saved image counts a Port's or exposed interface's label not as drawn but as a box of its stored size (`LBL` `CX` x `CY`; 100 x 14 for a 98 px name) nearer the element. Port: on the left side ending 2 px before the Port's right edge, on the right side from 5 px past its left edge, on the top side from 2 px before its right edge and 2 px above its top, on the bottom side centred from 2 px above its bottom; left and right labels keep their drawn rows. Exposed interface: on the left ending 4 px past the box's right end, on the right from 2 px before its left end, on the top 9 px above the box, on the bottom 2 px above its bottom end | probe5: one Port or interface per diagram on each side, names of 1 and 21 letters; all 16 pages match |
| Name beside a corner icon | a Component's or Artifact's name is centred 10.5 px left of the middle (in the width less 21 px) and wraps within the width less 42 px | probe q-artifacts: "c" ink x 233 to 236 in a box from 195 to 294; "A much longer component name" wraps after "component" in 160 px |
| Structured class | a Class, Component or Node with Parts shown inside draws a line closing its compartments (or its name compartment) above them; a Part inside it is flat #FCF2E3 without a shadow | probe q-parts: Stock and WithAttr |
| Collaboration | the name's first line 14 px below the top of the ellipse (cap 11 px below) | probe q-parts: Tiny and "Big collaboration name" |

## Diagram frames drawn by the owner (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 and 150 percent of probe projects built for the purpose in a copy of the base project: a StateMachine, an Activity and a State each owning a diagram with `SF=1` in its `StyleEx` or without it, with and without a composite link to the diagram (`SetCompositeDiagram`), placed on their own diagram with an element inside them and with a Note or a State right of, below, left of and across them; and from the framed diagrams of the example model at 137 percent (365 "SubMachine" with regions and entry and exit points, 339 and 779 owned by packages). The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Trigger | `SF=1` in the diagram's `StyleEx` ("Show diagram frame" in the diagram's properties); a composite link alone changes nothing | probe matrix: SF on or off times a composite link on or off for each owner type |
| Owner | the diagram's `ParentID` element, or for a diagram owned directly by a package the package's element; every one of the 79 framed diagrams of the example model has it placed | example model query |
| Drawing | the owner's placement becomes the frame: a transparent rectangle with a title tab, the elements inside drawn as on other diagrams (gradient and shadow kept); the image has no export frame and is the content plus 10 px all round, scaled | probes "f SMSF", "f ACSF", "f STSF" |
| Sequence diagrams | not drawn this way: the diagram's own Interaction is not drawn at all (`sequence-storage.md`, section 5) | |
| Title | the diagram kind and the diagram's name, not the owner's ("stm f SMSF" for StateMachine SMSF), regular, in the element font scaled with the content (14 px at 137 percent) | probes |
| Tab at 100 percent | filled #F7F3F7; the bottom line 20 px below the top line; the right side 6 px down, then a 45 degree chamfer; the title's origin 7 px right of the frame line, its line box 3 px below the top line (caps 6 to 12 px below it); the right side in the pixel column 20 px after the title's advance width from the frame line; tab lines 1 px | "stm f SMSF": frame line x 10, title ink from x 17, caps y 16 to 22, tab right side x 76, bottom line y 30, chamfer from (76, 16) to (62, 30); six titles |
| Frame line at 100 percent | about 1.3 px: a #B4B4B4 pixel then a black one at each edge, the black one on the stored edge (left and top: grey outside; right and bottom: grey inside) | x 9 grey and 10 black for a frame stored from 20 (image offset 10), x 309 grey and 310 black for its right edge at 320 |
| Regions | the owner's regions below the tab, the first 3 px below it, each with its stored size from the top, the last taking what is left; dashed dividers; names in brackets ("[RegionX]") at the region's top left | example diagram 365: dividers 120 and 248 px below the frame's top for stored sizes 97 (RegionX), 128 (RegionY), 116 (RegionZ, stored first) |
| Growth | an element sticking out of the stored rectangle grows the drawn frame, which is not stored: to the leftmost element's left, its right side 37 px past the rightmost element's right, its bottom 63 px below the lowest element's bottom; elements inside it do not, even within 37 px of the right side (example 312: rightmost element at 391, frame stored to 406, drawn to 406) | probes: a State to 530 on a frame to 400 draws it to 567; one to 390 below a frame to 300 draws it to 453; a Note right of a frame grows it the same way |
| Border elements | entry and exit points on the owner's border do not grow it | example diagram 365 |
| An element left of the frame | grows it to the element's left, and the frame's right side then lies outside the image (not reproduced) | probe "L" |
| Labels of elements outside | an element outside the frame shows "(from <owner>)" under its name (not reproduced) | probes "R", "B", "L", "P" |

## Connectors (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 percent of two probe projects built through its automation interface on a copy of its base project (pairs of classes in every relative position, joined in each line style; associations with roles and multiplicities in ten directions out of and into one class; crossing lines; transitions with labels of growing length), and of example model diagrams at 100 and 137 percent. Line styles were set in `t_diagramlinks.Style` after the build. Coordinates are diagram pixels, y down. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Direct and Custom Line without line points (`Mode=1`, `Mode=3`) | the straight line between the attach points (the centres, or the stored `SX`, `SY`, `EX`, `EY` offsets), cut at both outlines | probe pairs A to G, both modes identical |
| Auto Routing (`Mode=2`) with overlap | straight through the middle of the overlapping range | probe pair F: the middle of the overlap, not the mean of the centres |
| Auto Routing without overlap | from where the straight line between the attach points leaves the source to where it enters the target; both on top or bottom sides: vertical, horizontal at the middle of the gap, vertical (pair C: verticals at x 503.75 and 616.25, horizontal at y 150); one on a horizontal and one on a vertical side: one bend (pair G with offsets: x 136.7 then y 655) | probe pairs C and G |
| Orthogonal Square and Rounded without line points (`TREE=OS`, `TREE=OR`, empty `Path`) | vertical through where the straight line leaves the source, horizontal level with where it enters the target, cut back to the stretch between the two elements, whichever sides those are: pair R (right side to left side) runs down from the source's corner and into the target's left side at y 111.1. Elements overlapping side by side turn the other way: horizontally level with the exit, then vertically into the entry (first probe pair E, 10 px of overlap; pair B straight down at x 298.75) | second probe pairs C, R, U, L, T, Q |
| Orthogonal Rounded corners | the line turns over 6 px on each side of a corner; straight parts on whole pixels | probe s-OR, column 465 sharp |
| Tree Style Vertical and Horizontal (`TREE=V`, `TREE=H`) | a bus 50 px before the target's side that faces the source (the near side when the source's centre is before or level with the target's), the end in the middle of that side; Tree Vertical starts at the stored `SX` | probe s-V and s-H |
| Lateral Vertical (`TREE=LV`) | across from the source's middle level with the target's centre, then vertically into the target; Lateral Horizontal the other way round; a bend inside an element falls back to Auto Routing | probe s-LV and s-LH |
| Line jumps | on the later of two crossing solid lines, a half circle of radius 6 px to the right-hand side of the direction of travel: up on a line running left, down on one running right, right on one running up, left on one running down; none on dashed lines | second probe jumps: hops at x 309 to 321, rows 192 to 198; example model "Parametric" diagram |
| Open arrowhead | 15 px long, 6 px either side of the line | probe e-ends |
| Hollow triangle | 16 px long, 12 px across, filled #FCF2E3 (the default element fill, whatever the element's colour) | probe e-ends; 22 by 16 px at 137 percent |
| Diamonds | 19 px long, 10 px across; hollow ones filled #FCF2E3, filled ones #4B4B4B | probe e-ends; 26 by 14 px at 137 percent |
| Aggregation arrowheads | at an end that is navigable and that the direction points to: at the part for Destination -> Source with a navigable source (the form automation writes), beyond the diamond's far corner for Source -> Destination with a navigable target (the form the editor writes); none for a navigable end the direction leaves | example model "Activity and Object Flow Breakdown", "Order Management Hierarchy", "Automotive Domain Breakdown", "Capabilities" |
| Middle labels | centred on the middle of the middle segment, whatever the line's direction; the name's ink 5 px above the line (its box 2 px above), the stereotype's box 2 px below | second probe lab-out "nm" on horizontal, vertical and slanted lines |
| Middle labels over two lines | the first line where a one-line label stands, further lines below it over the line; lines centred on each other | second probe wrap: "evt [g]" over "/x...x" |
| Label alignment | `ALN` in the label's `Geometry` entry: 0 left, 1 centred; Enterprise Architect 17.2 writes 1 for a new label, older models store 0 (`PlayerState`: `PlaySong` over `/this.currentSong=...` left-aligned) | second probe wrap, example model `PlayerState` |
| End labels on the top or bottom side | by the side of the element the end lies on, whatever the line's slope: both beyond the end, the role right-aligned 9 px left of it and the multiplicity 7 px right of it; their boxes 4 px below an end on a bottom side, 6 px above one on a top side (5 px at a source end). A line leaving its source upwards keeps both 5 px closer (4 and 2 px); one arriving at its target from below keeps the multiplicity 11 px right | second probe lab-out and lab-in, roles of 4 and 11 characters, multiplicities of 1 to 8 |
| End labels on the left or right side | both extend away from the element from 4 px beyond an end on a left side (2 px on a right side), the role's box 6 px above the line, the multiplicity's 4 px below | second probe lab-out and lab-in |
| Public role scope | the `+` before a public role shows only on diagrams storing `SPT=1` in `StyleEx` (written on new diagrams) | example model "Actual Organizations" (no `SPT`: `member`), "Domain Modeling" (`SPT=1`: `+billing`); the SysML "Design" diagram hides it although it stores `SPT=1` |
| Transition labels | `trigger [guard] /effect` on one line while the effect has at most 10 characters (`ev [g] /x...x` with 10 x); from 11 characters the effect starts a second line, however short the trigger and guard (11 to 19 x with `ev [g]`, 16 x with `ev` alone); a trigger of 30 characters with the effect `y` stays on one line, and so does an effect of 30 x without trigger or guard. Enterprise Architect stores the label two lines high (`CY=27`, one line `CY=14`); example model transitions agree (`Next` with `this.next();` on two lines) | second probe wrap, third probe wrap3 (stored label sizes and export) |

## Activity nodes (Enterprise Architect 17.2, measured locally)

Measured from Enterprise Architect's exports at 100 percent of probe diagrams built through its automation in a copy of the base project ("act nodes", "lanes"), and from the example model at 137 percent. The images are not stored (decision D-12).

| What | Value | Source |
|---|---|---|
| Event subtype | `NType` 1 is drawn as an accept event (notched on the left), 0 as a send signal (pointed on the right), against the user guide | probe Sig (1) notched, Acc (0) pointed; the example's accept event "Order Cancel Request" (diagram 46) has 1 |
| Send and accept pentagons | the point or notch half the height deep; stroked through the corners, so the point and the bottom line fall in the pixels of the right and bottom edges (a rectangle's are one pixel inside); the name centred 2 px right of the middle of the part beside the point or notch and 1 px higher than centred | probe 100 x 40 events: top line y 43 and bottom 83 for edges at 40 and 80 (offset 3); notch apex x 435 for left 415; "Sig" ink x 471 to 481 |
| Fork and Join bars | #404040, the element shadow (#AEAEAE 3 px right and down), 6 px thick at the top or left of the bounds whatever the stored thickness | probe bars stored 100 x 6, 100 x 10 and 6 x 100: rows 223 to 228 for each horizontal one, columns 315 to 320 for the vertical; the example model's 25 bars are all stored 6 thick |
| Decision and Merge names | centred above the diamond, the baseline 4 px above the top corner (ink bottom 5 px above it); the same for a Choice | probe Dec (40 px), Dec30 (30 px), Mrg: ink x 48 to 61 over a diamond 35 to 75, ink y 113 to 118 over a top corner at 123; the MCP golden activity diagram's "ok?" |
| Activity | corner radius 15 px for 120 x 70 and 200 x 120 (an Action's is 10); the name always at the top, caps 12 px below the top line | probe "Act" and "Big activity": curve 5 px in 4 rows down, 7.5 px in 2 rows down |
| Lanes | a vertical lane has `VPartition=1` in its placement's `ObjectStyle` (the example model's eight vertical lanes, NType 0); the name band 20 px; a vertical lane's name bold and centred, caps 6 px below the top line; lines about 1.3 px: a #B4B4B4 pixel then a black one on the edge, so the right edge of a lane and the left edge of the next share one line; vertical lanes have no bottom line, horizontal ones no right line | probe lanes: lines at x 574/575, 724/725, 874/875 for lanes from 560, 710 and 860 (offset 15); band lines 20 px from the top and left lines |
