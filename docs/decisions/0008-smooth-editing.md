# 0008 Smooth direct manipulation and the editing gaps of the desktop application

Status: accepted. Extends D-04, D-05 and decisions 0002 and 0005. Measurements are in [`docs/research/desktop-performance.md`](../research/desktop-performance.md); `cargo xtask perf` repeats them.

## Budgets

Every direct manipulation frame (drag, resize, rubber band, zoom, pan) paints within 16 ms of its input; a command round trip, from the edit to the frame showing the committed rendering, takes under 50 ms; a typical diagram opens in under 200 ms; no update flashes or relayouts. The application measures itself: `src/canvas/perf.ts` records input to paint, command to paint and open to first paint in the release build (a few number writes per frame), and `e2e/perf.mjs` drives the release build on a 12 element, a 400 element and a 50,000 element project and reads them back.

## What the measurement found, and what changed

**Commits wait for the disk.** A command itself takes about 0.2 ms; its SQLite commit takes 11 ms on an NVMe disk and 120 ms on a hard disk (two to three synchronous writes in rollback journal mode), and the first commit of a session up to 1.7 s on the hard disk. Alternatives:

| Option | Verdict |
|---|---|
| `synchronous = OFF` or `NORMAL` | Rejected: a power cut can then lose or (in rollback journal mode) corrupt a model; the model file is the user's work. `NORMAL` also only saved a quarter. |
| Write ahead log | Rejected for now: it changes the file header that the baseline reads, and leaves `-wal` and `-shm` files beside the model. |
| Keep full durability and never make the user wait for it | Chosen. A drag shows the exact rendering of what it commits while the pointer moves (below), so the commit's latency is invisible for direct manipulation. |

**Projecting a diagram read thousands of rows one by one,** 450 ms for 400 elements. Two changes:

- Rows are read by column name, and SQLite's name lookup compares the name with every column of the statement; the wide EA tables have 60 to 90 columns, so reading a row cost more than the query. `oa-repo` remembers the position of a name per statement and checks it on every use (`sql::column`): 450 ms became 380 ms.
- The window keeps the projection it drew last and a log of the changes of the latest 256 revisions. When everything since only moved, sized, restyled or reordered placements and links of the diagram, `Queries::diagram_scene_after` projects just those again and keeps the rest (and the diagram index). Anything else, or a diagram with messages, projects everything. A test checks that the result equals a full projection.

**The whole display list crossed the bridge and was parsed again after every edit** (2 MB and 8,300 paths for the large diagram). `render_diagram` now takes the revision of the rendering the canvas has, and when the view's size and glyph table allow, answers with a patch: the drawing order of segments (the items before the first group, then each element or connector group), sending only the segments that differ. The canvas keeps prepared operations per segment and parses only what was sent. A patch that does not fit what the window has is refused and the whole list is fetched.

**Creating an element in a large package read the whole package** to find the next position, and the page cache was 2 MB: generating 50,000 elements took minutes. The writer remembers the next position per owner during a transaction, and connections use a 64 MB page cache.

**The Browser read every loaded level again after each structural change.** The change notification names the items created or changed and the node each is listed under now; the Browser reads only the levels that list them now or listed them before, and their parents' levels for the child counts. Deleted items still refresh every loaded level, because their place in the tree went with them.

**Painting.** The view's off-screen cache holds the view and half a view around it, not the whole diagram, so a zoom step repaints only what is visible and stays sharp instead of scaling a bitmap; only a zoom far out on a large diagram, where most of it is visible, still shows the scaled image for 120 ms. Overlay colours are read once per theme instead of every frame. Lines of 1 pixel and less keep their width on screen below 100 percent (FR-VIS-046) instead of fading.

## Live drag preview

A drag shows exactly what its release will commit (FR-DGM-347, FR-DGM-359, FR-DGM-511): elements at their new bounds with the lines that follow them, routed by the real router, and the labels that make way.

- `Renderer::render_subset` places and routes the whole scene as a full rendering does, but draws only the groups of the given scene ids, with display list coordinates relative to the view's origin. Shapes and labels of the other items are not drawn, so a preview costs a fraction of a rendering.
- `preview_edit` takes the dragged elements' bounds, line points or label moves, applies them to a copy of the view's projection and renders the items they change: the moved elements, their connectors, and connectors whose labels the moved elements cross. It answers the group ids it replaces; the canvas leaves those out of its picture and paints the preview on the overlay with the same transform and the software rasterizer, so the pixels match the committed rendering.
- One request is in flight at a time; pointer moves in between keep only the newest. Until the first answer the dashed outlines of decision 0005 show; after release the preview stays until the committed rendering replaces it, so nothing jumps.

Line jumps (FR-VIS-237) of connectors that are not attached to the dragged elements are not redrawn during the drag; they update on release.

## Editing additions

- **Content-based sizing.** Each window's session gets the shared renderer (`Session::set_renderer`), so elements created without a size and automatic layouts fit their content (FR-VIS-149). Layout Diagram and Layout Selected Elements are in the Diagram menu, the diagram and element context menus and the command palette.
- **Copy, cut and paste** (FR-DGM-389 to FR-DGM-394, FR-DGM-401). `PasteElements` places elements as links (the elements themselves, with the connectors to elements already shown) or as new elements (copies with features, stereotypes, tagged values, constraints and nesting, stamped with the current date, with copies of the connectors whose both ends are copied). Packages are always pasted as links. A cut removes the elements from their diagram in the same step as the paste. The clipboard holds GUIDs and positions only. Paste goes to the pointer, or beside the originals; a paste onto the elements' own diagram creates copies, because an element shows once per diagram (FR-DGM-272). Paste as New shows the dialog of FR-DGM-391 unless "Don't show this again" was chosen.
- **Quick Linker** (FR-DGM-303, FR-DGM-304, FR-DGM-307, FR-DGM-308). The arrow is part of the selection geometry and hit test in Rust. Its menus are data, as D-07 asks: the element tools of the diagram's Toolbox that some connector tool may join to the source, and the connector tools the metamodel's connection rules allow between the two types. `CreateLinked` creates the element and the connector in one step. Ctrl+Shift+Arrow opens the menus for an element off that edge.
- **Connector labels** move by dragging, and hide, show and reset from the context menu (FR-DGM-525, FR-DGM-526). `SetLinkLabel` stores the move as the offset of FR-VIS-259 in the label's own slot; the bridge maps the drawn slot back to the stored one, swapping the ends of a line drawn reversed.
- **Autosize** (Alt+Z), **Space Evenly** horizontally and vertically, **Toolbox Shortcut menu** (Insert), **Toolbox page pinning** (pinned pages of other diagram types show collapsed; the common pages cannot be unpinned), **arrow key selection** of the neighbouring element or the next connector, with S held to add to the selection (FR-DGM-333, FR-DGM-334, FR-DGM-337).

- **Navigation and windows.** Scrollbars and the Pan and Zoom window (FR-DGM-158, FR-DGM-169, FR-DGM-170), Find in Diagram and Find in Model, tab reordering, pinned tabs, Close Other Tabs and a list of all tabs, a New Window command (each window has its own session, decision 0005), the Inspector for several selected elements (shared fields, one step for all), the drop dialog of FR-DGM-273 for Ctrl drops from the Browser (Link, Instance or Lifeline, Child) and Ctrl drag copies in the Browser (FR-DGM-402).
- **The web view stays out of the way.** Release builds cancel the web view's own print, reload, find, page zoom, caret browsing and page context menu; text fields keep their own context menu.
- **Every command must be permitted.** A command missing from `build.rs` or the capability is refused at run time with "not allowed", which no unit test of the command notices; the first live preview was silently refused that way. A test now compares the registered handler list with both.

## Tests

`oa-app` tests the incremental projection against full projections, paste, labels, spacing and autosize with undo. The desktop crate tests display list patches. The front end tests patch application, Browser level selection and the line width rule. `cargo xtask e2e` runs `e2e/features.e2e.mjs` after the editing scenario: it uses the Quick Linker, checks that the overlay draws the dragged class and its line during a drag, names a connector and drags its label, selects with the arrow keys, copies and pastes, autosizes, undoes everything, and the integrity check must find the project clean.
