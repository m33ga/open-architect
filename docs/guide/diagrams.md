# Drawing and editing diagrams

A diagram shows some of the model's elements and the relationships between them. The same element can be on several diagrams; deleting it from one diagram keeps it in the model.

## Creating a diagram

Right-click a package in the Browser and choose **New Diagram...** (or **Diagram > New Diagram...**; `Ctrl+Insert` in the EA keymap). Give it a name and pick a type; the types whose elements have Toolbox pages are listed first. See [Diagram types](../diagrams.md) for what each type offers today.

## Adding elements and relationships

- **Toolbox.** Show it with the second button of the activity bar (`Ctrl+Alt+T`). It lists the tool pages of the open diagram's type and the common pages. Click a tool, then click on the diagram to place it; or drag the tool onto the diagram. `Shift+Click` a tool to keep it selected for several placements; `Escape` stops it. Search the Toolbox by name, and pin a page from its context menu to show it for every diagram type.
- **Toolbox shortcut menu.** Press `Insert` on the diagram to pick an element tool at the pointer.
- **Relationships.** Pick a relationship tool and drag from one element to another. A relationship the UML rules do not allow is refused while the pointer is still over the target, and the status bar says why. Hold `Shift` while dragging to add bend points.
- **Quick Linker.** A selected element shows a small arrow beside its upper right corner. Drag it to another element to choose a relationship, or to an empty spot to create a new, connected element in one step. `Ctrl+Shift+Arrow` opens the same menus from the keyboard.
- **From the Browser.** Drag elements from the Browser onto the diagram. Hold `Ctrl` while dropping to place an instance or a specialization instead of the element itself.

New elements get a name like `Class1`; press `F2` to rename.

## Selecting

- Click an element or a relationship; `Ctrl+Click` or `Shift+Click` adds to the selection or removes from it; drag on an empty spot to select everything inside a rectangle; `Ctrl+A` selects all.
- The last element you clicked is the context element, drawn with a hatched border. Alignment and size matching follow it.
- With a selection, the arrow keys select the next element in that direction (hold `S` to add it instead), or the next relationship. `Escape` clears the selection.

## Moving and sizing

- Drag elements to move them; hold `Shift` to keep the move on one axis. The diagram shows exactly what the move will commit, lines and labels included, while you drag.
- Drag one of the eight handles to resize. `Alt+Z` (**Autosize**) fits an element to its content.
- `Shift+Arrow` moves the selection by one pixel, `Ctrl+Arrow` makes it wider, narrower, taller or shorter.
- Elements snap to a 10 pixel grid; **Diagram > Snap to Grid** switches that off.
- With two or more elements selected, **Diagram** and the context menu offer **Align** (left, right, top, bottom, centres), **Same Width**, **Same Height** and **Same Height and Width**; with three or more, **Space Evenly Horizontally** and **Vertically**.
- **Diagram > Layout Diagram** lays the whole diagram out automatically: no overlaps, generalizations pointing up, notes beside their elements, and several connectors between the same two elements spread apart. Use case diagrams are laid out left to right, sequence diagrams the way Enterprise Architect lays them out. **Layout Selected Elements** does the same for the selection.
- **Z-Order** in the context menu brings elements forward or sends them back.

## Relationships

- Drag the middle of a selected line to add a bend point and move it; drag a bend point to move it; `Ctrl+Click` a bend point removes it. A line with bend points becomes a custom line.
- Drag an end of a selected line onto another element to reconnect it.
- **Line Style** in the context menu switches between Direct, Auto Routing, Custom Line, the tree and lateral styles, and Orthogonal Square and Rounded (EA keymap: `Ctrl+Shift+D`, `Ctrl+Shift+A`, `Ctrl+Shift+C`).
- **Reverse Direction** swaps the source and the target.
- Drag a label to move it; **Labels** in the context menu hides, shows or resets them.

## Sequence diagrams

- Draw a Message by dragging a Message tool from one lifeline's stem to another; it goes in at the height where you started, and the Messages, fragments and refs below it move down to make room, as in Enterprise Architect. Started on a lifeline's head, it goes below the other Messages.
- Click a Message to select it, then drag it (or one of its ends) up or down to move it: everything below it moves by as much, and the fragments around it grow or shrink to keep it inside. It stops at the Message before it; hold `Shift` to drag it past other Messages and change their order.
- `Delete` (or **Delete Message** in the context menu) deletes a selected Message, since a Message belongs to the diagram it is drawn on; what was below it moves up into its room.

## Names and properties

Press `F2`, use **Edit Name** in the context menu, or click a selected element again after a moment to rename it in place; `Enter` commits, `Escape` cancels. Everything else about an element, a relationship or the diagram itself is in the [Inspector](inspector.md); double-click an element or choose **Properties** in its context menu to go there.

## Copy, paste and delete

- `Ctrl+C`, `Ctrl+X` and `Ctrl+V` copy, cut and paste elements. A plain paste places the same elements on another diagram; **Paste as New...** (`Ctrl+Shift+V`) creates copies with their features, stereotypes, tagged values and the relationships between them. `Ctrl+D` duplicates the selection beside it (in the EA keymap `Ctrl+D` deletes from the diagram instead).
- `Delete` takes the selection off the diagram and keeps it in the model.
- `Ctrl+Delete` (**Delete from Model**) deletes the elements from the whole project after a confirmation that names what goes. It can be undone.

## Viewing

- `Ctrl` with the mouse wheel zooms around the pointer; the wheel scrolls, `Shift` with the wheel scrolls sideways. Hold `Space` or the middle mouse button and drag to pan.
- `Ctrl+=` and `Ctrl+-` zoom in and out, `Ctrl+0` goes to 100 percent and `Ctrl+Alt+0` fits the diagram to the view. The zoom controls are also in the status bar.
- **Pan & Zoom Window** (`Ctrl+K Ctrl+P`) shows the whole diagram with the visible part marked.
- **Find in Diagram** (`Ctrl+F`) finds elements on the diagram by name.

## Exporting

`open-architect export` renders any diagram of a project to SVG or PNG with the same renderer the window uses:

```sh
open-architect export shop.qea --diagram "Model/Shop/Domain model" -o domain.svg
open-architect export shop.qea --diagram "Model/Shop/Domain model" --format png --scale 2 -o domain.png
open-architect export shop.qea --all --out-dir diagrams
```

See the [command line reference](../cli.md).
