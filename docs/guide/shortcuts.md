# Commands and keyboard shortcuts

Every function of Open Architect is a command with a stable name. The menus, the command palette and the keyboard shortcuts all run the same commands, so a command is called the same everywhere.

- **Command palette:** `Ctrl+Shift+P` or `F1` (EA keymap: `Ctrl+Shift+Q`), or the search button in the title bar. Type part of a name; the palette also matches common alternative names, such as "Color Theme" for the theme commands. A command that cannot run says why, for example "Select two or more elements".
- **Keymaps:** **Settings** offers two keymaps. **Modern** follows current desktop editors. **EA** keeps the default shortcuts that Enterprise Architect users know, and gives shell commands only keys EA does not use. Commands without a key in a keymap are still in the menus and the palette.
- **Reference in the app:** **Help > Keyboard Shortcuts Reference** (`Ctrl+K Ctrl+S` in the Modern keymap) lists the keys of the keymap in use.
- **macOS:** `Ctrl` in the tables means the Command key.
- **Two-step keys:** `Ctrl+K Z` means press `Ctrl+K`, release, then press `Z`.
- **(diagram):** the key works while a diagram has the keyboard focus; elsewhere the key keeps its usual meaning, for example in text fields.

## Keys on the diagram

These work on a focused diagram in both keymaps:

| Keys | What they do |
|------|--------------|
| Arrow keys | Select the neighbouring element in that direction; hold `S` to add it to the selection. |
| `Ctrl+Shift+Arrow` | Open the Quick Linker menus for the selected element on that side. |
| `Insert` | Open the Toolbox shortcut menu at the pointer. |
| `Escape` | Clear the selection, or stop the armed Toolbox tool. |
| `Shift` while dragging | Keep a move on one axis; while drawing a connector, insert bend points. |

## All commands

The tables are generated from the application's command registry and keymaps.

<!-- command reference: generated, do not edit -->

### File

| Command | Modern | EA |
|---------|--------|----|
| New Project | `Ctrl+N` | `Ctrl+N` |
| Open Project | `Ctrl+O` | `Ctrl+O` |
| Open Project Read Only |  |  |
| Close Project |  |  |

### Diagram

| Command | Modern | EA |
|---------|--------|----|
| New Diagram |  | `Ctrl+Insert` |
| Bring Forward |  |  |
| Send Backward |  |  |
| Bring to Top |  |  |
| Send to Bottom |  |  |
| Align Left | `Ctrl+Alt+Left` (diagram) | `Ctrl+Alt+Left` (diagram) |
| Align Right | `Ctrl+Alt+Right` (diagram) | `Ctrl+Alt+Right` (diagram) |
| Align Top | `Ctrl+Alt+Up` (diagram) | `Ctrl+Alt+Up` (diagram) |
| Align Bottom | `Ctrl+Alt+Down` (diagram) | `Ctrl+Alt+Down` (diagram) |
| Align Centers Vertically |  |  |
| Align Centers Horizontally |  |  |
| Same Width |  |  |
| Same Height |  |  |
| Same Height and Width |  |  |
| Line Style: Direct |  | `Ctrl+Shift+D` (diagram) |
| Line Style: Auto Routing |  | `Ctrl+Shift+A` (diagram) |
| Line Style: Custom Line |  | `Ctrl+Shift+C` (diagram) |
| Line Style: Tree Style Vertical |  |  |
| Line Style: Tree Style Horizontal |  |  |
| Line Style: Lateral Vertical |  |  |
| Line Style: Lateral Horizontal |  |  |
| Line Style: Orthogonal Square |  |  |
| Line Style: Orthogonal Rounded |  |  |
| Autosize | `Alt+Z` (diagram) | `Alt+Z` (diagram) |
| Space Evenly Horizontally |  |  |
| Space Evenly Vertically |  |  |
| Layout Diagram |  |  |
| Layout Selected Elements |  |  |
| Reverse Direction |  |  |
| Snap to Grid |  |  |
| Zoom In | `Ctrl+=`, `Ctrl+Num+` (diagram) |  |
| Pan & Zoom Window | `Ctrl+K Ctrl+P` |  |
| Zoom Out | `Ctrl+-`, `Ctrl+Num-` (diagram) |  |
| Zoom to 100% | `Ctrl+0` (diagram) |  |
| Fit to View | `Ctrl+Alt+0` (diagram) |  |
| Zoom to 50% |  |  |
| Zoom to 60% |  |  |
| Zoom to 75% |  |  |
| Zoom to 80% |  |  |
| Zoom to 150% |  |  |
| Zoom to 200% |  |  |

### Edit

| Command | Modern | EA |
|---------|--------|----|
| Undo | `Ctrl+Z` | `Ctrl+Z` |
| Redo | `Ctrl+Y`, `Ctrl+Shift+Z` | `Ctrl+Y` |
| Rename | `F2` (diagram) | `F2` (diagram) |
| Delete from Diagram | `Delete` (diagram) | `Delete`, `Ctrl+D` (diagram) |
| Delete from Model | `Ctrl+Delete` (diagram) | `Ctrl+Delete` (diagram) |
| Copy | `Ctrl+C` (diagram) | `Ctrl+C` (diagram) |
| Cut | `Ctrl+X` (diagram) | `Ctrl+X` (diagram) |
| Paste | `Ctrl+V`, `Shift+Insert` (diagram) | `Ctrl+V`, `Shift+Insert` (diagram) |
| Paste as New | `Ctrl+Shift+V` (diagram) | `Ctrl+Shift+V` (diagram) |
| Duplicate | `Ctrl+D` (diagram) |  |
| Find in Diagram | `Ctrl+F` (diagram) |  |
| Find in Model | `Ctrl+Shift+F` |  |
| Select All | `Ctrl+A` (diagram) | `Ctrl+A` (diagram) |
| Find in Browser | `Alt+G` (diagram) | `Alt+G` (diagram) |

### View

| Command | Modern | EA |
|---------|--------|----|
| Show All Commands | `Ctrl+Shift+P`, `F1` | `Ctrl+Shift+Q` |
| New Window | `Ctrl+Shift+N` |  |
| Show Browser | `Ctrl+Shift+E` | `Ctrl+1` |
| Show Toolbox | `Ctrl+Alt+T` | `Ctrl+Shift+3` |
| Show Agents |  |  |
| Show Inspector |  | `Ctrl+2`, `Ctrl+Enter` |
| Toggle Side Panel | `Ctrl+B` |  |
| Toggle Inspector | `Ctrl+Alt+B` |  |
| Toggle Zen Mode | `Ctrl+K Z` | `Ctrl+Shift+0` |
| Reset Layout |  |  |
| Focus Next Region | `F6` |  |
| Focus Previous Region | `Shift+F6` |  |
| Close Tab | `Ctrl+W`, `Ctrl+F4` | `Ctrl+F4` |
| Next Tab | `Ctrl+PageDown` |  |
| Previous Tab | `Ctrl+PageUp` |  |

### Preferences

| Command | Modern | EA |
|---------|--------|----|
| Follow System Theme |  |  |
| Light Theme |  |  |
| Dark Theme |  |  |
| Toggle Light and Dark Theme | `Ctrl+K Ctrl+T` |  |
| Modern Keymap |  |  |
| EA Keymap |  |  |
| Check for Updates at Start |  |  |

### Help

| Command | Modern | EA |
|---------|--------|----|
| Keyboard Shortcuts Reference | `Ctrl+K Ctrl+S` |  |
| Check for Updates |  |  |
| About Open Architect |  |  |
<!-- end of command reference -->
