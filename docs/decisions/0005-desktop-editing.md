# 0005 Projects and diagram editing in the desktop application (milestone M4b)

Status: accepted. Extends D-01, D-04, D-05, D-07 and decision 0002.

## One session per window, on its own thread

- Each window owns one `oa_app::Session`, held by a `SessionActor`: a worker thread that creates the session and runs every request against it in order. A session holds its repository as a trait object that is not `Send`, so it cannot live in Tauri state directly; the actor makes the ownership explicit and serialises model access, so two requests never interleave. Tauri commands send the worker a closure and wait for its result. A panic inside a request is caught and reported as an internal error; the worker keeps running.
- The hosts of all windows are kept by window label (`Hosts`), so a second window gets its own session.
- After every request that changed the model the worker sends one `project-changed` event to its window: the new model revision, the step names, whether the Browser's structure may have changed (packages, elements, features or diagrams), and the undo and redo history. The user interface refreshes what depends on that (the rendering of open diagrams, loaded Browser levels, the Inspector) and never keeps model state of its own.
- Projects open with the native file dialog (`tauri-plugin-dialog`, called from Rust so no dialog permission is granted to the web view), by dropping a `.qea` or `.qeax` file on the window, from the recent projects list (kept by the user interface: it is a user preference, not model data) or from the command line argument. Opening the file that is already open (for example read only) closes it first so the file lock is released. Open errors say what to do next.
- Saving: the baseline writes every change to the repository at once, and so does the session (each command commits its own transaction). There is no unsaved state, no Save command and no dirty marker on tabs; the status bar says "All changes saved" or "Read only".

## Editing commands

All edits go through `oa-app` commands (D-04). The user interface sends an `EditOp` (generated TypeScript type), which the bridge turns into one command batch and one named undo step ("Move element", "Create Class Class1", "Align left"). Additions to `oa-app`, kept in new modules where possible:

- Commands `SetZOrder`, `ArrangeObjects` (align edges and centres, same width, height or size, following a context element), `SetDiagramOptions` (the display options of SRS 06 sections 8 to 11, stored in `PDATA`, `StyleEx` and the diagram columns), `SetLinkAppearance` (connector colour and width on one diagram) and `ReorderPackage`.
- `SetDiagramLink` now writes the tree and lateral line styles the way the projection reads them (`Mode=3` with `TREE=V|H|LV|LH`) and removes `TREE` for every other style; before, switching a tree style back to Direct had no visible effect.
- Queries for an editor (`view.rs`): the Browser children of a node including attributes and operations, the ancestors of an item, the Browser name filter (on the repository's search), the diagram index that maps the projection's scene ids to model GUIDs, default element names `<Type><n>` counted per owner (FR-DGM-262), and the diagram display options.
- `Session::check_connection` runs the create command's legality rules without changing anything, so a connector being drawn is refused while the pointer is still over the target, with the rule's message.

New placements take Enterprise Architect's z-order (z-order 1 is in front, decision 0003; evidence in research section 13.1). `AddToDiagram` puts a new element in front of everything, with two exceptions: an element whose parent is on the diagram goes directly in front of its parent, and an element placed over others goes behind the ones it contains. Pasted elements go in front, in the order they have on the source diagram. The editor sends no `SetZOrder` after creating or pasting, so the desktop application and MCP clients stack new elements the same way. (Until milestone M6, `AddToDiagram` stacked later placements behind earlier ones, and the editor brought new elements to the front.)

## Hit testing from the renderer's geometry

`oa-render` reports where it drew everything: `Renderer::render_with_layout` returns the display list together with a `SceneLayout` (element bounds and outlines with their minimum sizes, connector routes as polylines with their user line points, label boxes, and the diagram point the display list starts at). `hit.rs` answers hit tests against it, front most first: handles of the selection (eight per element, sitting outside the border, FR-VIS-101 to FR-VIS-104; one at each connector end and bend point, FR-VIS-111), labels, connector lines within a tolerance of 4 screen pixels, then elements from the top of the z-order down. Rectangle selection takes the elements and connectors wholly inside.

The desktop bridge keeps the layout and the diagram index of every project diagram it rendered, by diagram GUID and revision. Hit tests, the selection's geometry and drop targets are answered from that cache without waiting for the session worker, so pointer feedback never queues behind an edit. The user interface handles GUIDs only.

## Direct manipulation in the user interface

- Coordinates: the view's position is that of the diagram origin, and the display list is drawn at its origin (the margin-adjusted corner of the content). An edit that grows the diagram to the left or top therefore does not move what is on screen.
- Drags preview on an overlay canvas above the diagram, in screen pixels: dashed rectangles for moves and resizes, a dotted line for connectors, line points and end reattachment, the hatched inner outline of the target element (FR-DGM-306, FR-DGM-488; red when the connection is refused), and the selection rectangle. Release commits one command. The preview stays until the new rendering arrives, so a shape never jumps back while the change is written. The overlay is never part of the display list, so it never appears in exports (FR-VIS-311).
- What the overlay computes is input handling only: pointer offsets, snapping a corner or edge to the grid (FR-DGM-372, 10 pixels by default, switchable), Shift constraining a move to one axis, and the minimum size the renderer reported (FR-VIS-151). The numbers the preview shows are the numbers the command commits.
- Selection follows the baseline: click, Ctrl or Shift click toggles, a plain click on an element of a multiple selection reduces the selection to it on release, the last clicked element is the context element that alignment and size matching follow and is drawn with the hatched border (FR-DGM-328), Escape clears.
- Connectors are drawn by arming a connector tool and dragging from one element to another; Shift while dragging inserts bend points (FR-DGM-489). A selected line shows handles at its ends and line points: dragging a point moves it, dragging the line inserts and moves a new one, Ctrl or Shift click on the line adds one and Ctrl click on a point removes it (FR-DGM-511 to FR-DGM-514). A line with points becomes a Custom Line. Dragging an end handle onto another element reattaches that end (FR-DGM-539).
- Renaming in place: F2, the context menu, or a slow second click on a selected element opens an editor over the name; Enter or leaving the field commits, Escape cancels (FR-DGM-263).
- Delete removes from the diagram (Delete, and Ctrl+D in the EA keymap); Ctrl+Delete deletes from the model after a confirmation that names what goes (FR-DGM-407, FR-DGM-408, FR-UI-1530). Unlike the baseline, deleting from the model can be undone: the session records it like every other change, and the confirmation says so.

## Toolbox data

The Toolbox pages are data in the `oa-notation` registry (`Toolboxes`, D-07): pages per stored diagram type for the class, package, object, use case, component and deployment diagrams, plus the common element and relationship pages shown on every diagram (FR-DGM-217, FR-DGM-228). Tools name stored element and connector types with an optional stereotype, target-end aggregation and direction; a test checks that every tool names a metamodel type with a native notation, so no tool creates a placeholder. Icons are original artwork in the user interface, keyed by the tool's icon name.

## Browser

The Browser loads one level at a time and renders only the visible rows of a flat list of the expanded tree (22 pixel rows plus a margin), so the number of nodes in the model does not change the cost of a frame. The filter searches names in the repository and shows the matches with their ancestors. Drag and drop uses pointer events rather than HTML drag and drop: the web view's file drop handling (which opens dropped project files) disables HTML drag and drop inside the page on Windows, and pointer events give the same behaviour for moves within the tree and drops on the diagram.

A level is read in bulk: `ModelRead` gained `package_element_summaries` (only the columns a row shows), `package_child_count` and `package_element_child_counts` (one grouped query per kind of child), each with a default built on the item reads so other repositories keep working. A package of 50,000 elements previously cost a full element read and four count queries per element; with the bulk reads its level is read in about 0.3 s in a release build, and expands in about 3 s end to end in the window of a debug build. The Inspector reads a package without its contents for the same reason.

## Bindings

The generated TypeScript bindings are split by area (`diagram`, `project`, `canvas`, `edit`, `inspect`); the generator adds `import type` lines for types a file uses from another one. 64-bit integers of payloads are declared as TypeScript numbers (`#[ts(type = "number")]`): diagram coordinates and positions are far inside the exact range of a double.
