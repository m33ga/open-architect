# The window

Open Architect shows one project per window. The diagram is the work; everything around it is arranged so it stays out of the way.

| Part | Where | What it does |
|------|-------|--------------|
| Title bar | top | The menus (**File**, **Edit**, **View**, **Diagram**, **Settings**, **Help**), the open project and diagram, and **Search commands**, which opens the command palette. |
| Activity bar | far left | Switches the side panel between the **Browser**, the **Toolbox** and the **Agents** panel. The view on show carries a small teal square. The button at the bottom opens the theme and keymap settings. |
| Side panel | left | The [Browser](browser.md) (the model tree), the Toolbox (tools for the open diagram) or the [Agents panel](../agents.md). |
| Editor | centre | One tab per open diagram. With no project open it shows the start page. |
| Inspector | right | The properties of what is selected; see [the Inspector](inspector.md). |
| Status bar | bottom | Messages, the save state ("Saved" or "Read only"), the zoom controls and the keymap in use. |

## Start page

With no project open, the editor shows **New Project**, **Open Project**, the projects you opened recently (pin one to keep it at the top, or remove it from the list) and the sample diagrams. Sample diagrams are read only; they show the four appearance profiles Open Architect reproduces. See [Projects](projects.md).

## Tabs

Double-click a diagram in the Browser to open it in a tab. Drag tabs to reorder them; the tab context menu pins a tab or closes the other tabs, and the list at the right end of the tab strip shows every open tab. `Ctrl+W` closes a tab, `Ctrl+PageDown` and `Ctrl+PageUp` move between tabs.

## Arranging the window

- `Ctrl+B` hides and shows the side panel, `Ctrl+Alt+B` the Inspector. Drag the splitters between the parts to resize them.
- **Zen mode** (`Ctrl+K Z`) hides everything but the diagram; the same keys bring the window back.
- **View > Reset Layout** restores the default arrangement.
- **File > New Window** (`Ctrl+Shift+N`) opens a second window with its own project.
- `F6` and `Shift+F6` move the keyboard focus from one part of the window to the next.

## Command palette

`Ctrl+Shift+P` or `F1` opens the command palette. Type part of a command's name to find it; the palette shows each command's key and runs it on `Enter`. Every menu item and every shortcut is a command, so anything you can do is in the palette. See [Commands and keyboard shortcuts](shortcuts.md).

## Theme and keymap

**Settings** chooses the theme (**Follow System Theme**, **Light Theme**, **Dark Theme**; `Ctrl+K Ctrl+T` toggles light and dark) and the keymap (**Modern** or **EA**). The diagram keeps its own colours in both themes, as Enterprise Architect draws it.

## Updates

**Help > Check for Updates** looks for a newer release and installs it after you agree. **Settings > Check for Updates at Start** does that check at every start; it is off by default. Both need a build signed for updates: version 0.1.0 is not, so the check says that this build cannot update itself and points to the Releases page, where newer versions are downloaded by hand. See [Installing Open Architect](../install.md#updates).
