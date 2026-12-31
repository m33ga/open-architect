# 5. Diagram visual appearance (VIS)

Baseline: Enterprise Architect User Guide version **17.2** (current public release; the guide root redirects to 17.2, PDF series dated 2026-05-28). Text was read from the 17.2 PDF user guide series and, where the HTML pages were needed, from archived copies of the identical 17.1 HTML pages, because the live HTML guide is behind a browser challenge. All screenshots were downloaded from the 17.2 guide image folder or extracted from the 17.2 PDFs.

This chapter is the visual contract for the Open Architect renderer. Every diagram that Open Architect draws must be pixel comparable with the same diagram drawn by EA under the same appearance settings. Raw measurement notes, including the exact pixel rows and columns used, are in `docs/research/vis-measurements.md`.

## 5.0 How to read this chapter

Every numeric or colour value carries a provenance tag in the Acceptance cell or in a table column:

- `documented` - stated by Sparx in the user guide.
- `measured` - sampled from a named public screenshot; the screenshot name refers to `https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/<name>` unless it is a PDF reference written `<pdf>#p<page>`, which refers to `https://sparxsystems.com/resources/user-guides/17.2/<path>/<pdf>`.
- `inferred` - derived from indirect evidence or from general knowledge of EA output; to be tightened by the calibration pass against a live EA install.

Screenshot scale: the newer guide screenshots (profile B and D below) were captured at 125 percent (120 DPI). The evidence is that a Class measures 112 x 86 px where the documented default is 90 x 70 px. Values measured on those screenshots are quoted at 100 percent (raw value divided by 1.25) and marked `measured/1.25`.

Appearance profiles: the guide screenshots show four distinct appearance profiles. The guide does not say which built-in Diagram Theme produced each one. The chapter names them so that requirements can refer to them. A fifth, `EA`, is Enterprise Architect 17.2's own look when no diagram theme is chosen, measured from a local install's exports (`docs/research/vis-measurements.md`, "Default appearance"); it is the default (FR-VIS-094):

| Profile | Character | Typical evidence |
|---|---|---|
| EA (default) | white paper, cream fill #FCF2E3 with a right-hand darkening gradient, black 1 px lines and names, #3C3C3C features, #AEAEAE 3 px shadow, #4B4B4B connectors, Calibri 8 pt text, lilac notes with italic text | Enterprise Architect 17.2 exports at 100, 137 and 200 percent |
| VP-A Classic | cream paper with gradient, cream element fill with right-hand darkening gradient, black 1 px lines, grey 3 px shadow, Tahoma-like 8 pt text | `d-class`, `d-state.png`, `exampleofaclassdiagram.png` |
| VP-B Group style | white paper, per-element-type fill colours with left to right gradient, brown-grey border #9A8484, slate connectors #69738C, Calibri-like 9 pt text #595959, 3 px shadow | `package-diagram-8220.png`, `hyperlinkexample-9026.png`, `take-orders-status-colors-5723.png` |
| VP-C Grey line | white paper, cream fill with top to bottom gradient, grey border #6D6D6D, text #3C3C3C, 4 px soft shadow | `compartmented-element.png` |
| VP-D Flat | white paper, solid fills without gradient or shadow, border #5A5A5A, text #3C3C3C, small corner rounding, grey diagram frame tab | `sysml-models.pdf#p42` and other SysML 17.2 screenshots |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.2/welcome/index.html, https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

## 5.1 Renderer and anti-aliasing

EA offers three drawing engines for diagrams and a separate switch for text anti-aliasing. The choice changes how edges, diagonals, curves and gradients look, so Open Architect must reproduce all three outputs and not only the default one.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-001 | The renderer shall provide three drawing modes named Basic, Enhanced-1 and Enhanced-2, selectable per user in the diagram appearance preferences. | Preferences show exactly these three choices; switching redraws open diagrams immediately. `documented` | P1 |
| FR-VIS-002 | In Basic mode the renderer shall draw without anti-aliasing and without gradient fills: every element fill is a single solid colour and every line is aliased (pixel staircase on diagonals). | Render a diagonal Association and a Class in Basic mode; the Class fill has one RGB value and the diagonal contains only the line colour and background colour. `documented` | P1 |
| FR-VIS-003 | In Enhanced-1 mode the renderer shall anti-alias lines, curves and shape edges and shall draw gradient fills, producing identical output on every platform. | Render the reference set on Windows and Linux; the PNG outputs are byte identical. `documented` | P1 |
| FR-VIS-004 | In Enhanced-2 mode the renderer shall anti-alias lines and draw gradients using the platform 2D graphics engine, accepting small platform differences. | Output differs from Enhanced-1 by at most 1 RGB step per channel at anti-aliased edge pixels only. `inferred` | P1 |
| FR-VIS-005 | The default renderer for a new user profile shall be Enhanced-1 [unverified]. | Fresh profile shows Enhanced-1 selected. `inferred` | P1 |
| FR-VIS-006 | Anti-aliased 1 px horizontal and vertical element borders shall be drawn on whole pixels so that the border is a single fully coloured pixel column or row with at most one partially blended neighbour pixel on each side. | VP-B Class border at row 50 of `bi-directional-information-flow--3.png`: outside #EEECEB, border #9A8484, inside #F0EBE8. `measured` | P1 |
| FR-VIS-007 | The renderer shall provide an "Anti-aliased text" switch; when on, diagram text shall always be anti-aliased; when off, text shall follow the operating system font smoothing setting. | Toggle the switch with OS smoothing off; glyph edges change from blended to aliased. `documented` | P1 |
| FR-VIS-008 | Saved images shall draw text with GDI ClearType smoothing as Enterprise Architect's image export does: glyphs hinted by the font's instructions for the text size in whole image pixels, drawn from whole pixel origins, sampled six times per pixel across and once down with no partial samples, each colour stripe counting the samples of a one pixel window centred on it (seven levels), and each channel blending the text colour with the background by its stripe's level in a space of gamma 1.2. Glyph cores carry the text colour, vertical edges orange and blue fringes, horizontal edges no grey rows. | Enterprise Architect 17.2's PNG export holds sub-pixel colour, not grey: black on white text uses only the channel values 00, 3A, 66, 90, B6, DB and FF, the "l" of a 15 px title is FFB666 000000 66B6FF, and #3C3C3C attribute text on the element gradient gives the same seven levels blended per channel (vis-measurements.md, "Saved images"). The bold names of the showcase's Domain model match pixel for pixel in 97 percent of their text pixels. `measured` | P1 |
| FR-VIS-009 | An "Image Quality" option with values High (default) and Low shall control the resampling quality of scaled raster images on diagrams; it shall not affect EMF or WMF images. | High uses bicubic or better resampling; Low uses nearest neighbour. `documented` (values), `inferred` (algorithms) | P1 |
| FR-VIS-010 | The renderer shall support an "Invert rotated text for metafiles" option that emits rotated text in an alternative orientation in EMF output. | Export EMF with rotated labels both ways; the text rotation flag differs. `documented` | P2 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_appearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/bi-directional-information-flow--3.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/activity-decision-6260.png

## 5.2 Fonts and text styling

Diagram text uses a font chosen at three levels: the system default, a per-user default, and a model default that overrides the user font. Individual elements can override both. Text style (bold, italic, underline) is driven by model semantics.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-011 | The system default diagram font shall be Calibri 8 pt (a 10 px em at 100 percent). | Enterprise Architect 17.2 exports: frame titles and element names have a 10 px em at 100 percent, 15 at 137 percent and 20 at 200 percent, with Calibri's glyph shapes and advances. `measured` | P1 |
| FR-VIS-012 | Under VP-A appearance the diagram font shall render as Tahoma 8 pt [unverified]. | Glyph shapes in `d-*.png` match Tahoma. `inferred` | P1 |
| FR-VIS-013 | A user shall be able to set a user default Font Face and Font Size that apply to every diagram they open when no model font is defined, with a Restore Defaults action. | Change user font; all diagrams without model font re-render in it. `documented` | P1 |
| FR-VIS-014 | A model font (face and size) shall override the user font for every user of the model. | Set model font; a second user with a different user font sees the model font. `documented` | P1 |
| FR-VIS-015 | A font set on an individual element (face, style, size, underline, script) shall override model and user fonts for that element. It is stored in the placement's ObjectStyle (`font`, `fontsz` in tenths of a point, `bold`, `italic`, `ul`, colour `BFol`); the size and the styles shall apply only together with a face, a face without a size shall be drawn at 10 points, and face, size and styles shall apply to the name and the features. | Set an element font to 14 pt Arial; only that element changes. Enterprise Architect 17.2: `font=Arial;fontsz=120;` draws name and attributes in 12 pt Arial, `font=Arial;` in 10 pt Arial (diagram font Calibri 8 pt); `fontsz=140;`, `italic=1;`, `ul=1;` or `bold=0;` without `font` change nothing; with `font=Calibri;` they make name and attributes italic or underlined or the name regular; `BFol` colours the name only. `documented`, `measured` | P1 |
| FR-VIS-016 | The element-level font face and style shall apply to all text in the element except the Notes compartment, and the element-level size shall apply to all text including the Notes compartment. | Set Courier bold 12 on a Class with Notes compartment; notes keep the default face but take size 12. `documented` | P1 |
| FR-VIS-017 | Font sizes shall be converted to a whole pixel em size at 96 DPI at 100 percent zoom by cutting off the fraction (8 pt = 10 px, 9 pt = 12 px em), and glyphs shall advance by the font's hinted device widths (`hdmx`) where the font has them, otherwise by the design advance rounded to whole pixels. | Tahoma features and names in `exampleofaclassdiagram.png` have exactly the hinted widths of Tahoma at 10 px ("getPrimaryContactMethod() : String" 163 px, bold "AddressBook" 67 px); at 11 px or 10.67 px they would be 172 or 171 px. Calibri text in `compartmented-element.png` matches the rounded design advances ("Crumple Zones on front and rear" 174 px at 13 px). `measured` | P1 |
| FR-VIS-018 | Element names shall be drawn bold when the "Bold Element Names" option is on; the option shall be on by default. | Default Class name is bold in every profile screenshot. `measured` (default on), `documented` (option) | P1 |
| FR-VIS-019 | The name of an abstract Classifier shall be drawn in italic (combined with bold when bold names are on). | Abstract Class name renders bold italic. `inferred` | P1 |
| FR-VIS-020 | When "Highlight {abstract} elements" is on, an abstract Class shall show the text "{abstract}" below and to the right of its name. | Abstract Class shows "{abstract}" right aligned under the name. `documented` | P1 |
| FR-VIS-021 | Static attributes and operations shall be drawn underlined. | Static attribute text is underlined across its full width. `inferred` | P1 |
| FR-VIS-022 | Abstract operations shall be drawn in italic. | Abstract operation text is italic. `inferred` | P1 |
| FR-VIS-023 | Instance names (Object, instance-classifier display "name: Type", the colon on the name as Enterprise Architect 17.2 writes it, Lifeline when it denotes an instance) shall be underlined when shown in UML 1.x instance notation; Objects in the VP-A screenshots show the name underlined and bold. | `d-object.png` shows "Object" bold and underlined. `measured` | P1 |
| FR-VIS-024 | When "Italic Note Element Text" is on, the text of Note elements, Text elements and Notes compartments shall be italic; the option is on by default. | Enterprise Architect 17.2 with no option changed draws note text in italics. The documentation shows both forms (`compartmented-element.png` italic, `take-orders-status-colors-5723.png` upright). `measured` | P1 |
| FR-VIS-025 | When "Fit text to element" is on, the renderer shall reduce the font size of element text until all text fits inside the element bounds. | A Class shrunk below its content size shows smaller text instead of clipping. `documented` | P1 |
| FR-VIS-026 | Stereotype names shall be enclosed in guillemet characters « and » when "Use extended « and » characters" is on (default), and in "<<" and ">>" when it is off. | Toggle the option; stereotype text changes between «entity» and <<entity>>. `documented` | P1 |
| FR-VIS-027 | Hand Drawn mode shall use a separate font, default Segoe Print, with an optional italic switch and a reset-to-default action. | Enable Hand Drawn; text renders in Segoe Print. `documented` | P1 |
| FR-VIS-028 | Feature compartment headings (for example "requirements", "constraints", "tags", "discussions", "notes" when shown with a heading) shall be drawn italic, centred, in the element text colour. | `compartmented-element.png` shows italic centred headings. `measured` | P1 |
| FR-VIS-029 | Element text shall be wrapped at spaces to the element width minus padding; a word is never broken, and a word wider than the box stays whole on its own line and is clipped by the element. | Long Class names wrap onto two centred lines as in `take-orders-status-colors-5723.png` "REQ011 - Manage / User Accounts"; "OrderSystem" in `exampleofacommunicationdiagram.png` stays whole. `measured` | P1 |
| FR-VIS-030 | At high zoom levels where no reasonable font can be selected, the renderer may suppress feature text, matching EA behaviour [unverified]. | Zoom to 400 percent; behaviour matches EA at the same zoom. `documented` (EA behaviour), `inferred` (threshold) | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/set_default_fonts.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_appearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/configuredefaultappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/compartmented-element.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-object.png

## 5.3 Diagram background, page border, grid and zoom

The diagram canvas has a paper colour (optionally a vertical gradient or a tiled image), an optional page border showing the printable page, an optional dot grid, and zoom.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-031 | The diagram background shall be filled with the "Paper" colour from the Gradients and Background preferences. | Change Paper to #FF0000; canvas becomes red. `documented` | P1 |
| FR-VIS-032 | The paper colour shall default to white #FFFFFF in profiles VP-B, VP-C and VP-D and to cream #FFFBF0 in VP-A. | Sample canvas pixels far from elements. `measured` (`hyperlinkexample-9026.png`, `d-actor.png`) | P1 |
| FR-VIS-033 | A paper gradient option shall offer the values none, Up and Down, applying a vertical gradient to the paper colour; none fills uniformly. | Set Down; the canvas is lighter at the top and closer to Paper at the bottom [unverified direction semantics]. `documented` (values), `inferred` (appearance) | P1 |
| FR-VIS-034 | In VP-A the paper gradient shall run from #FFFBF0 towards slightly darker #FEFAEF and #FEFBF3 bands, so that canvas pixels within one image differ by 1 to 3 RGB steps. | `exampleofastatemachineorstatechart.png` background histogram contains #FEFCF6, #FEFCF4, #FEFBF0, #FEFBF2. `measured` | P1 |
| FR-VIS-035 | A background tile option shall accept a .jpg, .bmp or .png file and repeat it to cover the canvas; while a tile is set, Paper and paper gradient are disabled. | Select a 64 x 64 tile; canvas shows it repeated from the canvas origin. `documented` | P1 |
| FR-VIS-036 | A background tile shall be included in saved diagram images and clipboard copies but excluded from generated documents. | Save PNG shows tile; generated document shows white. `documented` | P1 |
| FR-VIS-037 | A per-diagram Background Tile shall override the user tile for that diagram. | Set tile on one diagram only; other diagrams unchanged. `documented` | P1 |
| FR-VIS-038 | Open Architect shall ship its own original set of background tile images equivalent in purpose to EA's supplied tiles; it shall not ship Sparx tiles. | Tile chooser opens the Open Architect tiles folder. IP rule | P1 |
| FR-VIS-039 | The page border shall show the printable page boundaries of the diagram, using one of six styles: Solid (default), Dash, Dash with white line, Dot, Dot with white line, Chiselled. | Each style is selectable and visibly different. `documented` | P1 |
| FR-VIS-040 | Solid page border shall be a 1 px dark grey line [unverified colour #808080]; Dash and Dot shall use the same colour with dash or dot patterns; the "with white line" variants shall draw a pale solid line under the broken line; Chiselled shall draw a thin black line with a thicker dark grey band on the right and bottom. | Compare each style with EA at 100 percent. `documented` (description), `inferred` (pixel values) | P1 |
| FR-VIS-041 | Page borders shall be hidden when "Hide Page Border (All Diagrams)" is set in a diagram's properties, or for that diagram when "Hide Page Border (Current Diagram)" is set. | Toggle each option. `documented` | P1 |
| FR-VIS-042 | The page size and orientation shall come from the diagram Page Setup (default from the Diagram preferences page), and page boundaries shall repeat across the canvas at that page size minus margins. | Set A4 landscape; boundary lines fall at the A4 printable width converted to pixels at 96 DPI. `documented` (behaviour), `inferred` (conversion) | P1 |
| FR-VIS-043 | When "Show Grid" is on, the canvas shall show single-pixel grid dots in pale grey #BFBFBF at every grid intersection. | Dot colour (191,191,191) in `modeling-fundamentals.pdf#p81_0`. `measured` | P1 |
| FR-VIS-044 | The grid size shall be configurable in pixels; the default grid size shall be 10 px [unverified]. | Dot pitch measures 12.5 px at 125 percent in `modeling-fundamentals.pdf#p81_0`. `measured/1.25` | P1 |
| FR-VIS-045 | Grid dots shall be drawn under all diagram content and shall never appear in saved images, printed output or clipboard copies [unverified]. | Save PNG of a diagram with grid on; no dots. `inferred` | P1 |
| FR-VIS-046 | Zoom shall scale all geometry, line widths above 1 px, text and images uniformly; 1 px lines shall stay 1 device pixel wide at zoom levels up to 100 percent [unverified above]. | Compare 50, 100 and 200 percent renders with EA. `inferred` | P1 |
| FR-VIS-047 | Each zoom in or zoom out step shall change magnification by 10 percentage points; Ctrl plus mouse wheel shall zoom continuously; Ctrl plus middle click shall return to 100 percent. | Press zoom in at 100 percent; zoom shows 110 percent. `documented` | P1 |
| FR-VIS-048 | A per-user Base Zoom shall be applied when a diagram opens, and a "Scale view by" setting of 0 to 50 percent in steps of 10 shall enlarge everything for that user only. | Set Scale view by 20; a 90 px Class displays 108 px wide. `documented` | P1 |
| FR-VIS-049 | A diagram-local Default Zoom stored with the diagram shall override the user zoom when the diagram opens. | Set default zoom 75; reopening shows 75 percent. `documented` | P1 |
| FR-VIS-050 | "Zoom to best scale" shall fit the diagram content to the view on open when enabled. | Enable; a large diagram opens fully visible. `documented` | P1 |
| FR-VIS-051 | Diagram details (name, package, version, author and related fields) shall be drawn as a note-like box in the top left corner when "Show Diagram Details" is on. | `diagdetails.png` shows the box at top left with fill #FEEBD4. `measured` | P1 |
| FR-VIS-052 | A presentation logo option shall draw a vertical product logo along the right-hand edge of diagrams; Open Architect shall draw its own logo, never the EA logo. | Enable; Open Architect logo appears at right edge. `documented` (option), IP rule | P1 |
| FR-VIS-053 | A watermark option shall draw user-defined watermark text on printed diagrams. | Print with watermark "DRAFT"; text appears on printout. `documented` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_gradients_and_backgrou.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagrambehavoir.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagramsettings.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_diag.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/zoomdiagram.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/setpagesize.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/diagdetails.png, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

## 5.4 Element fill, gradient, border and shadow

Elements are filled with a base colour that is modified by a gradient, outlined with a border of configurable width, and cast a soft shadow to the right and bottom. These settings are global, themable and individually overridable.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-054 | The element gradient direction shall be configurable with the values none, Horizontal, Vertical, Diagonal left and Diagonal right [unverified value names]; none fills uniformly. | Each value changes the gradient axis. `documented` (field), `inferred` (value list) | P1 |
| FR-VIS-055 | A Gradient Style setting shall offer at least: a style with a fading band on the left or upper edge whose inner boundary is an angled line or a curve, a style with a band on the right or lower side fading at 90 degrees to the main direction, and none (a single band fading across the element). | Each style is distinguishable on a 200 x 100 Class. `documented` | P1 |
| FR-VIS-056 | A Fill Amount setting from 0 to 100 percent (default 80 percent) shall set how far across the element the gradient extends; 0 percent means no visible gradient. | Set 0; the fill is uniform. Set 100; the gradient starts at one edge. `documented` | P1 |
| FR-VIS-057 | A Tint Amount setting from -50 to +50 percent (default 0) shall darken towards black or lighten towards white at the start of the gradient. | Set -50; start of gradient is black. `documented` | P1 |
| FR-VIS-058 | A Class, State, Use Case and similar element shall be filled with the base colour over a flat left part, then shade linearly to the end colour at the right border; every row is the same. In the default appearance the flat part is the left 20 percent and the end colour is the base colour with its HSL lightness lowered by 0.07 (#FCF2E3 to #F9E3C3), for user fills as well. In VP-A the flat part is about half and the end is about 91 percent of each channel. | Enterprise Architect 17.2: classes 100, 200 and 1000 px wide change colour from 20, 41 and 203 px; 16 user fills (`BCol`) end at lightness minus 0.07 with no error (#FF0000 to #DB0000, #808080 to #6E6E6E, #FFFFFF to #EDEDED). VP-A: `d-state.png` row 37, #FBF2E3 flat from x 12 to 70, then linear to #E5DBCC at x 129. `measured` | P1 |
| FR-VIS-059 | With VP-B defaults, the fill gradient shall run horizontally across the full width from a light start colour at the left border to a darker end colour at the right border. | Class row 50 of `bi-directional-information-flow--3.png`: #FDFAF7 at left to #F6EADE at right. `measured` | P1 |
| FR-VIS-060 | With VP-C defaults, the fill gradient shall run vertically, uniform over the upper part and shading towards the bottom. | `compartmented-element.png` col 30: #FDFAF7 to y 158, then to #F2E0CE at y 456. `measured` | P1 |
| FR-VIS-061 | With VP-D defaults, fills shall be solid with no gradient. | `sysml-models.pdf#p42_0` block row 200 is #FDFAF7 across the width. `measured` | P1 |
| FR-VIS-062 | "Suppress Child Gradients" (default on) shall draw embedded child elements without gradient. | Child Class inside a Package has a uniform fill. `documented` | P1 |
| FR-VIS-063 | The element fill gradient shall be computed in RGB space by linear interpolation per channel, quantised to 8 bits, with no dithering. | Each pixel along a gradient row is monotonic per channel and changes by at most 1 step between adjacent columns. `measured` (rows cited above) | P1 |
| FR-VIS-064 | The default element border width shall be 1 px, configurable to 1, 2 or 3 px globally and 1 to 5 px per element. | Set global width 3; all borders become 3 px. `documented` | P1 |
| FR-VIS-065 | The default element border colour shall be the "Line" standard colour: #000000 in the default appearance and VP-A, #9A8484 in VP-B, #6D6D6D in VP-C and #5A5A5A in VP-D. | Enterprise Architect 17.2 exports; border pixels in `d-state.png`, `package-diagram-8220.png`, `compartmented-element.png`, `sysml-models.pdf#p42_0`. `measured` | P1 |
| FR-VIS-066 | When "Round corners" is on, all rectangular elements shall be drawn with rounded corners; the corner radius shall be about 4 px at 100 percent [unverified]. | VP-D block corner curve spans 4 px. `measured` (VP-D) | P1 |
| FR-VIS-067 | When "Element Shadows On" is set, each element shall cast a shadow along its right and bottom edges, including Checklists, Info View elements, Constraints, Interaction Occurrences, sequence State/Continuations and instanced Actors. | Enable shadows; each listed element type shows a shadow. `documented` | P1 |
| FR-VIS-068 | The element shadow shall be a copy of the element outline offset 3 px right and 3 px down and 1 px shorter at its right and bottom ends, drawn behind the element in the "Shadows" standard colour. In the default appearance notes cast none. | Enterprise Architect 17.2 at 100 percent: a class with its right border at x 134 has shadow columns 135 and 136 from 3 px below its top; the note has no shadow. VP-A: `d-state.png` right edge #191716 border, then #98938F, #AAA8A8, #C0BFC0. `measured` | P1 |
| FR-VIS-069 | The default shadow colour shall be #AEAEAE in the default appearance, #C0C0C0 in VP-A and #D1D1D1 in VP-B. | Enterprise Architect 17.2 exports: shadow pixels #AEAEAE (at 137 percent the pixel next to the border blends to #8E8E8E). Core shadow pixels #C0BFC0 (`d-initial.png`) and #D1D1D1 (`take-orders-status-colors-5723.png`). `measured` | P1 |
| FR-VIS-070 | Shadows shall follow the element outline for non-rectangular shapes (ellipse, circle, rounded rectangle, diamond, stick figure strokes excluded). | Use Case and Initial node shadows are elliptical in `d-usecase.png` and `d-initial.png`. `measured` | P1 |
| FR-VIS-071 | "Suppress shadows for child elements" (default on) shall draw no shadow for elements embedded inside a parent element on the diagram. | Class inside Package shows no shadow. `documented` | P1 |
| FR-VIS-072 | When "Connector Shadows On" is set, each connector line and its end markers shall cast a shadow beneath them. | Enable; connectors show a light offset copy. `documented` (behaviour), `inferred` (offset 2 px) | P1 |
| FR-VIS-073 | VP-D shall draw no element shadows. | No shadow pixels outside block borders in `sysml-models.pdf#p42_0`. `measured` | P1 |
| FR-VIS-074 | Shadow suppression from a Shape Script attribute (noShadow) shall remove the shadow for that element. | Script with noShadow=true renders without shadow. `documented` | P2 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_gradients_and_backgrou.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_appearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/configuredefaultappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-state.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/package-diagram-8220.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/take-orders-status-colors-5723.png, https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

## 5.5 Standard colours

The Standard Colors preference page holds the global colours used for elements, notes, constraints, connectors, screens and hyperlinks, plus up to 16 custom colours. Each value below must be reproduced exactly for each profile.

Table VIS-T1 - Standard Colors list and default values

| Standard colour | Applies to | EA | VP-A | VP-B | VP-C | VP-D | Provenance |
|---|---|---|---|---|---|---|---|
| Elements: Fill | fill of all elements except Screens and Notes | #FCF2E3 with gradient (FR-VIS-058) | #FCF2E3 | type specific (Table VIS-T3); Class #FDFAF7 | #FDFAF7 | #FDFAF7 | measured; EA measured locally |
| Elements: Line | element borders | #000000 | #000000 | #9A8484 | #6D6D6D | #5A5A5A | measured; EA measured locally |
| Elements: Text | element names and labels, Text elements | #000000 | #000000 | #595959 | #3C3C3C | #3C3C3C | measured; EA measured locally |
| Elements: Shadows | element shadows | #AEAEAE | #C0C0C0 | #D1D1D1 | #CACACA | n/a | measured; EA measured locally |
| Elements: Attributes | attribute text | #3C3C3C | #000000 | #595959 [unverified] | #8C4A2C | #3C3C3C | measured (VP-A, VP-C, VP-D); EA measured locally |
| Elements: Methods | operation text | #3C3C3C | #000000 | #595959 [unverified] | #375B1F | #3C3C3C | measured (VP-A, VP-C, VP-D); EA measured locally |
| Elements: Behaviors | behaviour text on Activity diagrams | inferred as Text | #000000 | inferred as Text | inferred as Text | inferred as Text | inferred; EA inferred |
| Elements: Notes | Notes compartment text | #3C3C3C [unverified] | #000000 | #696969 [unverified] | #696969 | #3C3C3C | measured (VP-C); EA inferred from attributes |
| Note and Constraint: Fill | Note and Constraint elements | #F7F3F7, folded corner #D4D0D4 | #F7F3F6 with gradient to #E0DCE0 | none (white) | inferred white | #F7F3F7 | measured (`d-note.png`, `5723`, `sysml-models.pdf#p33_1`); EA measured locally |
| Note and Constraint: Text | text | #000000 | #000000 | #3C3C3C | #3C3C3C | #000000 | measured; EA measured locally |
| Note Line | Note borders | #B0B0B0 | #000000 | #658A99 | inferred #6D6D6D | #000000 | measured; EA measured locally |
| Constraint Line | Constraint borders | inferred #B0B0B0 | #000000 [unverified] | #658A99 [unverified] | inferred | inferred | inferred; EA inferred |
| Connector Lines | all connectors | #4B4B4B | #000000 | #69738C | inferred #5A5A5A | #5A5A5A [unverified] | measured (VP-A, VP-B); EA measured locally |
| Screen Fill | Screen elements | inferred | #FFFFFF [unverified] | #FFFFFF [unverified] | inferred | inferred | inferred; EA inferred |
| Hyperlinks | Hyperlink text | inferred | #0000FF [unverified] | #00578C | inferred | inferred | measured (VP-B); EA inferred |

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-075 | The Standard Colors preferences shall contain the entries Fill, Line, Text, Shadows, Attributes, Methods, Behaviors and Notes for elements; Fill, Text, Note Line and Constraint Line for Notes and Constraints; and Connector Lines, Screen Fill and Hyperlinks. | The page lists exactly these entries. `documented` | P1 |
| FR-VIS-076 | Each standard colour shall take the value given for the active profile in Table VIS-T1 when no user value is set. | Render a reference diagram per profile; sampled pixels equal Table VIS-T1 values. `measured`/`inferred` as tabled | P1 |
| FR-VIS-077 | Each colour selector shall offer a 10 x 14 palette of standard colours, the system default above it, a row of custom colours below, a More Colors dialog with standard and custom (HSL and RGB) tabs, and a screen eyedropper. | Open a colour selector; palette is 10 columns by 14 rows. `documented` | P1 |
| FR-VIS-078 | Up to 16 project custom colours shall be definable and, when "Show Project Custom Colors in Color Combo Boxes" is on, appended to every colour palette. | Define 16 colours; they appear in the fill palette. `documented` | P1 |
| FR-VIS-079 | Hyperlink text shall be drawn in the Hyperlinks colour and in a contrasting colour while the pointer hovers over it. | Hover a Hyperlink; its colour changes. `documented` | P1 |
| FR-VIS-080 | "Use Dark Theme Style" shall make Packages, Navigation Cells, Hyperlinks and Diagram Notes brighter and richer on dark themes and shall allow saved images and clipboard copies to keep the diagram background colour. | Apply a dark theme with the option on; saved PNG has the dark background. `documented` | P1 |
| FR-VIS-081 | The colour precedence for an element fill shall be, from highest to lowest: Shape Script set colour, local diagram style (Layout ribbon or Format toolbar), element Default Appearance, Diagram Legend rule, stereotype or Template Package default, Element Group Style colour, standard Fill colour. | Apply each source in turn on one element; the higher source wins. `documented` (Shape Script and Default Appearance and local rules), `inferred` (relative position of legend, template and group style) | P1 |
| FR-VIS-082 | The element Font Color from Default Appearance shall change only the element name text and not the attribute, operation or notes text colours. | Set red font colour; attributes keep their standard colour. `documented` | P1 |
| FR-VIS-083 | Communication diagram message colouring, when enabled (the default in Enterprise Architect 17.2), shall colour a Message, its arrow and its label by its top-level sequence group, the colours repeating after nine groups. | Messages 1.x black, 2.x #800000, 3.x #008000; message 9 black, message 10 black, message 11 #800000. `measured` | P1 |
| FR-VIS-084 | The default colours of communication groups 1 to 9 shall be black, #800000, #008000, #000080, #FF0000, #00FF00, #0000FF, #808000 and black. | Probe communication diagrams in Enterprise Architect 17.2 at 100 percent. `measured` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/standardcolors.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/communicationcolors.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/configuredefaultappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/color_queries.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-note.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/hyperlinkexample-9026.png

## 5.6 Diagram Themes

A Diagram Theme bundles font, colours, line thickness, gradients, background image, element shadows and the Hand Drawn and Whiteboard modes. A global theme applies to all diagrams a user views; a diagram can override it.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-085 | A theme shall capture six independently selectable aspects: Font (user font face and size), Color (Gradients and Background page plus Standard Colors page), Line Thickness (default element border width and connector pen width), Gradient (paper gradient and element gradient direction), Background Image, and Element Shadows (on or off and colour). | Save a theme with only Color checked; applying it changes colours only. `documented` | P1 |
| FR-VIS-086 | A theme shall also carry the optional drawing modes Hand Drawn and Whiteboard. | Theme with Whiteboard on renders all diagrams in whiteboard mode. `documented` | P1 |
| FR-VIS-087 | Built-in themes shall be read-only: they cannot be edited or deleted, but can be used as the base for a user-defined theme. | Delete is disabled for built-in themes. `documented` | P1 |
| FR-VIS-088 | User-defined themes shall be creatable, editable (save under the same name with confirmation) and deletable (with confirmation). | Create, edit, delete a theme. `documented` | P1 |
| FR-VIS-089 | A diagram's Theme property shall default to "Use global theme" and may name any theme; the diagram theme is stored in the model so every user sees it. | Set theme on one diagram; a second user sees it. `documented` | P1 |
| FR-VIS-090 | A diagram theme shall apply only the aspects whose checkboxes are set on the diagram Theme tab; unchecked aspects come from the global theme. | Diagram theme with Color only keeps the global font. `documented` | P1 |
| FR-VIS-091 | When a diagram with a named theme is imported into a model without that theme, the global theme shall be used. | Import XMI with an unknown theme; diagram renders with global theme. `documented` | P2 |
| FR-VIS-092 | Open Architect shall provide built-in themes reproducing each EA built-in theme; the theme list and each theme's settings shall be captured from a live EA install during calibration [unverified: the guide names none]. | Theme list equals EA's list in name and order; each theme renders a reference diagram pixel equal to EA. `inferred` | P1 |
| FR-VIS-093 | The built-in themes shall at least reproduce the default appearance and the four measured profiles VP-A, VP-B, VP-C and VP-D, and at least one dark theme in which "Use Dark Theme Style" is meaningful. | Each profile renders the reference set matching the Table VIS-T1 values. `measured` (profiles), `documented` (dark theme existence) | P1 |
| FR-VIS-094 | The default appearance shall be Enterprise Architect 17.2's look with no diagram theme chosen (profile `EA`), which is what a new installation shows. | A new class renders with the colours of the EA column of Table VIS-T1; Enterprise Architect 17.2 exports of the same diagram match. `measured` | P1 |
| FR-VIS-095 | The Application Look dialog shall expose the diagram theme selection in addition to the Preferences dialog. | Change theme from either place; both stay in sync. `documented` | P1 |
| FR-VIS-096 | "Document with background color" and "HTML Report with background color" options shall make generated document and HTML report images use the theme background colour instead of white. | Enable; RTF images have the theme background. `documented` | P3 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_theme_options.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/theme_tab.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/visualstyles.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_appearance.html

## 5.7 Element Group Style colours

When "Use Element Group Style" is on, each element type family has a system-defined fill colour; elements derived from a common type share it. With "as Border" the group colour is applied to the border instead and the fill uses the standard Fill colour. Table VIS-T3 lists the measured group colours (VP-B screenshots); all VP-B fills are horizontal gradients from the start to the end colour.

Table VIS-T3 - Group style colours (VP-B)

| Element family | Fill start | Fill end | Border | Provenance |
|---|---|---|---|---|
| Class, Interface, DataType, Enumeration, Signal | #FDFAF7 | #F6EADE | #9A8484 | measured (`bi-directional-information-flow--3.png`), family membership inferred |
| Object, Boundary, Control, Entity, Lifeline | same family colour as Object [unverified #FDFAF7 to #F6EADE] | | #9A8484 | documented (family), inferred (colour) |
| Package (body) | #FAF3F0 solid | #FAF3F0 | #9A8484 | measured (`package-diagram-8220.png`) |
| Package (tab) | #FAF3F0 | #F2E1D9 | #9A8484 | measured |
| Component, Port rectangles | #F9EAEA | #F2D2D2 | #9A8484 | measured (`hyperlinkexample-9026.png`) |
| Requirement, Feature, Change, Issue | #F1FBEF | #DCF5D7 | #9A8484 | measured (`take-orders-status-colors-5723.png`) |
| Activity, Action, Structured Activity | #FDF1D9 | #FBE6BC | #9A8484 | measured (`activity-decision-6260.png`) |
| Decision, Merge, Gateway | #CCE2A0 | #BFDB8A | #9A8484 | measured |
| Initial node, Fork/Join bar | #9A8484 solid | | #9A8484 | measured (initial), inferred (fork) |
| Provided/required interface ball | #FAF1EC | | connector colour | measured |
| Note | white | | #658A99 | measured |
| Use Case, Actor, State, Node, Artifact, Deployment Specification, Test, Risk, Screen | to be calibrated [unverified] | | #9A8484 | inferred |

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-097 | "Use Element Group Style" shall override all other global fill settings with the type family colours of Table VIS-T3. | Enable; a Requirement and an Activity on one diagram take their family colours. `documented` | P1 |
| FR-VIS-098 | "as Border" shall move the family colour from the fill to the border, with the fill taking the standard Fill colour. | Enable as Border; Requirement border becomes green, fill becomes standard. `documented` | P1 |
| FR-VIS-099 | The Shape Script queries getDefaultFillColor and getDefaultLineColor shall return the group style colour for the element type when group style is on and the standard colour otherwise. | Script fills with getdefaultfillcolor(); colour follows the group style toggle. `documented` | P2 |
| FR-VIS-100 | Group colours for every element family not in Table VIS-T3 shall be captured during calibration and added to the theme definitions. | Calibration report lists every family. `inferred` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_appearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/drawing_methods.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/package-diagram-8220.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/hyperlinkexample-9026.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/activity-decision-6260.png

## 5.8 Selection, highlighting and interaction visuals

Selected objects show tracking handles and a hatched border; presentation mode replaces these with a solid highlight. These visuals are part of what the user sees on the canvas and must match.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-101 | A selected element shall show eight square tracking handles at its corners and edge mid-points. | Select a Class; eight handles visible. `measured` (`modeling-fundamentals.pdf#p81_1`) | P1 |
| FR-VIS-102 | Handle size shall be Small 8 px (default), Medium 12 px or Large 16 px. | Default handle measures 8 x 8 px. `documented`, `measured/1.25` | P1 |
| FR-VIS-103 | Handle colour shall be White (default), Light Gray, Dark Gray, Black or Use Highlight; handles shall be outlined in the element line colour [unverified for non-white handles]. | Default handle: white interior, #9A8484 outline in VP-B. `documented` (options), `measured` (default) | P1 |
| FR-VIS-104 | Handle position shall be Outside (default), Inside or Hidden. | Default handles sit outside the element border. `documented`, `measured` | P1 |
| FR-VIS-105 | When "Always Highlight Context Element" is on, a selected element shall show a hatched band outside its border, as wide as the handle size, filled with 1 px black diagonal lines (bottom left to top right) repeating every 4 px horizontally on white. | Band from the handle edge to the element border; diagonal lines every 4 px. `measured` (`modeling-fundamentals.pdf#p81_1`) | P1 |
| FR-VIS-106 | Rect Style Normal shall draw the hatched band thick enough to hide the element border; Rect Style Thin shall draw a thin hatched outline. | Switch to Thin; band narrows. `documented` | P1 |
| FR-VIS-107 | The default Highlight colour shall be Aqua #00FFFF and shall be used for the selected element border in Presentation Mode and with Rect Style Thin. | Enable Presentation Mode; selected border is #00FFFF. `documented` (Aqua), `inferred` (RGB) | P1 |
| FR-VIS-108 | Presentation Mode shall hide tracking handles and draw a solid highlight border on the selected element; locked diagrams always use Presentation Mode. | Lock a diagram and select an element; no handles. `documented` | P1 |
| FR-VIS-109 | While dragging a potential child over a valid parent with composite object support on, the parent shall show a hatched border. | Drag a Class over a Package; Package shows hatching. `documented` | P1 |
| FR-VIS-110 | Element lock indicators shall be drawn outside the top left corner: red for fully locked or locked by another user, blue for locked by the current user or their group. | Lock an element as another user; red indicator. `documented` | P5 |
| FR-VIS-111 | A selected connector shall show square handles at both ends and at every bend point, using the same size and colour settings as element handles. | Select a Custom line connector with two bends; four handles. `inferred` | P1 |
| FR-VIS-112 | The new-connector guide line shall be a dashed line drawn either from the exact drag point to the cursor, from centre to centre, or perpendicular between edges, per the Links preferences. | Change mode; guide line anchor changes. `documented` | P1 |
| FR-VIS-113 | Snap and alignment guides shown while moving or resizing elements shall be drawn as thin blue lines with end ticks between aligned edges and mid-points. | `modeling-fundamentals.pdf#p82` and `#p83` show blue guide markers. `measured` | P1 |
| FR-VIS-114 | Context buttons (floating toolbar icons and Quick Linker arrow) shown to the right of a selected element shall not be included in saved images or prints. | Save PNG with an element selected; no buttons or handles appear. `inferred` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagrambehavoir.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/links.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_diag.html, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf

## 5.9 Rectangle notation and compartments

Classifier-like elements are drawn as a rectangle with a name compartment followed by optional feature and property compartments separated by horizontal lines. Many shaped elements (Actor, Use Case, Interface, Activity) can switch to rectangle notation, gaining the same compartments.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-115 | The name compartment shall contain, top to bottom and centred: the stereotype line in guillemets (if shown), the keyword line for elements using rectangle notation (for example «interface», «actor»), the element name (with namespace prefix when enabled), the property string such as {leaf} or {abstract} (when enabled), and the "(from Package)" text where applicable. | Render a stereotyped Class with property string; order matches. `documented` (contents), `measured` (`sysml-models.pdf#p42_0` «block» above name) | P1 |
| FR-VIS-116 | Multiple stereotypes shall be listed comma separated inside one pair of guillemets. | «entity,persistent» renders as one line. `inferred` | P1 |
| FR-VIS-117 | Compartments shall be separated by full-width horizontal lines of the element border colour and width. | Divider pixels equal the border colour in `package-diagram-8220.png` and `sysml-models.pdf#p42_0`. `measured` | P1 |
| FR-VIS-118 | VP-C compartment dividers shall be drawn #5A5A5A while the outer border is #6D6D6D. | `compartmented-element.png` dividers #5A5A5A. `measured` | P1 |
| FR-VIS-119 | The supported standard compartments shall be: Attributes, Inherited attributes, Operations, Inherited operations, Receptions, Requirements, Inherited requirements, Constraints, Inherited constraints, Tags (Tagged Values), Inherited tags, Fully qualified tags, Testing, Maintenance, Discussions, Reviews, Resources, Notes, Project, Package contents, and custom compartments (for example Parts, Flow Ports, Related Elements). | Diagram Properties Elements tab lists each; each can render. `documented` | P1 |
| FR-VIS-120 | Compartments other than Attributes and Operations shall show an italic centred heading naming the compartment (requirements, constraints, tags, discussions, parts, flow ports, ports and so on). | `compartmented-element.png`, `sysml-models.pdf#p42_0`. `measured` | P1 |
| FR-VIS-121 | A compartment without lines shall not be drawn: a Class, Interface, Enumeration, Data Type or Component without attributes shows no Attributes compartment, without operations no Operations compartment, and without either only its name compartment. | Enterprise Architect 17.2 exports of probe classes without features and of the example model (vis-measurements.md, feature compartments). The guide image `shownmsps.png` shows two empty compartments, but the default look does not draw them. `measured` | P1 |
| FR-VIS-122 | The diagram-level Show Compartments settings shall apply to all rectangle-notation elements on the diagram, and per-element Compartment Visibility settings shall take precedence. | Hide Attributes on the diagram but show for one Class; only that Class shows them. `documented` | P1 |
| FR-VIS-123 | Elements whose appearance comes from a Shape Script (for example ArchiMate and BPMN elements) shall not show standard compartments. | ArchiMate element shows no compartments. `documented` | P2 |
| FR-VIS-124 | Feature lines shall show the visibility symbol in a left column (+ public, - private, # protected, ~ package) followed by the feature text starting at a fixed indent. An element with a font face of its own (FR-VIS-015) widens the column with that font: the text starts 3.8 average lowercase advances of the font after the symbol, rounded to whole pixels. | Enterprise Architect 17.2 at 100 percent: the symbol's ink from 5 px and the feature text from 22 px after the left border (vis-measurements.md, feature compartments); with an element font, 72 probe classes in nine faces from 8 to 20 pt: within 2 px for Calibri, 2.7 px on average (vis-measurements.md, feature column with an element font). `measured` | P1 |
| FR-VIS-125 | Attribute text shall be formatted "name: Type" with optional multiplicity "[n..m]", default value " = value" and property string "{readOnly}", each part shown per the diagram Features settings. | Attribute "Base Metal: int" renders as in `compartmented-element.png`. `measured` (format) | P1 |
| FR-VIS-126 | Operation text shall be formatted "name(parameters): ReturnType" with parameter detail None, Type Only, Full Details or Name Only, return type optional, and empty parentheses suppressible. | Each Show Parameter Detail value changes the text accordingly. `documented` | P1 |
| FR-VIS-127 | When "Show Stereotypes" is on, features shall be grouped by stereotype: the features without a stereotype first, then for each stereotype in name order a heading «stereotype» 12 px in, 4 px more than the line pitch below the previous line, above the features that carry it. The same holds for operations. | Enterprise Architect 17.2 exports of a probe class with «id» and «column» attributes and a «create» operation (vis-measurements.md, feature compartments); Enterprise Architect groups by default. `measured` | P1 |
| FR-VIS-128 | Derived features shall show the "/" qualifier and key columns shall show qualifiers such as PK when "Show Qualifiers and Visibility Indicators" is on. | Derived attribute shows "/name". `documented` | P1 |
| FR-VIS-129 | Features shall be filtered by scope (public, protected, private, package) according to the diagram Visible Class Members settings and the new-diagram defaults. | Hide private members; private attributes disappear. `documented` | P1 |
| FR-VIS-130 | Suppressed feature name lists for Attributes, Operations and Tag Names (comma or newline separated) shall hide matching lines. | Suppress "id"; attribute id disappears. `documented` | P1 |
| FR-VIS-131 | The Tags compartment shall list "name = value" lines, optionally grouped by stereotype, with duplicate inherited tags hidden unless "Show Duplicate Tags" is on. | `compartmented-element.png` shows "Rear Type = Wagon". `measured`, `documented` | P1 |
| FR-VIS-132 | Constraint compartment lines shall be shown in braces "{Const01}". | `compartmented-element.png`. `measured` | P1 |
| FR-VIS-133 | The Notes compartment shall show the element notes as plain text, word wrapped, in the Notes colour and italic when Italic Note Element Text is on. | `compartmented-element.png` last compartment. `measured` | P1 |
| FR-VIS-134 | Discussions compartment lines shall be prefixed with a bullet "*" and truncated with an ellipsis when they exceed the element width. | `compartmented-element.png` discussions line ends "separ...". `measured` | P4 |
| FR-VIS-135 | Elements that by default use an icon notation and are switched to rectangle notation shall show a small version of their normal shape as an icon in the top right corner instead of a keyword; this applies at least to Use Case and Activity. | `usecaserectanglenotation.png` shows a small ellipse at top right. `documented`, `measured` | P1 |
| FR-VIS-136 | On Construction diagrams an Actor shall default to rectangle notation. | New Actor on a Construction diagram is a rectangle. `documented` | P4 |
| FR-VIS-137 | Package elements shall list their contents in the body with element type icons and scope symbols when "Package contents" is shown, ordered by name ignoring case, child Packages with a folder icon and public scope, abstract elements (Interfaces among them) in italics; external linked items are included when "Show Linked Items in Package" is on. Each type has its own icon: class (and other classifiers), component, interface, package, actor, use case, requirement, artifact, data type, enumeration, node, object and signal, drawn at the size, place and colours Enterprise Architect 17.2 uses at 100 percent. | `package-diagram-8220.png` shows icons and "+ Loader". Enterprise Architect 17.2 at 100 percent: a 16 px icon cell 2 px in, text 23 px in, 16 px pitch from 4 px below the tab (vis-measurements.md, Packages). `measured`, `documented` | P1 |
| FR-VIS-138 | The vertical pitch of text lines shall be the font's Windows ascent plus descent at the em size (FR-VIS-017) rounded to whole pixels, plus 1 px: 13 px for Tahoma 8 pt and 16 px for Calibri 9 pt at 100 percent; compartments keep about 4 px above the first line [unverified below the last]. | Feature pitch 13 px in `exampleofaclassdiagram.png` (Tahoma, 10 px em), 17 px in `compartmented-element.png` (Calibri, 13 px em), 19 px for Calibri at 15 px em. `measured` | P1 |
| FR-VIS-139 | The name compartment of a Class shall have about 8 px vertical padding above the name and below the last name-compartment line at 100 percent [unverified]. | Divider under "Bodywork" lies 38 px below the top border at 125 percent with one text line. `measured/1.25` | P1 |
| FR-VIS-140 | When an element is too small for its visible content, the content shall be clipped at the element border; autosize shall enlarge the element to its minimum size that shows all content. | Shrink a Class; text clips. Autosize restores. `documented` | P1 |
| FR-VIS-141 | The "Show 'Hidden' Parents" option shall list parent Classifiers not on the diagram in the top right corner of the element. | Enable with an off-diagram parent; its name appears top right. `documented` | P1 |
| FR-VIS-142 | When "Show Namespace" is on, Class, Interface, Enumeration, Component, Node and Artifact names shall be prefixed "Namespace::" and other element types shall show a "(from Namespace)" label beneath the element. | `shownmsps.png` shows "Business Domain Model::BusinessObject1". `measured`, `documented` | P1 |
| FR-VIS-143 | When "Fully Qualified Namespace" is on, the "(from ...)" label shall show the full package path. | `fullyqualifns.png`. `measured` | P1 |
| FR-VIS-144 | The "(from Package)" label shall be drawn centred under the element, italic, in the element text colour, about 6 px below the border at 100 percent. | `package-diagram-8220.png` "(from Controller)" under ConnSeg. `measured/1.25` | P1 |
| FR-VIS-145 | Element aliases shall replace the name ("Alias only") or be shown as "(Alias) name" ("Alias and Name") when the diagram uses aliases. | Set Use Alias; name text changes. `documented` | P1 |
| FR-VIS-146 | Requirement, Change and Issue elements shall show a code letter E, C or I in the top right corner when "Show stereotype icon for requirements" is on. | External Requirement shows "E". `documented` | P4 |
| FR-VIS-147 | Table elements shall show the «column» heading above column lines when "Show «column» stereotype" is on. | Toggle; heading appears and disappears. `documented` | P3 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/compartments.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/usingrectanglenotation.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_elem.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_feat.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_diag.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagrambehavoir.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/compartmented-element.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/shownmsps.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/fullyqualifns.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/usecaserectanglenotation.png

## 5.10 Element geometry reference

Table VIS-T4 gives default creation sizes and the characteristic geometry of each UML and EA element. Sizes are in pixels at 100 percent zoom. "Bbox" values come from dark-pixel bounding boxes on VP-A screenshots and may include a label; they bound the true default from above.

Table VIS-T4 - Element default sizes and shapes

| Element | Default size (w x h) | Shape and decoration | Provenance |
|---|---|---|---|
| Class | 90 x 70 | rectangle; name compartment plus Attributes and Operations compartments | documented (size) |
| Interface | 90 x 70 rectangle, or circle 20 x 20 in circle notation [unverified] | rectangle with «interface» keyword; italic name for abstract | inferred |
| DataType, Enumeration, Primitive, Signal | 90 x 70 [unverified] | rectangle with «dataType», «enumeration», «primitive», «signal» keyword; enumeration literals compartment | measured (bbox 107 x 72 incl. shadow for DataType) |
| Object (instance) | 90 x 50 | rectangle; name underlined "name: Classifier"; run state compartment | measured (`d-object.png` bbox 90 x 50) |
| Component | 90 x 60 [unverified] | rectangle with a component icon (rectangle with two small bars on its left edge, about 13 x 17 px) in the top right corner, 5 px inset; the name centred 10.5 px left of the middle and wrapped within the width less 42 px, clear of the icon | measured (`d-component.png`) |
| Component (UML 1.5 option) | 90 x 70 [unverified] | rectangle with two small rectangles straddling the left edge (32 x 16 at 100 percent equivalent 26 x 13) | measured/1.25 (`hyperlinkexample-9026.png`) |
| Node, Device, Execution Environment | 90 x 90 | 3D box: front face plus a top and right face 8 px deep, the front face's right and bottom lines on the depth faces' edges; a «server» Node shows a server icon in its top right corner instead of the keyword | measured (`d-node.png` bbox 91 x 91; Enterprise Architect 17.2) |
| Artifact | 90 x 60 [unverified] | rectangle with Enterprise Architect's blue document icon (12 x 14 px) 18 px before the right edge and 7 px down; the name placed as on a Component | measured (shape, `artifacttbp.png`; Enterprise Architect 17.2) |
| Deployment Specification | 90 x 60 [unverified] | rectangle with «deployment spec» over the bold italic name | measured (Enterprise Architect 17.2) |
| Package | 90 x 70 [unverified] | tab on the upper left about 2/3 of the width [unverified ratio] and about 17 px high (27 px at 125 percent), body below | measured/1.25 (`package-diagram-8220.png`) |
| Use Case | 90 x 50 [unverified] | ellipse inscribed in the bounds; name centred; extension points compartment below a horizontal line | measured (shape), inferred (size) |
| Actor | 45 x 90 [unverified] | stick figure: head circle, body, arms, legs; name below the figure | measured (proportions, `d-actor.png`) |
| Boundary (analysis) | 50 x 50 figure [unverified] | circle with a vertical bar on the left joined by a horizontal stroke | measured (`d-boundary2.png`) |
| Control (analysis) | 50 x 50 figure [unverified] | circle with an arrowhead on its top | measured (`d-control2.png`) |
| Entity (analysis) | 50 x 50 figure [unverified] | circle with a horizontal line tangent to its bottom | measured (`d-entity2.png`) |
| Activity, Action | 90 x 50 [unverified] | rounded rectangle, corner radius 10 px; in Enterprise Architect's look an Activity's 15 px whatever its size, its name always at the top (line box 8 px down) | measured (shape; Enterprise Architect 17.2 probe activities of 120 x 70 and 200 x 120) |
| Initial node | 20 x 20 | filled circle in the line colour (VP-A black, VP-B #9A8484) | measured (`d-initial.png`) |
| Activity Final | 20 x 20 | circle outline with filled inner circle about 10 px | measured (`d-final.png`) |
| Flow Final | 20 x 20 | circle outline with an X from rim to rim | measured (`d-flowfinal.png`) |
| Decision, Merge | 40 x 40 | diamond touching the mid-points of the bounds | measured (`d-decision.png`) |
| Fork/Join | 100 x 6 horizontal or 6 x 100 vertical [unverified length] | solid bar, VP-A #404040, later themes #464646 to #5A5A5A; in Enterprise Architect's look #404040 with the element shadow, 6 px thick at the top or left of the bounds whatever their stored thickness | measured (thickness, colour; Enterprise Architect 17.2 probe bars stored 6 and 10 px thick) |
| Synch (State) | 20 x 20 [unverified] | circle with asterisk-like spokes | measured (`d-synch.png`) |
| State | 90 x 60 [unverified]; screenshot shows 120 x 60 | rounded rectangle, corner radius about 16 px [unverified]; optional divider under the name when Show State Compartment is on | measured (`d-state.png`) |
| Composite State, State Machine | as State, larger | rounded rectangle with name compartment and region area | measured (`compstate.png`) |
| Region divider | n/a | dashed line separating orthogonal regions | inferred |
| History (shallow/deep) | 20 x 20 [unverified] | circle with "H" or "H*" | measured (`d-historystate.png`) |
| Choice | 20 x 20 [unverified] | diamond | measured (`d-choice.png`) |
| Junction | 20 x 20 [unverified] | small filled circle | measured (`d-junction.png`) |
| Entry Point | 20 x 20 | circle outline on the boundary of a state | measured (`d-entry.png`) |
| Exit Point | 20 x 20 | circle outline with an X | measured (`d-exit.png`) |
| Terminate | 20 x 20 [unverified] | X cross | measured (`d-terminate.png`) |
| Send Signal Action | 90 x 40 [unverified] | pentagon pointing right (convex arrow), the point half the height deep; stored as an Event with `NType` 0. In Enterprise Architect's look stroked through its corners (the right point and bottom line on the right and bottom edges' pixels), the name centred 2 px right of the middle of the part left of the point and 1 px higher | measured (`d-send.png`; Enterprise Architect 17.2 probe events) |
| Accept Event Action | 90 x 40 [unverified] | pentagon with a concave notch on the left, half the height deep; stored as an Event with `NType` 1. In Enterprise Architect's look drawn as the Send Signal Action is | measured (`d-receive.png`; Enterprise Architect 17.2 probe events and the example model's "Order Cancel Request") |
| Accept Time Event (Timer) | 20 x 30 [unverified] | hourglass of two triangles | measured (`d-timer.png`) |
| Data Store | 90 x 50 | rectangle with «datastore» keyword | measured (`d-datastore.png`) |
| Central Buffer Node | 90 x 50 [unverified] | rectangle with «centralBuffer» keyword | measured (`d-centralbuffernode.png`) |
| Action Pin, Activity Parameter, Port | 15 x 15 | small square on the parent border; label outside | measured (shape `d-port.png`), inferred (size) |
| Expansion Node | 15 x 15 per box, 3 boxes | three adjoining squares on the border | inferred |
| Activity Partition | 200 x 100 [unverified] | rectangle with a name band along the top or left | measured (`d-partition.png`) |
| Interruptible Activity Region | 100 x 100 [unverified] | dashed rounded rectangle | inferred |
| Lifeline | head 90 x 50 | rectangle head; dashed vertical line from the head centre, dash 6 to 7 px, gap 4 px | measured (`d-lifeline.png`) |
| Activation (focus of control) | 10 px wide [unverified] | thin rectangle on the lifeline, width set by Sequence preferences | documented (setting), measured (`d-message.png`) |
| Combined Fragment | 120 x 80 [unverified] | rectangle with operator name tab in the top left; tab has a chamfered lower right corner | measured (`d-fragment.png`) |
| Interaction Occurrence (ref) | as Fragment | fragment with "ref" tab and centred name | measured |
| State/Continuation | 80 x 30 [unverified] | rounded rectangle on lifelines | measured (`d-statecontinuation.png`) |
| Diagram Gate | 10 x 10 [unverified] | small square or point on the frame | measured (`d-diagramgate.png`) |
| Message Endpoint (lost/found) | 10 x 10 [unverified] | filled black circle | inferred |
| Note | 120 x 60 [unverified] | rectangle with folded top right corner, fold 11 px | measured (`d-note.png`) |
| Constraint | as Note | note shape with text in braces | inferred |
| Text element | free | text only, no border or fill | documented |
| Boundary (System Boundary) | 200 x 200 [unverified] | rectangle, name at top left; style options solid, dashed, dotted, rounded or filled [unverified list] | measured (`d-boundarybox.png`) |
| Collaboration | 90 x 50 [unverified] | dashed ellipse, the name 14 px below the top | measured (`d-collaboration.png`; Enterprise Architect 17.2) |
| Part, Property | 90 x 30 [unverified] | rectangle "name: Type", the multiplicity after the type ("stock: Book[0..*]"); inside its classifier on the diagram flat, without the gradient and shadow, under a line closing the classifier's compartments | measured (`d-part.png`; Enterprise Architect 17.2) |
| Requirement | 90 x 60 [unverified] | rectangle; status colour bar on the left (see 5.15) | measured |
| Hyperlink | free | icon plus text, hyperlink colour | measured (`hyperlinkexample-9026.png`) |
| Legend | 140 x 120 [unverified] | rounded panel with title and key rows | measured (`take-orders-status-colors-5723.png`) |
| Diagram Frame element | as referenced diagram | frame with title tab, see 5.13 | documented |

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-148 | Each element type shall be created at the default size listed in Table VIS-T4 at 100 percent zoom. | Create each element from the Toolbox; stored geometry equals the table. `documented`/`measured`/`inferred` as tabled | P1 |
| FR-VIS-149 | Autosize shall resize an element to its default size, or to the smallest size that shows all visible content when that is larger; Shape Script defSize shall override the element default. | Autosize a Class with a long name; width grows to fit. `documented` | P1 |
| FR-VIS-150 | Shape Script defSize values below 10 px shall be clamped to 10 px. | defSize(5,5) yields 10 x 10. `documented` | P2 |
| FR-VIS-151 | Each element type shall enforce a minimum size: point-like pseudostates 10 x 10 and rectangle notation elements the height of the name compartment [unverified]. | Drag a Class smaller; it stops at the minimum. `documented` (existence), `inferred` (values) | P1 |
| FR-VIS-152 | Use Cases shall resize proportionally unless "Allow elongated Use Cases" is on. | With the option off, dragging the width changes the height too. `documented` | P1 |
| FR-VIS-153 | Shapes that EA draws in fixed proportion (Actor figure, analysis stereotypes, pseudostates) shall scale the figure to fit within the bounds while keeping its aspect ratio, centred horizontally. | Stretch an Actor wide; figure stays proportional and centred. `inferred` | P1 |
| FR-VIS-154 | Labels of shapes drawn as icons (Actor, Initial, Final, Decision, pseudostates, analysis stereotypes) shall be drawn as movable labels outside the shape, by default centred below it. | `d-initial.png` label "Initial" below the circle. `measured` | P1 |
| FR-VIS-155 | The Decision label shall be placed to the upper right of the diamond by default; in Enterprise Architect's look it is centred above the diamond, its last baseline 4 px above the top corner (Decision, Merge and Choice). | `d-decision.png` label at right; Enterprise Architect 17.2 probe Decision and Merge nodes of 40 and 30 px and the MCP golden activity diagram's "ok?". `measured` | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/drawing_methods.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-object.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-lifeline.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-decision.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-note.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-node.png

## 5.11 Structural element notation details

This section fixes the drawing rules of structural elements beyond their outline.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-156 | The Package tab shall be drawn as a separate rectangle sharing the body's left edge and top border line, with the Package name bold and left aligned in the tab. In the default look the name starts 5 px in, the tab is 20 px tall for a name, with the text line 3 px below its top, and 36 px with a stereotype line above the name (3 px above, 7 px below the text); a «subsystem» Package shows the subsystem icon in a 25 px tab instead of the keyword; the right and bottom border lines of tab and body lie one pixel outside the stored bounds. | `package-diagram-8220.png` name "GenApply" in the tab; Enterprise Architect 17.2 at 100 percent (vis-measurements.md, Packages). `measured` | P1 |
| FR-VIS-157 | The Package tab shall use the element gradient while the body uses a solid fill, in the default look as in VP-B. | Rows 70 and 130 of `package-diagram-8220.png`; Enterprise Architect 17.2 exports at 100 and 137 percent: body #FCF2E3 throughout, tab #FCF2E3 to #F9E3C3. `measured` | P1 |
| FR-VIS-158 | In the default look the Package tab width shall be the larger of 110 px and the name width plus 5 px before and 15 px after it, and at most the body width; a Package stored narrower than its tab plus 10 px, or than its widest contents line plus 3 px, is drawn that wide. Profiles from the guide screenshots use the larger of the name width plus padding and 0.85 of the body width. | Enterprise Architect 17.2 at 100 percent: tabs of 110 px over bodies of 120 to 300 px, 123 and 134 px for longer names; Packages stored 60, 90, 100 and 110 px wide drawn 120, 120, 144 and 149 px wide (vis-measurements.md, Packages); tab 150 px of 177 px body in `package-diagram-8220.png`. `measured` | P1 |
| FR-VIS-159 | The Component icon in the top right corner shall be a small rectangle with two smaller rectangles straddling its left edge, drawn in the border colour with element fill. | `d-component.png`. `measured` | P1 |
| FR-VIS-160 | The Node 3D effect shall draw a parallelogram top face and right face offset up and right, both filled with the element fill shaded slightly darker [unverified shading]. | `d-node.png`. `measured` (shape) | P1 |
| FR-VIS-161 | Ports shall be drawn as small squares centred on the parent border, with the element gradient and shadow, and the name label outside: on the left side below the Port, ending 9 px before its right edge; on the right side below, from 3 px past the Port's middle; on the top side above and right of the Port; on the bottom side below, centred. When "Show Port Classifiers" or "Show Property Type" is on the label shows "name: Type", and "name: ~Type" for a conjugated Port (custom property `isConjugated`). | `d-port.png`; Enterprise Architect 17.2 at 100 percent (vis-measurements.md, Ports and exposed interfaces). `measured`, `documented` | P1 |
| FR-VIS-162 | The provided interface (lollipop) shall be a ball as wide as its bounds' short side (13 px in the 40 x 13 px box Enterprise Architect gives it) at the end away from the owner, filled with the element gradient and casting a shadow, joined to the owner's edge by a line; the required interface (socket) shall be a half circle of the same size at that end, opening away from the owner. | Enterprise Architect 17.2 at 100 percent: 13 px ball and socket at the far end of 40 x 13 px boxes on every side (vis-measurements.md, Ports and exposed interfaces); ball 20 px at 125 percent in `hyperlinkexample-9026.png`. `measured` | P1 |
| FR-VIS-163 | Assembly connectors shall draw ball and socket nested with the ball (14 px across with its outline, filled flat with the element fill) inside the socket (21 px across) at the middle of the connector's middle segment, the later of the two middle segments when there is an even number, centred on a pixel corner. | `d-assembly.png`; Enterprise Architect 17.2 at 100 percent (vis-measurements.md, Ports and exposed interfaces). `measured` | P1 |
| FR-VIS-164 | Exposed interfaces on a Component shall carry their name as a label: on the left and right sides below the box, reaching away from the owner from 4 px inside the owner's edge; on the top side above the ball or socket and on the bottom side below it, centred. | `d-exposeinterface-provided.png` "ProvidedInterface"; Enterprise Architect 17.2 at 100 percent. `measured` | P1 |
| FR-VIS-165 | An Interface in circle notation (`Lollipop=1` in the placement's style) shall be drawn as a ball at the top of its bounds, as wide as the bounds but leaving a 14 px band for the name, filled with the element gradient and casting a shadow, with the name right under it. | Toggle "Use Circle Notation"; Enterprise Architect 17.2 at 100 percent: a 26 px ball in a 100 x 40 px Interface, 6 px in a 40 x 20 px one. `measured`, `documented` | P1 |
| FR-VIS-166 | Analysis stereotypes (boundary, control, entity) on Classes shall render as their icon shapes when "Classes honor analysis stereotypes" and "Use Stereotype Icons" are on; otherwise as rectangles with the stereotype in guillemets. | Toggle; Class with «entity» switches shape. `documented` | P1 |
| FR-VIS-167 | Artifacts and other icon-bearing elements shall show the stereotype icon instead of the stereotype text when both "Show Element Stereotypes" and "Use Stereotype Icons" are on. | Toggle; artifact header changes. `documented` | P1 |
| FR-VIS-168 | Association Class shall draw the class box joined to the association line middle by a dashed line. | `d-associationclass.png`. `measured` | P1 |
| FR-VIS-169 | An N-ary Association shall be drawn as a hollow diamond about 40 x 40 px with association lines to each participant [unverified size]. | Compare with EA. `inferred` | P1 |
| FR-VIS-170 | Qualifiers on Associations shall be drawn as small rectangles attached to the source element edge, lightly shaded when "Shade Qualifier boxes" is on and hidden when "Suppress Qualifier boxes" is on. | Toggle each option. `documented` | P1 |
| FR-VIS-171 | Parameterised (template) Classes shall show a dashed rectangle overlapping the top right corner listing the template parameters. | Create a template Class; dashed parameter box at top right. `inferred` | P1 |
| FR-VIS-172 | Classes stereotyped as Tables in data modeling shall show columns with key qualifiers and the table owner when "Show Data Model Owner" is on. | Toggle owner; "owner." prefix shown. `documented` | P3 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_elem.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/links.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/package-diagram-8220.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/hyperlinkexample-9026.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-component.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-port.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-assembly.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-exposeinterface-required.png

## 5.12 Behavioural element notation details

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-173 | The Actor stick figure shall be drawn within its bounds with a width of about 0.41 of its height, head diameter about 0.29 of the height, arms horizontal at about 0.37 and the hip at about 0.59 of the height, and two legs to the bottom corners; strokes in the line colour; head filled with the element fill. An Actor heading a sequence lifeline is a smaller figure, 11 x 31 px with a 10 px head, arms at 15 px and hip at 20 px. | `d-actor.png` figure 31 x 75 px, head 22 px, arms 28 px and hip 44 px below the top; `exampleofasequencediagram.png` lifeline actor. `measured` | P1 |
| FR-VIS-174 | The Use Case ellipse shall fill the element bounds; when extension points exist a horizontal line shall separate them below the name. | Use Case with extension points shows a divider. `inferred` | P1 |
| FR-VIS-175 | The Initial node shall be a filled circle in the line colour with a shadow; in VP-B the fill is #9A8484. | `activity-decision-6260.png` initial fill #9A8484. `measured` | P1 |
| FR-VIS-176 | The Activity Final shall be an outer ring and a concentric filled dot; in later themes the outer circle is filled light green #CCE2A0 [unverified] and the dot dark grey. | `credit-card-problem.bmp.png` final nodes green with dark dot. `measured` (shape), `inferred` (exact colour) | P1 |
| FR-VIS-177 | The State element name shall be centred at the top; when Show State Compartment is on, a full-width divider shall be drawn under the name; internal activities (entry/, do/, exit/) shall be listed left aligned below. | Toggle option; divider appears. `documented` | P1 |
| FR-VIS-178 | Lifeline heads shall align on a common top line when "Show Life Lines" alignment is on, with the dashed lifeline extending to the diagram's sequence bottom. | Sequence diagram heads share one top y. `documented` | P1 |
| FR-VIS-179 | A lifeline whose element has a defined lifecycle and GarbageCollect enabled shall end with an X just after its last message; a lifeline deleted by a Delete message takes the message in a 10 px activation and ends with an 11 x 10 px X centred 30 px below that activation. | Enable GarbageCollect; X drawn under last message (`documented`); `exampleofasequencediagram.png` ":Cart Item" (`measured`). | P1 |
| FR-VIS-180 | Activation bars shall be drawn as narrow rectangles centred on the lifeline, filled with the element fill and outlined with the line colour; nested activations shall be offset to the right by half the bar width. A bar shall end 15 px below the last Message it takes part in after it starts, or 10 px below its top when there is none; an asynchronous call shall end the sender's bar 15 px below it. | `d-selfmessage.png` nested activation; Enterprise Architect 17.2 probe "Activations" (`docs/research/sequence-storage.md` section 6). `measured` | P1 |
| FR-VIS-181 | The focus-of-control width shall be configurable in points from 0 to 20 in the Sequence preferences. | Set 12; bars widen. `documented` | P1 |
| FR-VIS-182 | Sequence diagram heads shall show the element name and classifier as "name : Classifier", centred. In VP-A, Lifeline rectangles and Actors are regular weight and not underlined, with the name 3 px below the top of a rectangle head; instances drawn as analysis icons are bold and underlined. In Enterprise Architect's look, rectangle heads read "name: Classifier" regular and not underlined; an instance of an Actor is drawn as an Actor figure with a regular label; analysis icons (stereotypes without a profile or from `EAUML`; other profiles keep the rectangle) sit at the top of the head, 5/6 of its smaller side, with bold names, underlined for Objects only; communication diagram instances are bold and not underlined. | `d-message.png` "Object1" regular weight; `exampleofasequencediagram.png` ":Shopping Cart", ":Customer" regular, ":Order Screen", ":Order" bold underlined; Enterprise Architect 17.2 probe heads and example model diagrams 29, 41 and 140 (`docs/research/sequence-storage.md` section 5). `measured` | P1 |
| FR-VIS-183 | Combined Fragment operator tabs shall contain the operator keyword (alt, opt, loop, par, break, critical, neg, assert, strict, seq, ignore, consider, ref) followed by the fragment name, bold, with the tab outlined and its lower right corner chamfered at 45 degrees; operands shall be separated by dashed horizontal lines with guards in brackets at the top left of each operand. In Enterprise Architect's look the tab is 20 px high with its right side 7 px down and then 12 px left, the first guard 2 px below the tab and the others 5 px below their divider, dividers dashed 4 on 3 off, and a one pixel #5D5D5D shadow right of and below the frame; an Interaction Use is filled flat, casts the element shadow and shows its name 3/10 of the way down. | `d-fragment.png` "alt Fragment" tab; Enterprise Architect 17.2 probe fragments and refs (`vis-measurements.md`, "Fragments", "Interaction Uses"). `measured` | P1 |
| FR-VIS-184 | The Combined Fragment interior shall be transparent (no fill) so that lifelines show through, in all profiles [unverified]. | `combinedfragmentconditionorder1.png` interior white matching paper. `measured` | P1 |
| FR-VIS-185 | Sequence notes, when "Show Sequence Notes" is on, shall list each Message's notes down the left edge numbered by message. | `sequencenote.png`. `documented`, `measured` | P1 |
| FR-VIS-186 | Activity Partitions and Swimlanes shall draw a name band (vertical text for horizontal lanes) and lane borders in the configured line colour and width. A lane is vertical when its placement's style has `VPartition=1`, horizontal otherwise. In Enterprise Architect's look the band is 20 px for one line, a vertical lane's name is bold, and the lines are 1.3 px with a grey pixel before the black one on the lane's edges, so adjoining lanes share one line; a vertical lane has no bottom line and a horizontal one no right line. | `d-partition.png`, `activity-partitions.png`; Enterprise Architect 17.2 probe lanes and the example model's eight vertical lanes. `measured` | P1 |
| FR-VIS-187 | Timing diagram lifelines shall draw state and value timelines with time ruler ticks at the bottom. | `exampleofatimingdiagram.png`. `measured` (structure) | P2 |
| FR-VIS-188 | Structured Activities and Expansion Regions shall be dashed rounded rectangles where specified by UML, with the region keyword at top left. | `activity-interruptableexception.png`. `measured` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/sequencediagrams.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagrambehavoir.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_diag.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-actor.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-fragment.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-selfmessage.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/credit-card-problem.bmp.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/sequencenote.png

## 5.13 Notes, boundaries, frames, swimlanes, legends and annotations

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-189 | A Note shall be drawn as a rectangle whose top right corner is cut by a diagonal fold of 11 px, with the fold triangle outlined; text left aligned with about 8 px padding. Notes with another stored style (`StyleEx` `NS`) are plain rectangles with a pin (`NS=3`), a shaded top band (`NS=4`) or a paper clip (`NS=5`), their text lower. Formatted notes shall draw a list item's bullet or number at the text's left edge, 11 px further in per nested level, and its text 30 px in at every level, at the normal line pitch; break tags shall be shown as text. | `d-note.png`: top edge ends 11 px before the right edge; right edge starts 11 px below the top; Enterprise Architect 17.2 probe notes (`vis-measurements.md`, "Note styles"). Enterprise Architect 17.2 at 100 percent: bullets and "1." to "10." start at the text's left edge, a nested bullet 11 px in, item text 30 px in (29 after "10."), lines 13 px apart; `<br>` and `<br/>` appear literally. `measured` | P1 |
| FR-VIS-190 | In VP-A the Note fill shall be #F7F3F6 with a horizontal gradient to about #E0DCE0. | `d-note.png` row 20. `measured` | P1 |
| FR-VIS-191 | A note attached to elements or connectors shall be joined by a dashed Note Link line. | `d-note.png` dashed stub at left. `measured` | P1 |
| FR-VIS-192 | A System Boundary shall be drawn as a rectangle without gradient [unverified], name bold at top left, behind its contents. | `d-boundarybox.png`. `measured` | P1 |
| FR-VIS-193 | A Diagram Frame element shall support appearance options Normal (frame and label), Boundary (no label), Boundary With Name (label without border), Name Only (text only) and Hidden. | Each option changes the drawing. `documented` | P1 |
| FR-VIS-194 | The Diagram Frame element shall show a scaled image of the referenced diagram inside its frame and shall not shrink below the referenced diagram image size. | Shrink the frame; it stops at the image size. `documented` | P1 |
| FR-VIS-195 | In SysML, State and StateMachine diagrams, a non-selectable diagram frame shall grow to fit the diagram bounds but not shrink. | Add an element outside the frame; frame grows. `documented` | P2 |
| FR-VIS-196 | Swimlanes shall be vertical or horizontal bands with a configurable line colour, font colour, font, line width 1, 2 or 3, per-lane background colour, optional title bar names for vertical lanes, bold font option, hidden classifier, hidden names and hidden lines. | Configure each option. `documented` | P1 |
| FR-VIS-197 | Swimlanes shall be drawn behind all elements and shall span the full diagram height (vertical) or width (horizontal). | Swimlane lines run under elements. `inferred` | P1 |
| FR-VIS-198 | A Legend shall be drawn as a rounded panel (VP-B fill #F0F0F0, border #D7D7D7) with a bold centred title (#003060) and one row per entry showing a colour swatch with border and the entry text (#003060). | `take-orders-status-colors-5723.png` legend. `measured` | P1 |
| FR-VIS-199 | Legend style options shall set title size, title colour, background and border colour, with defaults from Standard Colors. | Change background; legend panel recolours. `documented` | P1 |
| FR-VIS-200 | A Hyperlink element shall show a diagram-link icon followed by the target name text in the Hyperlinks colour. | `hyperlinkexample-9026.png` "Sample Diagrams : Class Diagram". `measured` | P1 |
| FR-VIS-201 | Text elements shall draw only their text in the standard Text colour with no border, fill or shadow. | Text element shows no outline. `documented` | P1 |
| FR-VIS-202 | Image elements and elements with an Alternate Image shall draw the image scaled to the element bounds, replacing the shape; the element name, run state, attributes and operations become movable labels around the image. | Assign an image; shape replaced and labels outside. `documented` | P1 |
| FR-VIS-203 | Embedded element labels (Ports, Pins, Parameters) shall be placed outside the parent, adjacent to the embedded element, and shall be rotatable to vertical clockwise or anticlockwise. | Rotate a Port label; text vertical. `documented` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_languages/diagram_frame.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/swimlanes.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/swimlane_details.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/style_options.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_languages/boundary.html, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-note.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-boundarybox.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/take-orders-status-colors-5723.png

## 5.14 Drawing modes: Hand Drawn, Whiteboard, Custom Style

EA can render any diagram in a sketch style, in a white-background whiteboard style, or in the simplified Custom Draw Style. These modes change every element and connector.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-204 | Hand Drawn mode shall draw element outlines and connectors as slightly irregular freehand strokes and text in the hand-drawn font, deterministic for a given diagram so that repeated renders are identical. | `handdrawn.png`; two renders are byte identical. `documented`, `inferred` (determinism) | P1 |
| FR-VIS-205 | Whiteboard mode shall draw all fills and the background white, keeping lines and text; it may combine with Hand Drawn mode. | `whiteboard.png` fill #FEFEFE, lines #000000. `measured` | P1 |
| FR-VIS-206 | Custom Draw Style shall render each element as a white rectangle with name and stereotype centred and notes in parentheses, and each non-stereotyped connector as a solid line with a basic arrowhead; Ports and stereotyped connectors keep their normal notation. | `custom-style-element.png`. `documented`, `measured` | P2 |
| FR-VIS-207 | Custom Draw Style shapes shall be Rectangle (default), Rounded rectangle, Ellipse, Diamond, Triangle and regular Polygons of 5 to 10 sides. | Each shape renders. `documented` | P2 |
| FR-VIS-208 | Custom Draw Style opacity shall be 0, 25, 50, 75 or 100 percent and shall affect only the fill, not border, text or icon. | 50 percent fill shows overlapped elements through. `documented` | P2 |
| FR-VIS-209 | Custom Draw Style text position shall be one of nine positions or Custom (a draggable label); text orientation None, Vertical clockwise or Vertical anticlockwise, the vertical forms hiding stereotype and notes. | Each option renders. `documented` | P2 |
| FR-VIS-210 | Custom Draw Style icons shall be 16, 24 or 32 px (default 32) or image size, at Top Left, Top Center, Top Right (default), Bottom Left, Bottom Center or Bottom Right. | Default icon is 32 px at top right. `documented` | P2 |
| FR-VIS-211 | Custom Draw Style border style shall be Solid, Dashed, Dotted, Dashed-and-Dotted or None. | Each renders. `documented` | P2 |
| FR-VIS-212 | Custom Draw Style stacking shall add 1 to 4 offset outlines behind the element towards NW, NE (default), SW or SE. | Stack 3 NE renders three outlines up and right. `documented` | P2 |
| FR-VIS-213 | A "Description" Tagged Value shall render as a secondary text below a separator line under the name in Custom Draw Style. | `detailstag1.png`. `documented` | P2 |
| FR-VIS-214 | Elements whose Printable flag is off shall be omitted from saved images and printed output but drawn on screen. | Clear Printable; PNG omits the element. `documented` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_elem.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/diagram_customstyle.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/custom_draw_style_toolbar.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/copyimagetodisk.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/handdrawn.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/whiteboard.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/custom-style-element.png

## 5.15 Status colours

Requirements (and other types enabled in the Status types) can show their status as a colour band. The band, its colours and the shadow colouring are visual output that must match.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-215 | When "Show status colors on diagrams" is on, Requirement, Change and Issue elements shall show a vertical status bar along the left side, about 10 px wide at 100 percent, filled with the status colour, separated from the body by a double vertical line. | `take-orders-status-colors-5723.png` row 100: bar #80FF80 x 316 to 328, lines at 329 and 332 (125 percent). `measured/1.25` | P4 |
| FR-VIS-216 | The default status colours shall be Proposed yellow, Approved blue, Validated green, Mandatory orange, Implemented black; Validated measures #80FF80. | Status bar colours per status. `documented` (names), `measured` (Validated) | P4 |
| FR-VIS-217 | The exact RGB of each default status colour other than Validated shall be captured during calibration [unverified: screenshot shows Proposed about #FFFF99 and Approved about #4F7FFF]. | Calibration report. `inferred` | P4 |
| FR-VIS-218 | When the option is off, the status bar and shadows shall use the standard fill and shadow colours. | Turn off; bar shows standard fill. `documented` | P4 |
| FR-VIS-219 | Status colour display shall extend to any element type enabled on the Status types page. | Enable for Use Case; Use Case shows status colour. `documented` | P4 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_domains/color_coded_requirements_status.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/objectappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/take-orders-status-colors-5723.png

## 5.16 Connector line styles and routing

Connectors have a routing style that determines their geometry. Each style must produce the same polyline or curve as EA from the same stored points.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-220 | The connector styles shall be Direct, Auto Routing, Custom Line, Bezier, Tree Style Vertical, Tree Style Horizontal, Lateral Vertical, Lateral Horizontal, Orthogonal Square and Orthogonal Rounded. | Line Style menu lists all ten. `documented` | P1 |
| FR-VIS-221 | Direct shall draw one straight segment between the two attach points; the user may slide the segment within limits but not bend it. | Direct connector has exactly two points. `documented` | P1 |
| FR-VIS-222 | Auto Routing shall draw only horizontal and vertical segments with 90 degree bends, computed automatically; the number and position of bends shall not be user editable. | Move an element; bends recompute. `documented` | P1 |
| FR-VIS-223 | The Auto Routing algorithm shall reproduce EA's route for the same element geometry: a straight line through the middle of the overlap when the elements overlap on one axis; otherwise from where the straight line between the attach points leaves the source to where it enters the target, with one bend when these lie on a horizontal and a vertical side, or a Z through the middle of the gap when both lie on horizontal (or both on vertical) sides. | Probe pairs C, F and G produce identical points. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-224 | Custom Line shall pass through user line points in order; Ctrl or Shift click adds a point, Ctrl click removes it; "Tidy Line Angles" and Auto Tidy shall nudge near-orthogonal segments to exact orthogonal within the Tidy line gap. | Add points; segments follow them. `documented` | P1 |
| FR-VIS-225 | Individual Custom Line segments may be suppressed; the connector name label shall then be shown at both ends of the hidden segment. | Suppress the middle segment; two name labels. `documented` | P1 |
| FR-VIS-226 | Bezier shall draw a smooth cubic curve between the ends and be available only for Data Flow, Mind Mapping, State Flow, State Transition, Object Flow and Control Flow connectors. | Bezier option absent for Association. `documented` | P1 |
| FR-VIS-227 | Tree Style Vertical shall route with two right-angle bends: vertical from the source, horizontal along a bus 50 px before the target's side facing the source (its near side when the source's centre lies before or level with the target's), vertical into the middle of that side; Horizontal shall be the transposed form. | Probe s-V and s-H match. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-228 | Generalizations shall be created in Tree Style Vertical when "Generalization link style Default = Tree" is on, and in Auto Routing otherwise. | Toggle; new Generalization style differs. `documented` | P1 |
| FR-VIS-229 | Tree style connectors with the same target shall share the bus segment and draw a single end marker where they merge [unverified]. | Three Generalizations to one parent show one triangle. `inferred` | P1 |
| FR-VIS-230 | Lateral Vertical shall route across from the source level with the target's centre, then vertically into the target; Lateral Horizontal the other way round; a bend inside an element falls back to Auto Routing. | Probe s-LV and s-LH match. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-231 | Orthogonal Square shall allow user line points with all segments forced horizontal or vertical and square corners. | Drag a point; segments stay orthogonal. `documented` | P1 |
| FR-VIS-232 | Orthogonal Rounded shall be Orthogonal Square with each bend replaced by a circular arc of radius 6 px, reduced when a segment is shorter than twice the radius, its straight parts on whole pixels. Without line points both orthogonal styles run vertically through where the straight line between the attach points leaves the source, then horizontally level with where it enters the target, cut back to the stretch between the elements. | Probe s-OR and pairs C, R, U, L, T, Q match. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-233 | The default style for new connectors shall be set in the Links preferences as Direct, Routed, Custom, Square or Rounded, default Direct [unverified]. | Fresh profile creates Direct connectors. `documented` (choices), `inferred` (default) | P1 |
| FR-VIS-234 | Keyboard shortcuts shall switch the selected connector style: Ctrl+Shift+D Direct, Ctrl+Shift+A Auto Routing, Ctrl+Shift+C Custom, Ctrl+Shift+Z Bezier. | Press each; style changes. `documented` | P1 |
| FR-VIS-235 | Connector line width shall default to 1 px, configurable from 1 to 4 px globally (Pen Width) and 1 to 5 px per connector. | Set Pen Width 3; new connectors 3 px. `documented` | P1 |
| FR-VIS-236 | The default connector colour shall be the Connector Lines standard colour (default appearance #4B4B4B, VP-A #000000, VP-B #69738C); note links take the Note Line colour. | Enterprise Architect 17.2: connector cores #4B4B4B at 100, 137 and 200 percent, note links #B0B0B0. Connector pixels in `d-message.png` and `activity-decision-6260.png`. `measured` | P1 |
| FR-VIS-237 | When "Enable Connector line jumps" is on (default), a solid-line connector crossing another connector shall draw a small semicircular hoop at the crossing. | `credit-card-problem.bmp.png` hoop where the [Valid] flow crosses. `documented`, `measured` | P1 |
| FR-VIS-238 | The line jump hoop shall be drawn on the later-drawn connector, a half circle of radius 6 px bulging to the right-hand side of the direction of travel (up on a line running left, down on one running right); dashed connectors shall not jump. | Probe jumps: hop x 309 to 321, rows 192 to 198. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-239 | Information Engineering and IDEF1X connector notations shall be selectable per diagram and shall replace UML end markers on Associations with crow's foot or IDEF1X symbols; Associations with Shape Scripts keep their scripts. | Switch notation; ends change. `documented` | P3 |
| FR-VIS-240 | "Draw Aggregations Reversed" shall place the aggregation and composition diamond at the source end instead of the target end. | Toggle; diamond moves. `documented` | P1 |
| FR-VIS-241 | Connectors from a self-message or reflexive association shall loop out to the right of the element with three segments; a self message leaves the activation bar, reaches 40 px to the right, returns 15 px lower into an 11 px nested activation, and carries its label above the loop starting 3 px right of the bar. | `d-selfmessage.png` loop (`measured`, shape); `exampleofasequencediagram.png` "addItem" and "check" (`measured`). | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/connectorstyles.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/links.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagramsettings.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagrambehavoir.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_conn.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/credit-card-problem.bmp.png

## 5.17 Connector end markers and dash patterns

Table VIS-T5 gives the end marker and line pattern of every connector. Sizes are at 100 percent zoom and 1 px pen; markers scale with pen width [unverified].

Table VIS-T5 - Connector notation

| Connector | Line | Source end | Target end | Labels by default | Provenance |
|---|---|---|---|---|---|
| Association (undirected) | solid | none | none | name middle top | measured (`d-association.png`) |
| Association (directed, source to target) | solid | none | open arrowhead | name | documented (preference) |
| Association non-navigable end | solid | small X near the end when "Show Non-Navigable Ends" | | | documented |
| Aggregation | solid | none | hollow diamond 20 x 11 at the whole end | | measured (`d-aggregate.png`, size from composition) |
| Composition | solid | none | filled diamond 20 x 11 in line colour | | measured (`d-compose.png` x 161 to 180, y 35 to 45) |
| Generalization | solid | none | hollow closed triangle, about 15 long and 14 wide [unverified] | | measured (shape `d-generalize.png`) |
| Realization | dashed | none | hollow closed triangle as Generalization | | measured (`d-realizeclass.png`) |
| Dependency | dashed | none | open arrowhead 15 long, 10 wide | stereotype middle | measured (`d-dependencyclass.png`) |
| Usage, Abstraction, Trace, Package Import, Package Merge | dashed | none | open arrowhead | «use», «abstraction», «trace», «import», «merge» | measured (`package-diagram-8220.png` for import, merge) |
| Include | dashed | none | open arrowhead | «include» | measured (`d-include.png`) |
| Extend | dashed | none | open arrowhead | «extend» | measured (`d-extend.png`) |
| Nesting (containment) | solid | none | circle with plus, about 18 diameter, at the container end | | measured/1.25 (`package-diagram-8220.png`) |
| Assembly | solid | | ball and socket at the middle | | measured (`d-assembly.png`) |
| Delegate | solid | none | open arrowhead with «delegate» | | inferred |
| Information Flow | dashed | none | open arrowhead with «flow» and conveyed items | | inferred |
| Realization of interface (lollipop) | solid | | ball | | measured |
| Control Flow | solid | none | open arrowhead | guard in brackets | measured (`activity-decision-6260.png`) |
| Object Flow | solid | none | open arrowhead | | measured (`d-objectflow.png`) |
| Interrupt Flow | solid zig-zag (lightning bolt) | none | open arrowhead | | measured (`d-interruptflow.png`) |
| State Transition | solid | none | open arrowhead | trigger [guard] /effect on one line; an effect longer than 10 characters starts a line of its own | measured (`d-transition.png`; label lines from probe transitions, `docs/research/vis-measurements.md`) |
| Sequence Message, synchronous | solid | none | filled closed arrowhead | sequence number and signature | measured (`d-message.png`) |
| Sequence Message, asynchronous | solid | none | open arrowhead | | inferred (UML) |
| Return Message | dashed | none | open arrowhead | | measured (`d-message.png`) |
| Create Message | dashed [unverified] | none | open arrowhead to the lifeline head | | inferred |
| Lost / Found Message | solid | filled circle at the endpoint (found at source, lost at target) | | | inferred |
| Communication Message | short arrow parallel to the Association, 24 px along a level or upright one and 22 px along a sloping one; a reply dashed | | filled arrowhead (open for asynchronous calls and replies) | number : signature | measured (probe communication diagrams, `docs/research/vis-measurements.md`) |
| Note Link | dashed | none | none | | measured (`d-note.png`) |
| Role Binding, Represents, Occurrence | dashed | none | open arrowhead with keyword | | measured (`d-rolebinding.png`, `d-occurrence.png`) |
| Deployment, Manifest | dashed | none | open arrowhead «deploy», «manifest» | | inferred |
| Communication Path | solid | none | none | | measured (`communicationpath.png`) |
| Data Flow, Mind Map links | solid or Bezier | none | open arrowhead | | inferred |

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-242 | Each connector type shall be drawn with the line pattern and end markers of Table VIS-T5. | Reference diagram with every connector compared with EA. As tabled | P1 |
| FR-VIS-243 | The open arrowhead shall consist of two strokes from the tip back 15 px with a half-width of 6 px, tip exactly on the element border. | Probe e-ends. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-244 | The filled and hollow diamonds shall be 19 px long along the line and 10 px across, tip on the element border, the line ending at the far vertex; an Aggregation or Composition navigable toward the whole adds an open arrowhead beyond the diamond's far vertex. | Probe e-ends (26 by 14 px at 137 percent); example model "Order Management Hierarchy". Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-245 | Hollow triangles (16 px long, 12 px across) and hollow diamonds shall be filled with the default element fill (#FCF2E3 in the default appearance, whatever the element's colour) so that the line does not show through. | Probe e-ends. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-246 | Dashed connectors (Dependency, Realization, Include, Extend and other dashed types in Table VIS-T5) shall use a dash of 7 px and a gap of 4 px at 100 percent in the default appearance, each growing by 2 px per added pen width in saved images (7.7 and 4.7 at 137 percent, 9 and 6 at 200 percent); note links use 4 and 3 px. VP-A uses 8 and 3 px, VP-B about 8 and 2 px [unverified, measured as 8.5 and 4 at 125 percent]. | Enterprise Architect 17.2: a horizontal dependency has periods 11, 12.5 and 15 px at 100, 137 and 200 percent; the note link 7, 8.4 and 11 px. `d-realizeclass.png` row 43 "8 on, 3 off"; `package-diagram-8220.png` row 117 period 12.6 px. `measured` | P1 |
| FR-VIS-247 | Dash phase shall start at the source end with a full dash. | Calibrate against EA. `inferred` | P1 |
| FR-VIS-248 | Lifeline dashes shall use a dash of 7 px and a gap of 4 px, and every stem of a sequence diagram shall run down to its lowest lifeline bottom. | `d-lifeline.png` col 57; Enterprise Architect 17.2 at 100 percent. `measured` | P1 |
| FR-VIS-249 | Line style "double" from Shape Scripts shall draw two parallel lines. | Script with SetLineStyle("double") renders two lines. `documented` | P2 |
| FR-VIS-250 | The nesting symbol shall be a circle about 18 px in diameter with a plus whose arms reach the circle, filled with the paper colour [VP-B shows #DFD9DA], at the container end. | `package-diagram-8220.png` col 454, row 182. `measured/1.25` | P1 |
| FR-VIS-251 | The Interrupt Flow shall be drawn as a zig-zag: straight from the source, one sharp reversal forming a lightning shape at the middle, straight to the target. | `d-interruptflow.png`. `measured` | P1 |
| FR-VIS-252 | When "Show Uses arrowheads" is on, Use connectors in Use Case diagrams shall draw an open arrowhead at the target; otherwise a plain line. | Toggle. `documented` | P1 |
| FR-VIS-253 | Association end markers shall not be drawn when an Association has no direction and "Association default = source --> target" is off. | Create Association with the option off; no arrow. `documented` | P1 |
| FR-VIS-254 | Connectors with Shape Scripts shall draw the source, target and main shapes from the script instead of standard markers, using endPointX and endPointY to join the line. | Script with a target circle renders it. `documented` | P2 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/links.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_conn.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/drawing_methods.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/shape_attributes.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-dependencyclass.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-compose.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-realizeclass.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-lifeline.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-interruptflow.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/d-message.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/package-diagram-8220.png

## 5.18 Connector labels and attachment

A connector carries up to six standard floating labels plus guard, stereotype and constraint text. Labels can be moved, hidden, coloured, bolded, rotated and given a direction arrow.

Table VIS-T6 - Connector label positions

| Label slot (Shape Script name) | Default content | Default position |
|---|---|---|
| LeftTopLabel | source role name | near the source end, on the upper or left side of the line |
| LeftBottomLabel | source multiplicity | near the source end, opposite side |
| MiddleTopLabel | connector name (with optional direction arrow) | centre of the line, above |
| MiddleBottomLabel | stereotype in guillemets, guard, constraints | centre of the line, below |
| RightTopLabel | target role name | near the target end, upper or left side |
| RightBottomLabel | target multiplicity | near the target end, opposite side |

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-255 | Each connector shall support the six label slots of Table VIS-T6 with the listed default content. | Association with roles, multiplicities, name and stereotype shows six labels. `documented` (slot names) , `inferred` (content mapping) | P1 |
| FR-VIS-256 | Middle labels shall be centred horizontally on their anchor whatever the line direction, so that on vertical lines they straddle the line. The anchor is the centre of the middle segment for an odd number of segments; for an even number it is the centre of the segment, of the two meeting at the middle vertex, that holds the half-way point of the line, and a label that would reach across the neighbouring segment moves along until it clears it by 5 px. | `exampleofastatemachineorstatechart.png`: [Cancel], [Delete], [Restore], [Purge] straddle their lines; the bent [Send] and "Account Limit Reached" labels within 1 px; `activity-decision-6260.png` [Order Rejected] within 7 px. `measured` | P1 |
| FR-VIS-257 | The MiddleBottom stereotype label shall be centred below its anchor 2 px below the line at 100 percent, the MiddleTop label 2 px above; a MiddleTop label of several lines keeps its first line there, the others running down over the line; lines are centred on each other unless the label stores left or right alignment (`ALN`). | Probe lab-out "nm", probe wrap; example model `PlayerState` stores `ALN=0`. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-258 | End labels shall be placed by the side of the element the end lies on: at a top or bottom side both beyond the end, the role right-aligned 9 px left of the line and the multiplicity 7 px right of it (a line leaving its source upwards 4 and 2 px; the multiplicity of one arriving at its target from below 11 px), 4 px below or 6 px above the end (5 px at a source end); at a left or right side both extend away from 4 px (left) or 2 px (right) beyond the end, the role 6 px above the line, the multiplicity 4 px below; an end constraint such as {ordered} is a second line of the multiplicity label. | Probe lab-out and lab-in, ten directions, labels of 1 to 11 characters, all within 0 px. Enterprise Architect 17.2 at 100 percent, `docs/research/vis-measurements.md` "Connectors". `measured` | P1 |
| FR-VIS-259 | Labels moved by the user shall keep their offset relative to their anchor when elements or connectors move. | Move a label, then an element; label follows. `documented` | P1 |
| FR-VIS-260 | Label context options shall include Edit, Set Label Color, Hide, Bold, Label Rotation (horizontal, vertical clockwise, vertical anticlockwise), Text Alignment (left, centre, right), Direction (name label only, arrow towards source or target), Default Position and Default Color. | Each option affects the label drawing. `documented` | P1 |
| FR-VIS-261 | The direction arrow shall be a small filled triangle drawn as part of the name label and shall not be drawn when the name is empty or only spaces. | Name "owns" with direction shows a triangle; empty name shows none. `documented` | P1 |
| FR-VIS-262 | When "Use Opaque Diagram Labels" is set for a rendition (Screen, Printing and others), labels overlapping lines or borders shall hide them with a background-coloured box. | Enable; label covers the line beneath. `documented` | P1 |
| FR-VIS-263 | "Suppress All Connector Labels" shall hide every label; "Show Stereotype Labels" shall control stereotype labels; "Show Connector Property String" shall control constraint text; "Suppress Link Constraints" shall hide constraints. | Toggle each. `documented` | P1 |
| FR-VIS-264 | The public visibility "+" prefix on role names shall be shown only on diagrams that store `SPT=1` in `StyleEx` (written on new diagrams). | Example model "Actual Organizations" (no `SPT`: `member`) and "Domain Modeling" (`+billing`). `measured` | P1 |
| FR-VIS-265 | Guard conditions shall be shown in square brackets "[guard]" next to Control Flows and Transitions in the label text colour. | `activity-decision-6260.png` "[Order Rejected]" #595959. `measured` | P1 |
| FR-VIS-266 | Sequence numbers shall prefix Message labels when "Show Sequence Numbering" is on, using dotted hierarchical numbering such as "1.2". | `d-message.png` "1.2 Message()". `measured`, `documented` | P1 |
| FR-VIS-267 | Connector label text shall use the diagram font at regular weight in the Text colour (VP-B #595959). | `package-diagram-8220.png` labels. `measured` | P1 |
| FR-VIS-268 | Connector ends shall attach to the visible outline of the element: rectangle edges for rectangular shapes, the curve for ellipses and circles, and the diamond edge for diamonds. | Diagonal Direct connector to a Use Case ends on the ellipse. `measured` (`d-extend.png`) | P1 |
| FR-VIS-269 | With "Exact placement" a new connector shall attach where the user dragged from and released; with "Center to center" the line shall aim at the element centres and be clipped at the outlines. | Create with each option; endpoints differ. `documented` | P1 |
| FR-VIS-270 | A Shape Script SetAttachmentMode("diamond") shall restrict attachments to edge mid-points; "normal" allows any edge point. | Script element accepts only mid-point attachments. `documented` | P2 |
| FR-VIS-271 | Pinned connector ends shall stay at their stored attach point when elements move. | Pin an end and move the element; end stays at the same relative point. `documented` | P1 |
| FR-VIS-272 | A connector attached to an element feature (attribute or operation) shall end at the left or right border at the vertical centre of that feature's line. | Link to an attribute; end aligns with that line. `documented` (feature linking), `inferred` (geometry) | P1 |
| FR-VIS-273 | Multiple connectors between the same two elements shall be spread so they do not overlap [unverified spacing]. | Two Associations between the same pair are drawn apart. `inferred` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/reserved_names.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/drawing_methods.html, https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagramsettings.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/links.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_conn.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/sequencediagrams.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/package-diagram-8220.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/activity-decision-6260.png

## 5.19 Local styles, Diagram Legends and Default Appearance

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-274 | The Style panel shall set per-diagram text colour, fill colour, line colour, line width (1 to 5) and font of selected objects, and named styles shall be savable, applicable and deletable. | Save style "Hot", apply to another element; colours copied. `documented` | P1 |
| FR-VIS-275 | Default Appearance shall set an element's background colour, border colour, border width (1 to 5), font and font colour for every diagram on which the element appears, with a Reset to defaults action. | Change fill; element changes on two diagrams. `documented` | P1 |
| FR-VIS-276 | A Diagram Legend shall automatically apply fill, line and font colours to elements and connectors matching its rules (for example by stereotype or status). | Legend rule for stereotype X recolours matching elements. `documented` | P1 |
| FR-VIS-277 | "Instance has Classifier style" shall copy the classifier's default appearance to new instances. | New instance takes the classifier fill. `documented` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/using_the_style_panel.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/configuredefaultappearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/legends.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagrambehavoir.html

## 5.20 Shape Script rendering primitives

Stereotypes can replace or extend the native drawing with a Shape Script. Open Architect needs a renderer for the complete primitive set below; the scripting language itself belongs to the MDG chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-278 | The shape coordinate space shall be 0 to 100 in each axis mapped onto the element bounds (percentages), except roundrect corner sizes, setorigin offsets and anchor offsets, which are in pixels. | rectangle(0,0,100,100) fills the bounds; roundrect corners keep size when resized. `documented` | P2 |
| FR-VIS-279 | The renderer shall implement rectangle, roundrect, ellipse, arc, arcto, moveto, lineto, bezierto, polygon (regular, centre, sides, radius, rotation), startpath, endpath, strokepath, fillpath, fillandstrokepath and startcloudpath (puff width default 30, height 15, noise 1.0). | A script using every primitive renders like EA. `documented` | P2 |
| FR-VIS-280 | The renderer shall implement print, println, printwrapped and printifdefined text output in the element font, which scripts cannot change except for bold and italic attributes. | println("a") and bold=true render bold text. `documented` | P2 |
| FR-VIS-281 | Arcs shall be drawn anticlockwise from the ray through the start point to the ray through the end point on the ellipse bounded by the given rectangle. | Arc(0,0,100,100,95,0,5,0) renders the top arc as in `arc.png`. `documented`, `measured` | P2 |
| FR-VIS-282 | The renderer shall implement setpen (colour and width 1 to 5), setpencolor, setpenwidth, setfillcolor, setfontcolor, setdefaultcolors and setlinestyle with solid, dash, dot, dashdot, dashdotdot and double. | Each command changes subsequent drawing. `documented` | P2 |
| FR-VIS-283 | For multi-segment connector scripts, all segments except the centre segment shall use the first line style used for drawing, and the centre segment the second. | `mixedsegs.png` reproduced. `documented` | P2 |
| FR-VIS-284 | The renderer shall implement image(name, l, t, r, b) using the model Image Manager, drawnativeshape, drawparentshape, addsubshape with layout types leftright, topdown and border (N, E, S, W, CENTER), setfixedregion, hidelabel and showlabel. | Sub-shape example renders four stacked ellipses as in `subshapeexample.png`. `documented` | P2 |
| FR-VIS-285 | The renderer shall support the attributes bold, italic, noShadow, h_align, v_align, layoutType, preferredWidth, preferredHeight, fixedAspectRatio, scalable, rotatable, orientation (decorations NW to W), dockable, editableField, endPointX, endPointY and the four anchor offsets. | Each attribute affects rendering as described. `documented` | P2 |
| FR-VIS-286 | Reserved shapes main, label, decoration <name>, ChildElement and RelatedElement for elements, and main, source, target and the six label shapes for connectors, shall be honoured. | Decoration at NE renders in the top right corner. `documented` | P2 |
| FR-VIS-287 | Colour queries getUserFillColor, getUserBorderColor, getUserFontColor, getUserPenSize, getDefaultFillColor, getDefaultLineColor and getStatusColor shall return the values described in 5.5, 5.7 and 5.15. | Script fills with getstatuscolor() shows the status colour. `documented` | P2 |
| FR-VIS-288 | Custom compartments from setcompartmentname and appendcompartmenttext shall render like standard compartments with the given heading. | Script adds compartment "risks". `documented` | P2 |
| FR-VIS-289 | "Show Shape Scripts" on a diagram (default on) shall toggle between script and native rendering without affecting custom compartments. | Toggle; elements switch to native shapes. `documented` | P2 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/drawing_methods.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/shape_attributes.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/color_queries.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/sub-shapes.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/reserved_names.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_elem.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/arc.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/mixedsegs.png

## 5.21 Non-UML language palettes

BPMN, ArchiMate and SysML use their standard notations, drawn by EA with its own default palettes. Table VIS-T7 records the colours that could be measured.

Table VIS-T7 - Default palettes of other languages

| Language / element | Fill | Border | Provenance |
|---|---|---|---|
| BPMN Activity / Task | #FBF7DB with gradient | #9A8484 | measured (`bpmn-models.pdf#p33`) |
| BPMN Start Event | #FCC5C2 | #BD9C9B, 1 px | measured |
| BPMN End Event | #FCC5C2 to #FAACA8 | #9A8484, 3 px | measured |
| BPMN Intermediate Event | as Start, double ring [unverified] | | inferred |
| BPMN Gateway | #CCE2A0 with gradient, X or other marker in grey | #9A8484 | measured |
| BPMN Sequence Flow | n/a | #69738C, filled arrowhead | measured |
| BPMN Pool / Lane | white [unverified] | #9A8484 | inferred |
| ArchiMate Business layer | #FFFFC0 solid | #9A8484 | measured (`example-25-...-9637.png`) |
| ArchiMate Application layer | #C0FFFF solid | #9A8484 | measured (`example-27-...-9638.png`) |
| ArchiMate Technology and Physical layers | #C0FFC0 solid | #9A8484 | measured (archimate.pdf extracts) |
| ArchiMate Motivation | #C0C0FF solid | #9A8484 | measured (`example-18-...-9263.png`) |
| ArchiMate Strategy | #FFC080 solid | #9A8484 | measured (`example-21-...-9636.png`) |
| ArchiMate Implementation and Migration | #FFE0E0 [unverified] | #9A8484 | inferred |
| SysML Block (VP-D) | #FDFAF7 solid | #5A5A5A | measured (`sysml-models.pdf#p42`) |
| SysML Requirement (VP-D) | #F1FBEF solid | #5A5A5A | measured (`sysml-models.pdf#p6`) |
| SysML other kinds (VP-D) | #DAEAFC, #F5EDD8, #FAF9E6 | #5A5A5A | measured (`sysml-models.pdf#p7`, `#p9`) |

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-290 | BPMN 2.0 elements shall render in standard BPMN notation using the Table VIS-T7 palette by default. | Reference BPMN diagram matches `bpmn-models.pdf#p33`. `measured` | P2 |
| FR-VIS-291 | ArchiMate elements shall render with solid layer colours from Table VIS-T7 and the standard ArchiMate shapes or icon decorations. | Reference ArchiMate diagram matches the example images. `measured` | P2 |
| FR-VIS-292 | SysML blocks and other SysML elements shall render with «block» and similar keywords, the SysML compartments (parts, references, values, operations, constraints, flow ports, ports) and the Table VIS-T7 palette. | `sysml-models.pdf#p42` reproduced. `measured` | P2 |
| FR-VIS-293 | The default palettes for every other MDG Technology shipped with EA shall be defined by the Open Architect MDG definitions and calibrated against EA. | Calibration report per technology. `inferred` | P2 |
| FR-VIS-294 | Stereotype default appearance (fill, border, font colour, and image) from an MDG Technology or profile shall apply unless overridden by Default Appearance or local style. | Apply a stereotype with bgcolor; element recolours. `documented` | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/languages/archimate.pdf, https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_frameworks/set_default_appearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/example-25--business-passive-structure-elements-9637.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/example-21--capability--resource--and-course-of-action-9636.png

## 5.22 Diagram frame on exported images

A diagram frame is a labelled border optionally added around saved, printed or copied diagram images. It is distinct from the Diagram Frame element.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-295 | Diagram frames shall be enabled independently for images saved to file, printed and copied to the clipboard. | Enable for file only; clipboard copy has no frame. `documented` | P1 |
| FR-VIS-296 | The frame shall be a 1 px rectangle in image pixels at every scale, round(6 x scale) px in from the image edges (6 px at 100 percent, 8 px at 137 percent). | Enterprise Architect 17.2 exports at 100 to 300 percent: frame line at x = y = 6, 7, 8, 8, 9, 11, 12, 15, 18 for 100, 110, 125, 137, 150, 175, 200, 250, 300 percent; right and bottom lines at round((page side - 6) x scale). `measured` | P1 |
| FR-VIS-297 | The frame title tab shall sit in the top left corner, contain the diagram kind abbreviation followed by the diagram name (for example "act Activity Decision", "pkg Package Diagram", "cmp HyperlinkExample", "req Take Orders Status Colors"), and have a vertical right side that turns into a 45 degree chamfer at its lower right corner. With the default 8 point Calibri the tab is 20 px high with a 6 px vertical part at 100 percent and 26 px with 7 px at 137 percent; the title is regular weight (its ink density is that of regular text, not of the bold names), starts 5 (137 percent: 6) px right of the frame line, and the tab ends 20 (26) px after the title. | Enterprise Architect 17.2 exports of a probe diagram at 100 to 300 percent (`vis-measurements.md`, "Saved images"). `measured` | P1 |
| FR-VIS-298 | The diagram kind abbreviations shall be: act (Activity), class (Class and Profile), cmp (Component), composite structure (Composite Structure), custom (Custom), deployment (Deployment), object (Object), pkg (Package), req (Requirements), sd (Sequence, Communication, Interaction Overview and Timing), stm (State Machine), uc (Use Case), ibd and bdd (SysML). | Enterprise Architect 17.2 exports of one diagram of each type built by Open Architect. `measured` (Analysis inferred as analysis) | P1 |
| FR-VIS-299 | The frame and tab lines shall be the profile frame colour and the title regular weight in the image font size (10 px at 100 percent, 15 px at 137 percent for 8 point Calibri); in VP-D the tab is filled #DCDCDC. | Enterprise Architect 17.2 exports: title stems as thin as regular Calibri at 300 percent. `measured` | P1 |
| FR-VIS-300 | A diagram showing its own frame (`SF=1` in its `StyleEx`) shall draw its owner (the diagram's parent element, or the element of the package that owns it) as that frame and have no export frame: a transparent rectangle whose title tab, filled #F7F3F7, shows the diagram kind and the diagram's name in regular type (tab 20 px high, its right side 6 px down then a 45 degree chamfer, the title 7 px right of the frame line, the tab ending 20 px after the title at 100 percent), the owner's regions below the tab with their names in brackets, and the rectangle grown, without storing it, to the left of an element left of it, 37 px past the right of an element right of it and 63 px below an element below it (elements on its border excepted). A framed sequence diagram does not draw its own Interaction instead (`sequence-storage.md`, section 5). | Enterprise Architect 17.2 exports of probe StateMachine, Activity and State owners with and without `SF=1` and a composite link, and of the example model's diagram 365 (`vis-measurements.md`, "Diagram frames drawn by the owner"). `measured` | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagramsettings.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_languages/diagram_frame.html, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/activity-decision-6260.png, https://sparxsystems.com/enterprise_architect_user_guide/17.2/images/package-diagram-8220.png, https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

## 5.23 Image export fidelity

Saved images must reproduce the on-screen rendering exactly, at the configured scale, in each supported format.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-301 | Diagrams shall be savable as BMP, GIF, EMF, WMF (placeable), PNG, JPG, TGA and SVG files. | Save in each format; files open in standard viewers. `documented` | P1 |
| FR-VIS-302 | Diagrams shall be exportable to PDF through the print path with vector content. | Print to PDF; text is selectable. `inferred` | P1 |
| FR-VIS-303 | The saved image shall be the content (the elements, connector routes, labels and text, without shadows) plus fixed margins at 100 percent: with the frame 35 px left and right, 6 px plus the tab plus 17 px above and 30 px below (the image is the content plus 70 x 73 px with the default font); without the frame 10 px all round. The label of a Port or exposed interface counts as the box Enterprise Architect keeps for it (`LBL` `CX` x `CY`), placed nearer the element than the drawn text (FR-VIS-161). At other scales the image is this page scaled and rounded half up. | Enterprise Architect 17.2: a 100 x 70 class at (100, 100) exports at 100 percent as 170 x 143 px with its border at x = 35 to 134; probe diagrams of 300 to 2400 px exported at 100 to 300 percent; one labelled Port or exposed interface per side (vis-measurements.md, Ports and exposed interfaces). `measured` | P1 |
| FR-VIS-304 | Bitmap formats shall be scaled by "Scale Saved Bitmaps to", default 137 percent, choices from 100 to 400 percent; vector formats shall not be scaled. The content is drawn at the scale rounded to sixtieths (137 percent draws it at 41/30, 1.3667) with its coordinates rounded half up to whole pixels; lines are as wide as the scale. Text is laid out again at the 100 percent em times that scale, rounded to whole pixels (14 px for a 10 px em at 137 percent), from whole pixel origins. | Enterprise Architect 17.2: element borders of probe diagrams fall at round(x x 41/30) at 137 percent and at round(x x scale) at 110, 125, 150, 175, 200, 250 and 300 percent; class names and features have the same ink widths as Enterprise Architect's at 137 and 200 percent. `measured` | P1 |
| FR-VIS-305 | Clipboard bitmap copies shall be scaled likewise when "Apply scale to clipboard" is on; metafile copies shall never be scaled. | Toggle; pasted bitmap size changes. `documented` | P1 |
| FR-VIS-306 | When a bitmap would exceed the Image Memory Limit (default 48 MB), the image shall be scaled down to fit. | Save a very large diagram; output dimensions shrink. `documented` | P1 |
| FR-VIS-307 | Saved images shall use a white background unless a background tile is set, or the theme background with "Use Dark Theme Style", or the document and HTML background options for report images. | Save with cream paper; PNG background white [unverified for VP-A cream]. `documented` | P1 |
| FR-VIS-308 | PNG export shall be 24-bit RGB without alpha; JPG export shall use quality 90 or higher [unverified]; GIF shall use an adaptive 256 colour palette. | Inspect file headers. `inferred` | P1 |
| FR-VIS-309 | SVG export shall emit vector shapes, gradients as SVG gradients, and text as text elements with the font family and size, so that the SVG rendered in a browser matches the PNG within anti-aliasing tolerance. | Render SVG in a browser and diff against PNG at 100 percent. `inferred` | P1 |
| FR-VIS-310 | EMF export shall emit vector records with text as text records, honouring the inverted rotated text option. | Open EMF in a viewer; text is editable. `documented` (option), `inferred` (records) | P2 |
| FR-VIS-311 | Selection handles, hatching, grid dots, page borders and context buttons shall never appear in exported images. | Export with a selected element; none appear. `inferred` | P1 |
| FR-VIS-312 | "Print in Color" off shall print in black and white; page headers and footers shall be printed when enabled in diagram properties. | Print both ways. `documented` | P1 |
| FR-VIS-313 | Rotated images (90 degrees) for document generation shall be available for bitmap output only. | Enable Rotate Images; BMP output rotated. `documented` | P3 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/copyimagetodisk.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagramsettings.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/the_application_desktop/diagram_appearance.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/appearance_options_diag.html, https://sparxsystems.com/enterprise_architect_user_guide/17.1/modeling_fundamentals/copydiagramimagetoclipboar.html

## 5.24 Visual conformance testing

The renderer is accepted by image comparison against EA. These requirements define how that comparison is run.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-VIS-314 | The project shall maintain a reference corpus of EA repository files covering every element type in Table VIS-T4 and every connector in Table VIS-T5 under each built-in theme, with EA-exported PNGs at 100 percent scale produced during calibration (kept outside the shipped product). | Corpus manifest lists each type and theme. `inferred` | P1 |
| FR-VIS-315 | For Enhanced-1 output, rendered PNGs shall match the EA reference with zero differing pixels outside text, and with at most 1 percent of text pixels differing by more than 16 RGB steps per channel. | Automated diff passes for the corpus. `inferred` | P1 |
| FR-VIS-316 | For Basic output, rendered PNGs shall match the EA reference exactly, including text, when the same fonts and OS font smoothing are used. | Automated diff reports zero differing pixels. `inferred` | P1 |
| FR-VIS-317 | Every value marked `inferred` or `[unverified]` in this chapter shall be replaced by a calibrated value before the corresponding requirement is closed. | Calibration report references every such ID. process | P1 |

Sources: https://sparxsystems.com/enterprise_architect_user_guide/17.2/welcome/index.html
