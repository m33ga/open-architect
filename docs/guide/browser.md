# The Browser

The Browser is the model tree: the packages of the project, the diagrams, elements, attributes and operations inside them, in the same order as Enterprise Architect's Project Browser. Show it with the top button of the activity bar or `Ctrl+Shift+E` (EA keymap: `Ctrl+1`).

It loads one level at a time and draws only the rows on screen, so it stays fast with tens of thousands of elements.

## Finding things

- Type in **Filter by name** to show only items whose name matches, with the packages that hold them.
- With the tree focused, type the first letters of a name to jump to it.
- **Edit > Find in Model...** (`Ctrl+Shift+F`) searches the names of every package, element, feature and diagram in the project, whatever the Browser has loaded; choose a match to open the diagram or show the item in the Browser.
- From a diagram, **Find in Browser** (`Alt+G`, or the context menu) shows the selected element in the tree.

## Keyboard

| Keys | What they do |
|------|--------------|
| Up and Down arrows, `Page Up`, `Page Down`, `Home`, `End` | Move the selection; with `Shift`, extend it. |
| Right and Left arrows | Expand and collapse a node, or move to its first child or its parent. |
| `Enter` | Open the selected diagram. |
| `F2` | Rename the selected item. |
| `Delete` | Delete the selected items after asking. |
| `Shift+F10` or the Menu key | Open the context menu. |
| `Ctrl` or `Shift` with a click | Select several items. |

## Creating and changing

Right-click a package or element for its context menu:

| Item | What it does |
|------|--------------|
| **New Package** | Adds a package inside it. |
| **New Diagram...** | Opens the New Diagram dialog: a name (the package's name by default) and a diagram type. See [Diagram types](../diagrams.md). |
| **Add Element** | Adds a Class, Interface, Enumeration, Data Type, Component, Actor, Use Case, Node, Artifact, Requirement or Note. |
| **Add Attribute**, **Add Operation** | On an element: adds a feature, then edit it in the Inspector. |
| **Rename** | Renames in place (`F2`). |
| **Delete** | Deletes the item and everything in it from the model, after a confirmation that names what goes. The deletion is an undo step. |

## Drag and drop

- Drag items onto a package or element to move them there; the order of packages can be changed the same way. Hold `Ctrl` while dropping to copy instead.
- Drag attributes and operations onto another element to move them to it.
- Drag elements onto an open diagram to place them there. Hold `Ctrl` while dropping an element on a diagram to choose how it is placed: as a link to the element itself, as an instance of it, or as a new child that specializes it.
