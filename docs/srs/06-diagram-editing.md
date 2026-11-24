# 06 Diagram creation, editing and layout (DGM)

Area code: `DGM`

Baseline: Sparx Systems Enterprise Architect User Guide, version 17.2 (User Guide Series PDF edition dated 2026-05-28, the latest public release found). The HTML edition of the guide at https://sparxsystems.com/enterprise_architect_user_guide/ refused automated retrieval (HTTP 403), so the requirements were written against the PDF edition of the same 17.2 guide, chiefly the "Modeling Fundamentals", "User Interface" (The Application Desktop) and "Keyboard Shortcuts" books.

Scope: everything a user does on and with a diagram independent of the modeling language: diagram lifecycle and properties, the Diagram View, alternative views, the Toolbox, element creation and placement, selection and arrangement, per-diagram appearance overrides, connector editing on a diagram, in-place feature editing, automatic layout, diagram output, and diagram-level change tracking and collaboration hooks. The catalogue of element and connector types, exact rendering values, element and connector property dialogs, reporting, simulation, the Kanban feature set and project management views belong to other chapters; this chapter only specifies the hooks to them.

Conventions used in this chapter:

- "Diagram View" is the central work area that shows an open diagram.
- "Local appearance" means appearance stored for one element on one diagram; "Default Appearance" means appearance stored on the element and used on every diagram.
- Keyboard shortcuts are the EA 17.2 defaults. Open Architect shall make every listed shortcut rebindable (see section 72) but shall ship with these defaults.

Public sources used (each section's `Sources:` line gives the document URL followed by the topic titles consulted):

- https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf
- https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf
- https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf
- https://sparxsystems.com/enterprise_architect_user_guide/17.2/quick_keys.html

## 1. Creating a diagram

A diagram is created under a Package or under an element through a creation dialog that filters the available diagram types by Perspective. The diagram type selects the default Toolbox pages and decides where in the Browser the diagram may live.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-001 | The system shall create a new diagram as a child of the Package or element selected in the Browser. | Select a Package, create a diagram; it appears under that Package. Repeat with an element; it appears under that element. | P1 |
| FR-DGM-002 | The system shall offer diagram creation from the Browser header bar button, from the Package context menu option "New Diagram", from the element context menu option "Add > New Diagram", and from the Insert key menu in the Browser. | Invoke each of the four entry points; each opens the diagram creation dialog. | P1 |
| FR-DGM-003 | The system shall bind Ctrl+Insert to "add a new diagram to the selected Package". | Select a Package, press Ctrl+Insert; the diagram creation dialog opens. | P1 |
| FR-DGM-004 | The diagram creation dialog shall contain a Package field defaulting to the selected Package (or, when the parent is an element, to the Package that owns the element) and a browse button to choose another Package. | Open the dialog from an element; the Package field shows the owning Package and the browse button is disabled; a Parent field shows the element name. | P1 |
| FR-DGM-005 | When the diagram is being created under an element, the dialog shall disable the Package browse button and show the parent element in a read-only Parent field. | Open the dialog from an element; confirm browse is disabled and Parent shows the element. | P1 |
| FR-DGM-006 | The diagram name field shall default to the name of the selected Package or element and shall be editable. | Open the dialog on Package "Orders"; name field reads "Orders"; type a new name and create; the diagram carries the new name. | P1 |
| FR-DGM-007 | The dialog shall provide a Perspective selector that defaults to the currently active global Perspective, offers every Perspective Group and Perspective, offers an "All" choice that lists diagram types of every Perspective, and offers an "Active" choice that resets to the global Perspective. | Change the selector to another Perspective; the type list changes; choose "All"; every diagram type is listed; choose "Active"; the list returns to the global Perspective. | P1 |
| FR-DGM-008 | Changing the Perspective inside the diagram creation dialog shall not change the global Perspective. | Change Perspective in the dialog, close it; the global Perspective indicator is unchanged. | P1 |
| FR-DGM-009 | The dialog shall list diagram groups for the chosen Perspective and, for the selected group, the diagram types and, where defined, the diagram Views (refinements of a type that restrict the Toolbox). | Select the UML Structural group; Class diagram and its Views (for example Simple, Structural Complete, Domain Modeling, Hierarchy, Metamodel) are listed. | P1 |
| FR-DGM-010 | The dialog shall show a description of the currently selected diagram type. | Select a type; a description text area updates. | P1 |
| FR-DGM-011 | The "Create Diagram" action shall create the diagram, open it in the Diagram View and show the Toolbox pages for its type and View. | Create a Use Case diagram; it opens and the Toolbox shows Use Case pages. | P1 |
| FR-DGM-012 | When a Templates Package is configured and contains a diagram of the same type, the new diagram shall copy the display options of that template diagram. | Configure a Templates Package with a Class diagram with "Show Namespace" on; create a Class diagram; "Show Namespace" is on. | P2 |
| FR-DGM-013 | The system shall restrict which diagram types may be owned by an element according to the diagram type (for example a Sequence diagram may be owned by a Use Case). | Attempt to move a diagram type that is not allowed under an element; the move is refused with a message. | P2 |
| FR-DGM-014 | When user security is enabled, the system shall require the "Manage Diagrams" permission to create, copy or delete diagrams. | Log in as a user without the permission; create, copy and delete are refused. | P5 |
| FR-DGM-015 | Dropping a Package from the Toolbox onto a diagram shall create a new Package in the model and a default child diagram of the same type as the current diagram. | Drop a Package icon on a Class diagram; a Package and a Class diagram inside it are created. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Add New Diagrams", "Model Diagrams", "Set Up Templates Package", "Diagram Toolbox"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Keyboard Shortcuts".

## 2. Opening diagrams and the Diagram View

The Diagram View hosts one visible diagram at a time, with a caption bar, the docked Toolbox, an optional fixed Diagram toolbar and an optional inline specification panel.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-016 | The system shall open a diagram when the user double-clicks its Browser node or selects the node and presses Enter. | Double-click a diagram node; it opens. Select another and press Enter; it opens. | P1 |
| FR-DGM-017 | The Diagram View shall show a caption bar containing: a toggle to show or hide the docked Toolbox, an icon and label for the diagram type, the diagram name, a toggle for the inline specification panel, a drop-down list of open diagrams and views, and a close button. | Open a diagram; verify each caption bar control is present and functional. | P1 |
| FR-DGM-018 | The caption bar drop-down shall list all open diagrams and views and shall also offer: redisplay of the hidden Start Page, the Model Builder, and (when defined) the Model Default diagram, Model Default Kanban chart, User Default diagram and User Default Kanban chart. | Open three diagrams and define a Model Default diagram; the drop-down lists all and switches correctly. | P1 |
| FR-DGM-019 | When the Toolbox is hidden via the caption bar toggle and then shown again, it shall be re-docked at the left of the Diagram View. | Float the Toolbox, hide it, show it again; it is docked on the left. | P1 |
| FR-DGM-020 | The system shall provide an optional fixed Diagram toolbar at the top of every diagram, controlled by a "Show Diagram Toolbar" preference. | Toggle the preference; the toolbar appears and disappears. | P1 |
| FR-DGM-021 | The Diagram View shall draw printable page boundaries as pale broken lines, unless page borders are hidden for the diagram or for all diagrams. | Open a diagram larger than one page; boundary lines are drawn; hide page borders; they disappear. | P1 |
| FR-DGM-022 | Diagram tabs shall show the view name and icon, render the active tab name in bold, and append an asterisk to the name of a diagram that has unsaved changes. | Move an element; the tab shows "*"; save; the asterisk disappears. | P1 |
| FR-DGM-023 | Diagram tabs shall be reorderable by drag, except that the Start Page tab always stays leftmost. | Drag tabs to reorder; try to move a tab left of the Start Page; it is not allowed. | P1 |
| FR-DGM-024 | The tab context menu shall offer: Save Changes to "<tab>", Save All, Reload "<tab>" (revert unsaved changes and refresh from the repository), Float, Close "<tab>", Close All, Close All Except "<tab>", Close All "<view type>", and, for the Start Page only, Hide. | Right-click a diagram tab; all options are present; Reload discards an unsaved move. | P1 |
| FR-DGM-025 | Closing a diagram that has unsaved changes shall prompt to save, unless Auto Save is enabled. | Move an element, close the tab; a save prompt appears. | P1 |
| FR-DGM-026 | A middle mouse click on a tab shall close that tab. | Middle-click a tab; it closes (with save prompt if dirty). | P1 |
| FR-DGM-027 | The system shall support a preference to place the main view tabs at the bottom of the Diagram View. | Enable the preference; tabs render at the bottom. | P1 |
| FR-DGM-028 | The system shall allow a diagram tab to be floated into a separate window, by the Float option or by dragging the tab off the tab row, and docked back by the floating window caption option "Tabbed Document". | Float a diagram; it becomes a window; choose "Tabbed Document"; it returns to the tab row. | P1 |
| FR-DGM-029 | The system shall support a preference "Open Diagrams in Single Window" under which only one diagram is open at a time and Backspace on the diagram tab steps back through previously opened diagrams. | Enable the preference, open diagrams A then B, press Backspace on the tab; A reopens. | P2 |
| FR-DGM-030 | Holding Ctrl and pressing Tab shall show the View Tab Switcher listing open views in most-recently-activated order, with a thumbnail preview and description of the highlighted view; Tab and Shift+Tab or arrow keys move the highlight; releasing Ctrl or pressing Enter activates the highlighted view. | Open four diagrams, press Ctrl+Tab repeatedly; preview updates; release Ctrl; the chosen diagram is active. | P1 |
| FR-DGM-031 | Alt+Left and Alt+Right shall step to the previous and next open diagram or view, including non-diagram views such as model search results and the Start Page. | Open three views, press Alt+Left twice; the first view is active. | P1 |
| FR-DGM-032 | Ctrl+Shift+` shall return keyboard focus to the active central view from any docked window. | Focus the Notes window, press Ctrl+Shift+`; the diagram has focus. | P1 |
| FR-DGM-033 | Ctrl+3 shall move focus to the Diagram View from a docked window. [unverified] | Focus the Browser, press Ctrl+3; the diagram has focus. | P1 |
| FR-DGM-034 | The Status bar shall show for the current diagram its type and name, creation and modification date and time, current zoom percentage and normal page size; for a selected element its name and the coordinates of its top-left corner plus width and height. | Select an element; the Status bar shows name, position and size; resize it; the values update. | P1 |
| FR-DGM-035 | When a diagram is open, hovering over an element or the diagram background shall show a tooltip whose content is configured in preferences, provided the diagram-level "Info Tip (Global)" option is on. | Turn on Info Tip and select Notes in the tooltip preferences; hover an element; its notes appear, truncated to the configured maximum characters. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram View", "Diagram Tabs", "Switch Between Views", "View Previous and Next Diagram"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Status Bar", "Diagram Options", "Properties Window - Diagram"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 3. Saving, autosave, reload and multi-user refresh

Diagram edits are held as unsaved changes until saved, unless autosave is enabled. Several mechanisms refresh a diagram that another user has changed.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-036 | Ctrl+S shall save the changes to the active diagram. | Move an element, press Ctrl+S; reopen the model; the move persists. | P1 |
| FR-DGM-037 | The system shall provide a Save command on the Layout ribbon Diagram panel equivalent and a "Save Current Changes" diagram context menu option. | Use each; the dirty flag clears. | P1 |
| FR-DGM-038 | The system shall provide an "Auto Save Changes" preference; when on, diagram changes are written without prompts; when off, the user is prompted on close of a dirty diagram. | Toggle the preference and close a dirty diagram in each mode; observe no prompt and a prompt respectively. | P1 |
| FR-DGM-039 | The system shall provide an "Auto-resize marks diagram dirty" preference; when on, automatic resizing of elements counts as an unsaved change; when off, it is saved automatically. | Toggle; trigger an autosize by editing a long name; observe the tab asterisk only when on. | P2 |
| FR-DGM-040 | Changes in zoom level and other diagram toolbar actions that alter content or appearance shall be treated as diagram changes. | Zoom in via the toolbar; the tab shows an asterisk. | P1 |
| FR-DGM-041 | Reload of a diagram shall discard unsaved changes and re-read the diagram from the repository, showing other users' saved changes. | Change a diagram in a second session and save; Reload in the first; changes appear. | P1 |
| FR-DGM-042 | The system shall provide an "Auto Reload Changed Diagrams" preference: when on, an open diagram updated by another user within the last 60 seconds is refreshed: a non-visible tab refreshes when shown, a visible diagram without unsaved changes refreshes immediately, and a diagram with unsaved local changes is not reloaded but on save the user chooses between overwriting the other user's changes and reloading. | Two sessions: save a change in session B; observe each case in session A. | P4 |
| FR-DGM-043 | The system shall provide a per-diagram Auto Refresh mode with intervals of 7, 15, 30 and 60 seconds and a Disabled default; while enabled the diagram cannot be edited, the repository is polled and the diagram is reloaded on change, and a clock icon is shown on the diagram. | Enable 7 s refresh in session A; save a change in session B; A updates within about 7 s; editing in A is blocked. | P4 |
| FR-DGM-044 | Auto Refresh shall offer "Pause & Edit", which suspends polling and allows edits (showing a pause icon), and "Resume", which saves outstanding changes and resumes polling; selecting Disabled shall also save pending changes. | Pause, move an element, Resume; the change is saved and polling continues. | P4 |
| FR-DGM-045 | Auto Refresh shall be reachable from the Layout ribbon Auto Refresh panel equivalent and from the diagram context menu "Collaborate > Auto Refresh". | Use both entry points. | P4 |
| FR-DGM-046 | A diagram configured to open as a default view (List, Gantt or Specification) shall open in that view instead of the graphical view. | Set "Always Open as Element List"; open the diagram; the Diagram List shows. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Tabs", "Auto Refresh"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Options", "Diagram Behavior Options", "Object Display Options", "Diagram Toolbar", "Auto Refresh Panel"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 4. Undo and redo

Diagram edits are reversible through a multi-level undo stack for unsaved changes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-047 | Ctrl+Z shall undo the most recent unsaved diagram change; Ctrl+Y shall redo the most recently undone change. | Move an element, Ctrl+Z restores it, Ctrl+Y moves it again. | P1 |
| FR-DGM-048 | Undo shall cover at least element moves, element resizes, removal of elements from the diagram, connector deletions, appearance changes and automatic layouts, with no practical limit on the number of consecutive unsaved steps. | Perform 50 moves; undo all 50; the diagram returns to its opened state. | P1 |
| FR-DGM-049 | Undo and Redo shall also be offered as commands (Layout ribbon Diagram panel equivalent and Default Tools toolbar equivalent). | Use each command. | P1 |
| FR-DGM-050 | Ctrl+Z shall also reverse an automatic layout that has not been saved. | Apply Digraph layout, press Ctrl+Z; positions are restored. | P1 |
| FR-DGM-051 | Deleting a diagram from the model shall not be undoable, and the confirmation prompt shall state that. | Delete a diagram; Ctrl+Z does not restore it. | P1 |
| FR-DGM-052 | Open Architect may extend undo to element additions and connector moves, which EA does not undo; if it does so, the extension shall not alter the model state reached by any EA-supported sequence. | Add an element and undo; if supported, the element and its model record are removed. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Undo Last Action", "Redo Last Action", "Lay Out a Diagram Automatically", "Delete Diagrams"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Panel".

## 5. Copying, moving, deleting and retyping diagrams

Diagrams can be duplicated in three modes, moved between owners, deleted, retyped and flagged as user or model defaults.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-053 | The Browser diagram context menu "Copy/Paste" shall offer Cut, Copy Diagram, Copy Documentation Bookmark, Copy Node Path to Clipboard and Copy Node GUID to Clipboard. | Right-click a diagram; all items exist; Copy Node GUID places the GUID on the clipboard. | P1 |
| FR-DGM-054 | Pasting a copied diagram under a Package or element (context menu "Copy/Paste > Paste Diagram" or Ctrl+V with the target selected) shall open a dialog with a Name field and a copy type of Shallow, Deep or Smart. | Copy a diagram, select a Package, press Ctrl+V; the dialog shows the three options. | P1 |
| FR-DGM-055 | A Shallow copy shall create a new diagram whose elements are links to the original elements, except Text, Note, Hyperlink, Lifeline and Object elements and embedded elements on Objects, which are duplicated. | Shallow-copy a diagram with a Class and a Note; the Class is the same model element; the Note is a new element. | P1 |
| FR-DGM-056 | A Deep copy shall create new copies of every element on the diagram except Packages, which are linked. | Deep-copy; renaming an original Class does not rename the copy; Packages remain shared. | P1 |
| FR-DGM-057 | A Smart copy shall create new copies of the elements that have the same parent as the diagram and links for all other elements. | Smart-copy a diagram showing local and external elements; locals are copied, externals are linked. | P1 |
| FR-DGM-058 | In every copy mode the new diagram shall reproduce the layout of the original and copy the connectors between diagram elements where applicable, with element positions and sizes independent of the original afterwards. | Copy, then move an element on the copy; the original is unaffected. | P1 |
| FR-DGM-059 | Cutting a diagram shall leave it in place until it is pasted under another Package or element. | Cut a diagram; it stays visible; paste under another Package; it moves. | P1 |
| FR-DGM-060 | Dragging a diagram node to another Package or element in the Browser shall move the diagram there without moving its elements, except diagram-local elements (such as Decision, Initial and Final nodes) which move with it. | Move an Activity diagram with an Initial node; the Initial node moves; Actions stay. | P1 |
| FR-DGM-061 | Deleting a diagram (Browser context menu "Delete '<name>'" or Ctrl+Del with the diagram selected) shall ask for confirmation and shall not delete the elements and relationships shown on it. | Delete a diagram; confirm; its elements remain in the Browser. | P1 |
| FR-DGM-062 | The Browser shall allow multiple diagrams to be selected with Ctrl or Shift and deleted together via "Delete selected items". | Select three diagrams, delete; all three are removed after one confirmation. | P1 |
| FR-DGM-063 | The system shall provide "Change Type" for a diagram with a dialog listing Perspective groups, Perspectives and diagram types, and shall apply template display options for the new type if a template diagram exists. | Change a Class diagram to a Data Modeling diagram; the type icon changes. | P2 |
| FR-DGM-064 | Change Type shall refuse incompatible conversions, such as Class to Sequence, while allowing the same kind of diagram to move between technologies. | Try Class to Sequence; the option is not offered or is refused. | P2 |
| FR-DGM-065 | The system shall let the user set the current diagram, or a browsed diagram, as the User Default diagram and as the Model Default diagram, clear either default, and reopen either default on demand; a User Default overrides a Model Default at model open. | Set both defaults; reopen the model; the User Default opens. Clear it; the Model Default opens. | P4 |
| FR-DGM-066 | The Browser diagram context menu shall offer "Show Diagram Versions", listing clone information recorded when a diagram was cloned. | Clone a diagram as a new version; the dialog lists the relationship. | P4 |
| FR-DGM-067 | The Browser diagram context menu shall offer printing of one or more selected diagrams (Ctrl+P). | Select two diagrams, Print Diagram(s); both print. | P3 |
| FR-DGM-068 | Before moving a diagram that shows a diagram frame representing its owner, the system shall allow the frame to be hidden via "Hide Diagram Frame" in the diagram context menu. | Hide the frame on a SysML diagram; move the diagram; no stale frame remains. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Copy (Duplicate) or Move Diagram", "Delete Diagrams", "Change Diagram Type", "User and Model Default Diagrams", "Move Elements Between Packages", "The Context Menu"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Menu - Browser Window", "Diagram Copy/Paste Menu".

## 6. Diagram locking

Without user security a diagram can be locked against accidental edits; with security the lock dialog and element locks apply. Lock state of elements is visible on diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-069 | When user security is not enabled, the diagram context menu shall offer "Lock Diagram", which toggles a lock preventing moving, resizing or editing objects on that diagram. | Lock a diagram; attempt to drag an element; it does not move. Select Lock Diagram again; editing works. | P1 |
| FR-DGM-070 | Selecting an object on a locked diagram shall draw its outline in red. | Lock the diagram, click an element; the outline is red. | P1 |
| FR-DGM-071 | Elements on a locked diagram shall be treated as unselectable for editing but shall still respond to double-click (for example opening Properties or child diagrams). | Double-click an element on a locked diagram; its dialog opens. | P1 |
| FR-DGM-072 | When user security is enabled, the Browser diagram context menu "Lock Diagram" shall open a dialog to set, change and release an editing lock on the diagram, and Ctrl+Shift+L shall open the lock dialog for the selected Package, diagram or element. | With security on, lock a diagram as user A; user B cannot edit it. | P5 |
| FR-DGM-073 | The diagram option "Display Element Lock Status" shall draw an indicator outside the top-left corner of each locked element: red when fully locked or locked by another user, blue when locked by the current user or a member of the same group, none when unlocked. | Lock elements as two users; verify the colors. | P5 |
| FR-DGM-074 | When security is enabled, updating or deleting items on a diagram shall require "Update Element", and changing diagram properties or page setup shall require "Update Diagrams". | Remove permissions; the corresponding edits are refused. | P5 |
| FR-DGM-075 | Locked diagrams shall display in Presentation Mode (solid highlight border, no tracking handles). | Lock a diagram, select an element; no handles are drawn. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Lock Diagram", "Diagram Properties - Detail", "The Context Buttons", "Working In Diagrams"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Menu - Browser Window", "Diagram Behavior Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 7. Diagram Properties dialog: General tab

The diagram Properties dialog holds diagram metadata and display options across the General, Diagram, Elements, Features, Connectors and Theme tabs.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-076 | The diagram Properties dialog shall open on double-click of the diagram background, on the diagram background context menu "Properties", on the Browser diagram context menu "Properties", and from a ribbon-equivalent command for the open diagram. | Use all four entry points. | P1 |
| FR-DGM-077 | The General tab shall contain: Name, Author (editable with a drop-down of model authors), View (diagram specialization, changeable within the type), Version (default 1.0), Filter to Version, Set new elements to Version, Stereotype (typed or chosen from stereotypes whose base class is Diagram), Created (editable date), Modified (read-only date and time), GUID (read-only), Notes (formatted text with a Notes toolbar), OK, Cancel and Help. | Open the tab; verify every field and its editability. | P1 |
| FR-DGM-078 | Name shall default to the parent Package name at creation, and Author to the creating user. | Create a diagram; inspect the defaults. | P1 |
| FR-DGM-079 | Changing the View shall change the Toolbox pages offered for the diagram. | Change a Class diagram View from Simple to Domain Modeling; the Toolbox changes. | P2 |
| FR-DGM-080 | "Filter to Version" shall mute every element whose version differs from the diagram version once OK is pressed. | Set diagram version 2.0 with one element at 2.0 and one at 1.0; enable; the 1.0 element is muted. | P4 |
| FR-DGM-081 | "Set new elements to Version" shall assign the diagram version to elements created on the diagram from the Toolbox or the New Element dialog, but not to elements dropped from the Browser. | Enable, create one element from the Toolbox and drop one from the Browser; only the first has the diagram version. | P4 |
| FR-DGM-082 | The "Created" date shall be editable only when the "Allow change of Created Date" preference is on. | Toggle the preference; the field enables and disables. | P2 |
| FR-DGM-083 | Cancel shall discard every change made in any tab of the dialog. | Change values on three tabs, Cancel; nothing changes. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties", "Diagram Properties - General"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Options".

## 8. Diagram Properties dialog: Diagram tab

The Diagram tab holds display, page, print, document generation, zoom, docking and layout settings for one diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-084 | The Diagram tab shall offer "Use Alias if Available", showing an element's alias in place of its name wherever an alias exists. | Give an element an alias and enable; the alias is shown. | P1 |
| FR-DGM-085 | The Diagram tab shall offer "Show Additional Parents", showing on Classes and Interfaces the names of parent elements not on the diagram. | Enable on a diagram where a parent is absent; the parent name appears at the top right of the child. | P2 |
| FR-DGM-086 | The Diagram tab shall offer "Hide Page Border (All Diagrams)" and "Hide Page Border (Current Diagram)", the latter disabled while the former is selected. | Toggle both; observe the borders and the enabling rule. | P1 |
| FR-DGM-087 | The Diagram tab shall offer "Show Diagram Details", which draws a fixed, non-movable details note at the top-left of the diagram showing diagram name, parent Package, version and author. | Enable; the note appears at the top left and cannot be moved. | P1 |
| FR-DGM-088 | The Diagram tab shall offer "Show Sequence Notes" on Sequence diagrams, listing the internal Notes of each Message down the left edge, numbered like the Message. | Enable on a Sequence diagram with message notes; numbered notes appear at left. | P2 |
| FR-DGM-089 | The Diagram tab shall offer "Disable fully scoped object names", which turns off "Show Namespace" and hides "Namespace::Name" in names without hiding "(from Namespace)" labels; its effect is suppressed while "Fully Qualified Namespace" is on. | Enable; Class names lose their "Pkg::" prefix. | P2 |
| FR-DGM-090 | The Diagram tab shall offer "Display Element Lock Status" (see section 6). | Toggle; lock indicators appear and disappear. | P5 |
| FR-DGM-091 | The Diagram tab shall offer "Show Namespace": for Class, Interface, Enumeration, Component, Node and Artifact elements the namespace becomes part of the name ("Namespace::Name"); for other element types a "(from Namespace)" label appears beneath the element. | Enable; verify both renderings. | P1 |
| FR-DGM-092 | The Diagram tab shall offer "Fully Qualified Namespace", enabled only when "Show Namespace" is on, showing the full namespace path in the "(from ...)" label. | Enable both on a nested Package; the label shows the full path. | P2 |
| FR-DGM-093 | The Diagram tab shall offer the mutually exclusive defaults "Always Open as Element List", "Always Open as Gantt" and "Always Open as Specification". | Set each in turn and reopen the diagram. | P3 |
| FR-DGM-094 | The Diagram tab shall offer a Page Setup panel with page scaling options (see section 67) and an Advanced button that opens the Print Advanced dialog, plus a "Print Page Header and Page Footer" option that adds generated headers and footers (creator, modification date) to printouts. | Enable headers and footers; print preview shows them. | P3 |
| FR-DGM-095 | The Diagram tab shall offer a per-diagram Background Tile chooser with a Clear button. | Choose a tile; the diagram background tiles; Clear removes it. | P2 |
| FR-DGM-096 | The Diagram tab shall offer document generation options: "Exclude image from Documentation", "Add each contained element in Documentation", "Divide Diagram into Multiple Pages" (effective only when scaled printing is None) and "Rotate Images" (90 degrees, bitmap images only). | Set each and generate a document; observe the effect. | P3 |
| FR-DGM-097 | The Diagram tab shall offer a Default Zoom slider with a "Set as Default" action that stores the current zoom as the diagram's opening zoom, overriding the user's global zoom; it is enabled only when the diagram is open and editable. | Zoom to 75%, Set as Default, close and reopen; it opens at 75%. | P1 |
| FR-DGM-098 | The Diagram tab shall offer "Make all elements dockable" (see section 37). | Enable; elements snap together edge to edge. | P2 |
| FR-DGM-099 | The Diagram tab shall offer a "Set Layout Style" button that opens the classic Diagram Layout options (see section 65). | Click it; the layout options dialog opens. | P1 |
| FR-DGM-100 | The diagram Properties dialog Diagram tab shall offer "Show Page Border" with page size defined through Page Setup, and the page grid shall resize when page size, orientation or margins change. | Change paper to A3 landscape; page boundaries move. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Detail", "Set Up Diagram Page", "Scale Image to Page Size".

## 9. Diagram Properties dialog: Elements tab

The Elements tab controls element-level display options and compartment visibility for all elements on the diagram, and the diagram coding language.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-101 | The Elements tab shall offer "Use Stereotype Icons": for whole-shape elements (such as analysis stereotypes) draw the alternative shape; for elements with a corner icon, show the stereotype icon instead of text when stereotypes are shown. | Toggle on a diagram with a Boundary-stereotyped Class; shape changes. | P2 |
| FR-DGM-102 | The Elements tab shall offer "Show Element Stereotypes", showing stereotype and keyword text on elements (or indicating the stereotype for corner-icon elements). | Toggle; stereotype text appears and disappears. | P1 |
| FR-DGM-103 | The Elements tab shall offer "Show Port Classifiers", "Show Property Type" (Port and Part types), "Show Data Model Owner" (Table owner from the Owner or Owner To tag), "Show Element Property String" (for example {leaf}), and "Group Tags by Stereotype". | Toggle each and observe the rendering. | P2 |
| FR-DGM-104 | The Elements tab shall offer "Hand Drawn", "Whiteboard Mode" and "Custom Draw" (see section 14). | Toggle each. | P2 |
| FR-DGM-105 | The Elements tab shall offer "Show Shape Scripts" (default on); when off, elements and connectors render in their native shapes. | Turn off on a diagram with Shape Script elements; native shapes render. | P2 |
| FR-DGM-106 | The Elements tab shall offer "Show Compartments" checkboxes for: Attributes, Inherited attributes, Operations, Inherited operations, Requirements, Inherited requirements, Testing, Discussions, Resources, Notes, Tags, Inherited tags, Fully Qualified tags, Receptions, Constraints, Inherited constraints, Maintenance, Reviews, Project and Package contents, plus one checkbox per custom compartment in use (default on). | Toggle each; the compartment shows or hides on rectangle-notation elements. | P1 |
| FR-DGM-107 | Element-level compartment visibility settings shall take precedence over the diagram-level Elements tab settings. | Hide Operations on the diagram, show them on one element; that element shows Operations. | P1 |
| FR-DGM-108 | The Elements tab shall offer a Language selector whose value becomes the code language of elements created on the diagram, with "<none>" meaning the model default. | Set Java; create a Class; its language is Java. | P3 |
| FR-DGM-109 | The Elements tab shall offer "Support Collaboration" with values None, With Alias, With Locking User and With Both, flagging elements with monitored Discussions and Actor elements matching chat posters. | Set With Alias; post a chat from a user whose ID is an Actor alias; the Actor shows the notification icon. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Elements", "Show or Hide Package Contents", "Compartments".

## 10. Diagram Properties dialog: Features tab

The Features tab controls how attributes and operations display on every element of the diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-110 | The Features tab shall offer "Show Qualifiers and Visibility Indicators", covering qualifiers such as "/" (derived) and "PK" and visibility markers +, -, # and ~. | Toggle; markers appear and disappear. | P1 |
| FR-DGM-111 | The Features tab shall offer "Show Stereotypes" (feature stereotypes), "Show Operation Return Type", "Show Property String" (for example {readOnly}) and "Suppress Brackets for Operations Without Parameters" ("Opn" instead of "Opn()"). | Toggle each and verify the text of features. | P1 |
| FR-DGM-112 | The Features tab shall offer "Always Show Linked Features", forcing features linked by connectors to show regardless of other hiding options. | Hide private attributes, link a connector to a private attribute, enable; that attribute shows. | P2 |
| FR-DGM-113 | The Features tab shall offer "Visible Class Members" checkboxes by scope (Public, Protected, Private, Package) and for property methods. | Clear Private; private features disappear on all elements. | P1 |
| FR-DGM-114 | The Features tab shall offer "Show Attribute Detail" with values "Name and Type" and "Name Only". | Select Name Only; attribute types are hidden. | P1 |
| FR-DGM-115 | The Features tab shall offer "Show Parameter Detail" with values None, Type Only, Full Details and Name Only. | Select each; operation signatures change accordingly. | P1 |
| FR-DGM-116 | The Features tab shall offer three "Suppress Compartment Items" fields (Attributes, Operations, Tag Names) accepting comma- or newline-separated names to hide in those compartments on every element. | Enter "id, version" under Attributes; those attributes disappear on all elements. | P2 |
| FR-DGM-117 | New diagrams shall default the visible scopes to the "Show Public/Protected/Private Features" user preferences. | Clear "Show Private Features" in preferences; create a diagram; private features are hidden. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Features"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Options".

## 11. Diagram Properties dialog: Connectors tab

The Connectors tab controls connector visibility and notation for the whole diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-118 | The Connectors tab shall offer "Show Relationships" (default on); clearing it hides every connector on the diagram. | Clear; all connectors disappear; set; they return. | P1 |
| FR-DGM-119 | The Connectors tab shall offer "Freeze Visible" (see section 52). | Enable, add a relationship between two shown elements on another diagram, reload; it does not appear. | P2 |
| FR-DGM-120 | The Connectors tab shall offer "Show Collaboration Numbers" for Communication diagram message group numbering. | Toggle on a Communication diagram. | P2 |
| FR-DGM-121 | The Connectors tab shall offer "Show Non-Navigable Ends", drawing a cross on each non-navigable Association end. | Mark an end non-navigable, enable; a cross appears. | P1 |
| FR-DGM-122 | The Connectors tab shall offer "Show Connector Property String", "Suppress All Connector Labels" and "Show Stereotype Labels". | Toggle each and verify labels. | P1 |
| FR-DGM-123 | The Connectors tab shall offer "Connector Notation" with values UML 2.1 (default), Information Engineering and IDEF1X; Information Engineering shall be blocked on ArchiMate diagrams. | Switch a data model diagram to IE; crow's foot ends render. Try on ArchiMate; the option is unavailable. | P2 |
| FR-DGM-124 | The docked Properties window for a diagram shall additionally offer "Show Feature Linker" in its Connectors section (see section 54). | Enable; selecting an attribute shows the feature link icon. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Connectors", "Feature Quick Linker"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Properties Window - Diagram".

## 12. Diagram Properties dialog: Theme tab

Themes bundle font, color, line, gradient, background and shadow settings. The Theme tab overrides the global theme per diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-125 | The Theme tab shall offer a Theme selector defaulting to "Use global theme", listing built-in and user-defined themes. | Pick a built-in theme; the diagram changes appearance. | P2 |
| FR-DGM-126 | The Theme tab shall offer independent checkboxes Font, Color, Line Thickness, Gradient, Background Image and Element Shadows; each, when checked, takes that aspect from the chosen theme and, when cleared, from the global theme. | Choose a dark theme with only Color checked; fonts remain global. | P2 |
| FR-DGM-127 | A theme applied to a diagram shall be stored in the model (not per user), and a diagram imported into a model lacking that theme shall fall back to the global theme. | Export and import the diagram into a model without the theme; it renders in the global theme. | P2 |
| FR-DGM-128 | The user shall be able to create, save, edit and delete user-defined themes from the current preference values; built-in themes cannot be edited or deleted. | Save a theme; delete it; try deleting a built-in theme; refused. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Theme"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Theme Options".

## 13. Docked Properties window for diagrams

The docked Properties window edits diagram properties without a modal dialog and exposes additional options.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-129 | Clicking the background of an open diagram while the Properties window is open shall show that diagram's properties; Ctrl+2 or Ctrl+Enter shall open the window. | Press Ctrl+2, click a diagram background; diagram properties appear. | P1 |
| FR-DGM-130 | Selecting a diagram in the Browser shall allow editing of common properties only; the remaining fields shall be editable only while the diagram is open and selected. | Select a closed diagram in the Browser; only Name, Author and similar are editable. | P1 |
| FR-DGM-131 | The Diagram tab of the Properties window shall expose: Name, Type (read-only), Stereotype, Applied Metamodel (View), Author, Filter to Context, Filter to Metamodel, Context Navigation, Version, Filter to Version, New to Version, Display As, Hand Drawn, Whiteboard, Custom Style, Collapse Embedded Elements, Dashboard Style, Grid Style, Support Collaboration, Theme, Fully scoped object names, Element Lock Status, Linked Document Icon, Collapsed Embedded Labels, Info Tip (Global), Standard Bookmarks, MDG Technology (read-only), GUID (read-only), WebEA (URL), Show Relationships, Freeze Visible, Show Non-Navigable Ends, Show Property String, Suppress All Labels, Show Stereotype Labels, Connector Notation and Show Feature Linker. | Inspect the window; verify each property and edit it. | P1 |
| FR-DGM-132 | "Filter to Context" shall fade every element that has no relationship to the selected element. | Enable, select an element; unrelated elements fade. | P2 |
| FR-DGM-133 | "Filter to Metamodel" shall fade every element not derived from the same View as the selected element. | Enable on a metamodel diagram; verify fading. | P2 |
| FR-DGM-134 | "Context Navigation" shall make clicking a Package element on the diagram set that Package as the focus of the Browser Context tab. | Enable, click a Package element; the Context tab shows it. | P2 |
| FR-DGM-135 | "Display As" shall switch the diagram between Diagram, Specification, List, Gantt, Relation Matrix and Construct View. | Choose each value. | P3 |
| FR-DGM-136 | "Collapse Embedded Elements" shall reduce edge-mounted structural elements to black dots on the parent border (one dot per element or hierarchy, such as a Port with its Interface), allow the dots to be moved, and block creation of structural elements or connectors involving them while active; "Collapsed Embedded Labels" shall show their names. | Enable on a diagram with Ports; dots replace Ports; creating a Port is refused. | P2 |
| FR-DGM-137 | "Linked Document Icon" shall show or hide the Linked Document indicator on elements that have a Linked Document. | Toggle on an element with a Linked Document. | P2 |
| FR-DGM-138 | "Info Tip (Global)" shall turn diagram tooltips on or off for all diagrams in the model at once. | Toggle on one diagram; open another; its setting matches. | P2 |
| FR-DGM-139 | "Standard Bookmarks" shall show or hide all standard bookmarks on the current diagram. | Toggle. | P2 |
| FR-DGM-140 | The Compartments tab of the Properties window shall list checkboxes for Attributes, Operations, Tags, Requirements, Constraints, Testing, Maintenance, Discussions, Reviews, Resources, Package Contents, Project, Notes and Receptions for elements on the diagram. | Toggle each; elements update. | P1 |
| FR-DGM-141 | "Dashboard Style" shall lay out Chart elements in a selectable sequence style, and Pan and Zoom facilities shall be disabled on Dashboard diagrams that auto-size to the screen. | Open a Dashboard diagram; Pan & Zoom controls are disabled. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Properties Window for Diagrams", "Properties Window - Diagram"; https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "The Pan & Zoom Window".

## 14. Drawing modes: hand drawn, whiteboard and custom style

Diagrams can be rendered in alternative drawing modes without changing the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-142 | Hand Drawn mode shall render the diagram as if sketched by hand, using a configurable hand-drawn font (default "Segoe Print", with an italic option). | Enable on a diagram; lines and text render sketched. | P2 |
| FR-DGM-143 | Whiteboard mode shall render the diagram with white fills and background. | Enable; fills become white. | P2 |
| FR-DGM-144 | The appearance menu shall offer Standard mode, Hand Drawn mode and White Board mode for the current diagram, plus preferences to apply hand-drawn or whiteboard mode to all diagrams the user opens. | Switch modes from the menu; set the global preference; all diagrams switch. | P2 |
| FR-DGM-145 | Custom Style, set per diagram ("Custom Style" in the Properties window or "Custom Draw" on the Elements tab, kept in sync), shall render every non-structural element as a white rectangle with name and stereotype centered and notes in parentheses, and every non-stereotyped connector as a plain solid line with a basic arrowhead. | Enable on a Class diagram; verify rendering; Ports keep their native rendering. | P2 |
| FR-DGM-146 | Custom draw style shall also be enabled for an individual element via "Appearance > Enable Custom Draw Style". | Enable on one element only; only that element changes. | P2 |
| FR-DGM-147 | For elements in custom style, a custom style toolbar shall set: Shape (Rectangle default, Rounded Rectangle, Ellipse, Diamond, Triangle, Polygon with 5 to 10 sides, None to revert), Fill Opacity (0, 25, 50, 75, 100%), Text Position (Top Left, Top Center, Top Right, Left Center, Center, Right Center, Bottom Left, Bottom Center, Bottom Right, Custom), Text Orientation (None, Vertical clockwise, Vertical anticlockwise), Icon position (six positions) and size (16x16, 24x24, 32x32 default, Image Size), Border style (Solid, Dashed, Dotted, Dashed-and-Dotted, None) and Stack (1 to 4 outlines, direction NW, NE default, SW, SE). | Apply each option to an element and verify the rendering. | P2 |
| FR-DGM-148 | With Custom text position, the element text shall become a draggable label positioned anywhere inside or outside the element and formatted with the standard label options. | Choose Custom; drag the label outside the element. | P2 |
| FR-DGM-149 | Dragging an Image Asset from the Browser onto a custom-style element shall offer "Set as Icon", and onto empty space shall offer "Add as element with icon". | Perform both drops. | P2 |
| FR-DGM-150 | A "Description" Tagged Value of memo type on a custom-style element shall render as subordinate text under the name, separated by a line. | Add the tag; text appears below a divider. | P2 |
| FR-DGM-151 | Vertical text orientation shall hide stereotype and notes text. | Set vertical; only the name shows. | P2 |
| FR-DGM-152 | Toggling Custom Style off shall restore formal notation, with elements growing back to show their visible content where they were reduced in custom style. | Shrink an element in custom style, turn off; it returns to the size needed. | P2 |
| FR-DGM-153 | Custom Style and Info View shall be mutually exclusive on the same element. | Enable Info View on a custom-style element; the system refuses or clears custom style. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Elements", "Custom Diagram Styles"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Panel", "Diagram Theme Options", "Diagram Appearance Options", "Custom Draw Style Toolbar".

## 15. Diagram notes on the canvas

Two kinds of diagram information notes exist: the fixed Diagram Details note and the movable Diagram Properties Note.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-154 | The system shall provide a Diagram Properties Note element that shows the diagram name, author, version, creation date and modification date, cannot have its content edited, can be moved and restyled, and can be placed multiple times on one diagram. | Add two notes; edit the diagram version; both update; content is not editable. | P1 |
| FR-DGM-155 | The Diagram Properties Note shall be creatable from the Common Toolbox page ("Diagram Notes"), from a "Show Diagram Property Note" command, and from the UML Elements toolbar equivalent. | Use each entry point. | P1 |
| FR-DGM-156 | A Note element shall be linkable to the diagram's Notes field via "Advanced > Link to Diagram Note", after which the Note shows the diagram notes and cannot be edited directly. | Link; edit diagram notes; the Note updates; direct editing is blocked. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Insert Diagram Properties Note", "Link Note to Internal Documentation", "Diagram Properties - Detail".

## 16. Pan and zoom

Users pan and zoom large diagrams with keys, mouse, toolbar commands, the status bar slider and the Pan & Zoom window.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-157 | With no element selected, Left, Right, Up, Down, Page Up, Page Down, Home and End shall scroll the diagram. | Press each key; the view scrolls. | P1 |
| FR-DGM-158 | Scrollbars shall pan the diagram; Shift+mouse wheel shall scroll horizontally. | Use both. | P1 |
| FR-DGM-159 | The middle mouse button shall pan: with "Auto-pan with middle mouse button" on, holding it shows a black compass and the view scrolls in the direction of the cursor offset; with it off, a white compass is shown and the diagram moves with the cursor. | Test both preference states. | P1 |
| FR-DGM-160 | With "Shift-Mouse Autoscroll" on, holding Shift and the middle button while moving the mouse shall autoscroll. | Enable and test. | P2 |
| FR-DGM-161 | Ctrl+mouse wheel shall zoom in and out of the diagram. | Roll the wheel with Ctrl; zoom changes. | P1 |
| FR-DGM-162 | Zoom In and Zoom Out commands shall change magnification by 10% per step. | Zoom In from 100%; it becomes 110%. | P1 |
| FR-DGM-163 | The system shall provide Zoom to 100%, Fit to View (whole diagram in the view) and Size View to Page (fit the page margins) commands. | Use each command. | P1 |
| FR-DGM-164 | Ctrl+middle mouse click shall reset zoom to 100%. | Zoom to 150%, Ctrl+middle click; 100%. | P1 |
| FR-DGM-165 | The zoom menu shall offer Clear, 50%, 60%, 75%, 80%, 100%, 150% and 200%; the chosen level persists with the diagram; Clear resets to the creation zoom and only has effect when a Base Zoom other than None is configured. | Set 75%, close and reopen; it opens at 75%. | P1 |
| FR-DGM-166 | The system shall provide a "Base Zoom" preference applied to every diagram on open, with later zoom operations relative to it. | Set Base Zoom; open diagrams; they show the base magnification. | P2 |
| FR-DGM-167 | The status bar shall offer a zoom slider from 100% to 150% that scales every diagram for the current user only, mirrored by the "Scale view by" preference (0 to 50% in steps of 10). | Move the slider to 130%; all diagrams render larger; another user is unaffected. | P2 |
| FR-DGM-168 | The "Zoom to best scale" preference shall resize every opened diagram to fit the monitor. | Enable; open a large diagram; it fits the window. | P2 |
| FR-DGM-169 | The Pan & Zoom window (Ctrl+Shift+4; also a ribbon-equivalent command) shall show a reduced image of the whole diagram with a shaded rectangle for the visible area; dragging the rectangle scrolls the diagram. | Open the window; drag the rectangle; the diagram scrolls in sync. | P1 |
| FR-DGM-170 | The Pan & Zoom window toolbar shall offer Zoom In, Zoom to fit diagram, Zoom to fit page, Zoom to 100% and a Zoom slider. | Use each control. | P1 |
| FR-DGM-171 | The diagram quick key Ctrl+Shift+N shall also show the Pan and Zoom window. [unverified] | Press it on an open diagram; the window appears. | P1 |
| FR-DGM-172 | At extreme zoom levels where text cannot be rendered legibly, the system may suppress feature text; Open Architect shall instead keep rendering text whenever a font can be scaled. | Zoom to 10%; no crash, text renders or is cleanly omitted. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Pan and Zoom a Diagram", "The Pan & Zoom Window"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Panel", "Diagram Toolbar", "Status Bar", "Diagram Options", "Diagram Appearance Options", "Diagram Behavior Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Keyboard-Mouse Shortcuts", "Diagram Shortcuts".

## 17. Diagram navigation

Diagrams link to other diagrams through child diagrams, hyperlinks, Navigation Cells and frames, and support keyboard navigation between objects.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-173 | Opening a linked diagram through a diagram link shall mark the new tab with a back arrow; double-clicking the arrow returns to the originating diagram and closes the linked one. | Double-click a hyperlink to diagram B from A; B's tab shows an arrow; use it; A is shown and B closed. | P1 |
| FR-DGM-174 | With "Enable Concise Diagram Navigation" on, opening a child or linked diagram shall replace the current diagram in the same tab, and Backspace or the tab arrow shall return up the chain. | Enable; double-click a composite element; the child replaces the parent; Backspace returns. | P2 |
| FR-DGM-175 | Pressing "=" on a selected composite element or selectable Navigation Cell shall open its linked diagram; on return the originating element shall be selected and focused. | Select a composite element, press "="; return; the element is selected. | P2 |
| FR-DGM-176 | Double-clicking a Package element on a diagram, or pressing Ctrl+K, shall locate the Package in the Browser and open its default diagram, defined as the first diagram found in alphabetical order through its hierarchy. | Double-click a Package element with nested diagrams "Alpha" (deep) and "Beta" (shallow); "Alpha" opens. | P1 |
| FR-DGM-177 | A Home Diagram command shall open the Model Default (or User Default) diagram. | Define a default; use Home; it opens. | P2 |
| FR-DGM-178 | Alt+G shall locate the selected diagram element in the Browser; Shift+Alt+G shall locate the current diagram in the Browser ("Find in Project Browser" on the diagram context menu). | Use both. | P1 |
| FR-DGM-179 | Ctrl+U shall list the diagrams in which the selected element or Package is used ("Find in all Diagrams") in an Element Usage dialog; double-click opens a diagram with the element selected while keeping the dialog open, and Open closes the dialog; an element used once is highlighted directly; an unused element shows an empty list. | Test each of the three cases. | P1 |
| FR-DGM-180 | The Element Usage dialog shall show Usage Type, Diagram Type and Diagram columns by default and hidden Diagram ID, Object ID and Kind columns that can be revealed by widening, and shall be resizable and sortable by any column. | Reveal the hidden columns; sort by Diagram. | P2 |
| FR-DGM-181 | Ctrl+Alt+G shall locate in the Browser the classifier of a selected instance, or the called operation of a selected Action. | Select an Object, press Ctrl+Alt+G; its Class is highlighted. | P2 |
| FR-DGM-182 | The element "Find" submenu shall also offer "Add to Favorites", "Custom References" (Ctrl+J) and, for States, "Locate in State Table" and "Locate in State Chart". | Use each item. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Add Diagram Links to Diagrams", "Hyperlinks Between Diagrams", "Open Package From Diagram", "Composite Elements", "Navigation Cells", "Finding Elements", "Show Element Use", "The Context Menu"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Toolbar"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 18. Alternative views of a diagram

A diagram's content can be presented in several alternative views; the Inline Specification panel can accompany the graphical view.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-183 | The system shall switch an open diagram between Graphical, List, Gantt, Specification, Relation Matrix and Construct views from the diagram background context menu "Switch View", the diagram tab context menu, the Browser diagram context menu "Switch View", ribbon-equivalent commands and the Properties window "Display As" field. | Use each path to reach each view. | P3 |
| FR-DGM-184 | After switching away from the graphical view, a back arrow on the diagram tab shall return immediately to the graphical view even after a chain of view switches. | Switch Graphical to List to Gantt; click the arrow; graphical view returns. | P3 |
| FR-DGM-185 | The Gantt view shall present the diagram elements as a Gantt chart of their resource allocations (details in the project management chapter). | Assign a resource to an element; Gantt view shows its bar. | P4 |
| FR-DGM-186 | The Specification view shall present diagram elements as a document in the Specification Manager (details in the requirements chapter). | Switch; elements appear as text items. | P4 |
| FR-DGM-187 | The Construct view shall show resources and maintenance items of diagram elements in a grid, filterable to resources or one or all maintenance categories (details in the project management chapter). | Switch and filter. | P4 |
| FR-DGM-188 | Ctrl+Alt+R shall open the current diagram as a new List view. | Press it; a List view opens. | P3 |
| FR-DGM-189 | The Inline Specification panel shall be toggled per diagram from the caption bar chevron or the "Switch View > Inline Specification" option, and shall list each diagram element with name and notes, initially in alphabetical order, beside the diagram. | Toggle on; the panel appears listing elements. | P3 |
| FR-DGM-190 | Selecting an element in the diagram or in the Inline Specification panel shall select it in the other. | Click in each; both selections follow. | P3 |
| FR-DGM-191 | Element names and notes shall be editable in place by double-click in the Inline Specification panel. | Double-click a name, type, Enter; the model updates. | P3 |
| FR-DGM-192 | The Inline Specification panel context menu shall offer Properties, Edit Selection, Edit Notes, Find in Project Browser, Properties Window, Extended Properties, Apply Sort (left-to-right or top-to-bottom diagram order) and Reload View. | Use each option. | P3 |
| FR-DGM-193 | The diagram quick key Z shall move focus to the Inline Specification panel when it is open. | Open the panel, press Z on the diagram; focus moves. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram View", "Alternative Views of Diagram Content", "The Context Menu"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Properties Window - Diagram"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Diagram Shortcuts".

## 19. Diagram List view

The Diagram List shows the diagram's elements as an editable table.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-194 | The Diagram List shall list the elements of the diagram in a user-defined grouped layout, sortable by any column (ascending or descending), with draggable column order. | Sort by Name; reorder columns. | P3 |
| FR-DGM-195 | Diagram filters with Fade, Gray Scale or Hide effect shall reduce the elements listed; the Select effect shall have no effect in the list. | Apply a Hide filter; filtered elements vanish from the list. | P3 |
| FR-DGM-196 | In the Diagram List, double-click shall open element properties; clicking twice (not double-click) on a value shall edit it in place or open its properties; Ctrl and Shift shall multi-select. | Edit a Status value in place. | P3 |
| FR-DGM-197 | New elements created in the Diagram List shall be added to the diagram; Ctrl+D shall remove the selected item. | Create an element in the list; switch to graphical view; it is present. | P3 |
| FR-DGM-198 | The Diagram List shall show each element's notes under it, and Ctrl+Space shall transfer to the Quick Notes window for editing them. | Edit notes through Ctrl+Space. | P3 |
| FR-DGM-199 | The Diagram List context menu shall add Switch to Diagram View, Switch to View as Gantt, Switch to Specification Manager, Switch to Traceability View and Diagram Properties. | Use each option. | P3 |
| FR-DGM-200 | The Diagram List shall support printing and document generation directly from the list. | Print the list. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram List".

## 20. Diagram Relation Matrix view

The Relation Matrix view shows relationships among the named elements of the current diagram and lets users edit them.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-201 | The Relation Matrix view shall show one row and one column per named diagram element (unnamed elements excluded), with a small italic index in each header cell, and each intersection showing the relationships between the two elements. | Open on a diagram with five named elements and one unnamed; a 5x5 matrix appears. | P3 |
| FR-DGM-202 | Selecting a cell shall show additional relationship properties such as multiplicities and roles, and feature-level relationships shall also be represented. | Select a cell with an Association having roles; details show. | P3 |
| FR-DGM-203 | The view shall filter by connector type, source element type and target element type (lists limited to types on the diagram) and by "Limit to Connected Elements". | Apply each filter. | P3 |
| FR-DGM-204 | The view shall show elements hierarchically by default and as flat lists when "Show Element Hierarchy" is cleared in the top-left cell context menu. | Toggle the option. | P3 |
| FR-DGM-205 | Headers shall remain fixed while scrolling, with a dashed edge on the first visible header when rows or columns are scrolled out of view. | Scroll a large matrix; headers stay visible and show a dashed edge. | P3 |
| FR-DGM-206 | Arrow keys shall move between cells of the same kind; Ctrl+arrow shall move between grid cells and header cells; moving to a hidden cell shall scroll it into view. | Navigate with the keys. | P3 |
| FR-DGM-207 | Elements shall be addable by dropping a Toolbox item on the Source or Target triangle (peer) or on a header element (child), by dropping a Browser element on the Source column or Target row, and via header context menu options New Child Element, Insert Related Elements and the background option Insert Other Element. | Add elements by each method; they also appear on the diagram. | P3 |
| FR-DGM-208 | Ctrl+Delete on an element header shall delete the element from the model after confirmation; Delete or the "Delete <name>" option shall remove it from the matrix and diagram only. | Test both. | P3 |
| FR-DGM-209 | A relationship shall be creatable in a cell via the context menu "Create new relationship > <type>" or the Spacebar (direct type submenu when the cell is empty; "Create new relationship" submenu when it already has one). | Create a Dependency with the Spacebar. | P3 |
| FR-DGM-210 | In a cell, Ctrl+Delete shall delete the connector from the model after confirmation; "Delete Connector" or the Delete key shall prompt to hide or delete. | Test each. | P3 |
| FR-DGM-211 | Double-clicking an element or connector name in a cell shall open its Properties dialog; Ctrl+Enter shall show it in the Properties window. | Test both. | P3 |
| FR-DGM-212 | F2 or two single clicks on an element header shall rename the element in place. | Rename an element. | P3 |
| FR-DGM-213 | A cell context menu shall offer "Visibility > Hide Connector" and, when hidden connectors exist in the cell, "Show Relation" with a submenu listing them by type and name; hiding in one view hides in all views of the diagram. | Hide a connector; switch to graphical view; it is hidden. | P3 |
| FR-DGM-214 | "Switch View > Switch to Graphical View" from a connector cell shall open the graphical view with that connector selected; "Switch to Relation Matrix View" on a selected graphical connector shall open the matrix centered on its cell. | Round-trip a connector selection. | P3 |
| FR-DGM-215 | Information Flow cells on SysML diagrams shall show conveyed items, with "Find Conveyed Items" locating them in the Browser. | Inspect a cell with a conveyed item. | P3 |
| FR-DGM-216 | The Relation Matrix view shall be printable, printable to PDF, savable as an image file and copyable to the clipboard. | Perform each output. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Relation Matrix".

## 21. Toolbox

The Diagram Toolbox offers element and connector items in pages chosen by diagram type, Perspective and pinning.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-217 | Opening a diagram shall load the Toolbox pages for its type and View, typically "<type> Elements", "<type> Relationships", "<type> Patterns", "Common Elements", "Common Relationships" and Artifact groups. | Open a Class diagram; those pages are shown. | P1 |
| FR-DGM-218 | Items from any Toolbox page shall be usable on any diagram, even when the result is not valid UML. | Place an Actor on a Class diagram via another page. | P1 |
| FR-DGM-219 | The Toolbox shall be shown or hidden with Ctrl+Shift+3, a ribbon-equivalent command and the caption bar chevron, and shall dock on either side of the diagram or float. | Use each; dock right; float. | P1 |
| FR-DGM-220 | The Toolbox shall include a search field that filters the displayed pages to items whose names contain the typed characters; Delete, Backspace or a clear icon shall clear it. | Type "comp"; only matching items remain. | P1 |
| FR-DGM-221 | A "Find Toolbox Item" dialog shall list every Toolbox page grouped by Technology and page name alphabetically, with a Search Term field, a toggleable filter bar per column, a Field Chooser, a Group Box, expand and collapse of pages, and the selected item's stereotype and page name shown at the bottom left. | Open the dialog; search "Block"; SysML Block appears with its page name. | P1 |
| FR-DGM-222 | Typing in Find Toolbox Item shall filter immediately and select the first matching item; Down Arrow moves to the next match. | Type and press Down. | P1 |
| FR-DGM-223 | Find Toolbox Item shall allow an item to be added to the diagram by an "Add to Diagram" button or by dragging it to a diagram or to the Specification Manager. | Drag an item from the dialog to the diagram. | P1 |
| FR-DGM-224 | Find Toolbox Item shall activate a page in the Toolbox via an "Activate Toolbox" button, double-click, or the context menu "Show Toolbox", and its context menu shall also offer pinning the page, editing the first filter field, hiding the filter bar, and expanding or collapsing all pages. | Activate a page; it shows in the Toolbox. | P1 |
| FR-DGM-225 | A Toolbox menu button shall list Toolbox pages filtered by the current Perspective, offer "Change Perspective" with Perspective Groups and Perspectives, support nested page groups, scroll with wheel, arrow keys or scroll arrows, and offer a "<default>" entry showing only Common and Artifact pages. | Change Perspective to SysML; the list changes; select <default>. | P1 |
| FR-DGM-226 | The Toolbox page context menu shall offer "Hide Labels" and "Show Labels"; with labels hidden, icons wrap and show their names as tooltips. | Hide labels; hover an icon; its name appears. | P1 |
| FR-DGM-227 | The Toolbox page context menu shall offer "Pin in Toolbox", which keeps a collapsed copy of the page in the Toolbox when other diagram types are shown, and "Unpin from Toolbox". | Pin Class; open a Communication diagram; a collapsed Class page is present. | P1 |
| FR-DGM-228 | The pages Common Elements, Common Relationships, Documents, Governance, Dynamic Viewpoints, Charts and Simulation shall always be pinned and shall not be unpinnable. | Attempt to unpin Common Elements; not allowed. | P1 |
| FR-DGM-229 | A "Set Toolbox Visibility" option shall open a Pinned Toolbox Pages dialog listing the element pages of a chosen Perspective (with "All" and "Active" choices that do not change the global Perspective), an option "Show Relationship Pages", and a Pinned checkbox per page; selected pages are pinned collapsed beneath the current diagram pages. | Pin three pages via the dialog. | P1 |
| FR-DGM-230 | Clicking a page header or "Collapse the current branch" shall collapse a page; clicking the header again shall expand it. | Collapse and expand a page. | P1 |
| FR-DGM-231 | "Set as Package Default" on a Toolbox page shall add an SSDefaultToolbox Tagged Value to the selected Package with the page's qualified name, and that page shall load whenever the Package is selected in the Specification Manager or similar views. | Set the default; select the Package in the Specification Manager; the page loads. | P3 |
| FR-DGM-232 | Activating an MDG Technology shall be able to pin its own pages automatically, and pinned technology pages that duplicate UML or Extended pages shall replace them in the Toolbox and in the Toolbox Shortcut menu. | Activate ICONIX; its six pages are pinned; pinned Extended Analysis is replaced by ICONIX Analysis. | P2 |
| FR-DGM-233 | On a profile Toolbox page, the context menu of a profile item shall include "Synchronize Stereotype" to synchronize Tagged Values and constraints of all elements created from that item. | Add a tag to the stereotype; synchronize; existing elements gain it. | P2 |
| FR-DGM-234 | Toolbox items shall be usable to add elements to a Package or element in the Browser by selecting an item and then clicking the target node; types that cannot appear in the Browser (Notes, Text, connectors, Boundaries) or are not valid children shall be refused with a message. | Add a Class under a Package in the Browser; try adding a Note; refused. | P1 |
| FR-DGM-235 | The system shall not provide separately named "hidden" or "favourite" Toolbox pages beyond pinning and label hiding, matching EA 17.2; Open Architect may add favourites as an extension. [unverified] | Inspect the Toolbox; pinning and label hiding exist. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Toolbox", "Toolbox Appearance Options", "Common Pages"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 22. Common Toolbox pages

The Common pages are available beneath every diagram's pages. The element and connector semantics are specified elsewhere; this section fixes their presence.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-236 | The Common Elements page shall contain Note, Constraint, Text, Diagram Legend, Diagram Notes (Diagram Properties Note), Hyperlink, Artifact, Information Item, System Boundary, Image (a Boundary with an alternate image) and Image Asset. | Inspect the page. | P1 |
| FR-DGM-237 | The Common Relationships page shall contain Dependency, Realization, Trace, Information Flow, Abstraction, Substitution, Usage, Derive, Refine, Responsibility and Notelink. | Inspect the page. | P1 |
| FR-DGM-238 | Dropping the Image item shall prompt for an image to apply as the Boundary's alternate image; dropping Image Asset shall prompt for an image file. | Drop each and pick an image. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Common Pages", "Image Assets".

## 23. Toolbox Shortcut menu and Create Multiple Elements

A pop-up version of the Toolbox appears at the cursor, and a dialog creates many elements at once.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-239 | Pressing Insert or Spacebar on the diagram background, or holding the left mouse button and clicking the right button, shall show the Toolbox Shortcut menu at the cursor. | Use each trigger. | P1 |
| FR-DGM-240 | The Toolbox Shortcut menu shall offer: Create Multiple Elements, the items of the current diagram type pages, the items of pinned pages, Common elements and relationships, Artifacts of every type, and "Other" which opens Find Toolbox Item with an "Activate <Type> Toolbox" option. | Inspect the menu on a Class diagram. | P1 |
| FR-DGM-241 | Choosing an element in the Toolbox Shortcut menu shall create it at the menu position; choosing a connector shall start connector creation by dragging between elements. | Create a Class and a Dependency from the menu. | P1 |
| FR-DGM-242 | The Create Multiple Elements dialog shall open from the ribbon-equivalent command, from the Insert, Spacebar, Ctrl+right-click and Shift+right-click menus, and from the Quick Linker element menu when the arrow is dropped on empty space. | Open it from each entry point. | P2 |
| FR-DGM-243 | The dialog shall have Name and Type columns; the Type list shall contain the current Toolbox types (or the Quick Linker types when opened from the Quick Linker); after a type is chosen the next row defaults to the same type; Enter after a name creates another row. | Enter five names quickly; all default to the first type. | P2 |
| FR-DGM-244 | When opened from the Quick Linker the dialog shall add a Link column listing Quick Linker relationship types, with the first chosen type becoming the default for later rows. | Open from a Class Quick Linker; choose Association; later rows default to Association. | P2 |
| FR-DGM-245 | The dialog context menu shall offer Add New Element (Ctrl+N), Edit Item (Enter), Delete item (Ctrl+D) and Import Names from Clipboard, which creates one row per line of clipboard text using any of Enter, Shift+Enter or Ctrl+Enter as a line break. | Copy ten lines of text; import; ten rows appear. | P2 |
| FR-DGM-246 | OK shall create all rows as elements on the diagram and in the model, with the chosen links and any required subordinate structures (for example an ObjectNode and ActionPin for an Object Flow between an Activity and an Action); Cancel shall create nothing. | Create elements with Object Flow links; pins appear. | P2 |
| FR-DGM-247 | The dialog shall be resizable. | Resize the dialog. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Toolbox Shortcut Menu", "Add Multiple Elements", "The Quick Linker".

## 24. Creating elements from the Toolbox

Elements are created by choosing a Toolbox item and clicking on the diagram, with quick repeat and stereotype application shortcuts.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-248 | Clicking an element item and then clicking on the diagram shall create the element at the cursor in the Package (or element) that owns the diagram, with default size and appearance. | Create a Class; it appears at the click point and in the owning Package. | P1 |
| FR-DGM-249 | Dragging an element item from the Toolbox onto the diagram shall also create the element at the drop point. | Drag a Class onto the diagram. | P1 |
| FR-DGM-250 | Shift+F3 or Ctrl+click on the diagram shall create another element of the same type as the last one created on that diagram. | Create a Class; Ctrl+click elsewhere; another Class appears. | P1 |
| FR-DGM-251 | Ctrl+N on a diagram shall create an object of the same type as the current selection. | Select a Class, press Ctrl+N; another Class is created. | P1 |
| FR-DGM-252 | Pressing M on a diagram shall open the New Element dialog with no "Add Element to Diagram" checkbox, create each element at the diagram center, and keep the dialog open, offering "Save" and "Save and Close". | Press M, create two elements. | P1 |
| FR-DGM-253 | Ctrl+M with a Package selected in the Browser shall open the New Element dialog with Toolset Perspective and technology filters, Name with an "Auto" counter button, Type, Stereotype, "Add Element to Diagram" (default on when a diagram is open), and "Show Name Under Image" for dropped Image Artifacts. | Create an element via Ctrl+M; it is also placed on the open diagram. | P1 |
| FR-DGM-254 | Ctrl+Shift+N with an element selected in the Browser shall create another element of the same type in the same location. | Select a Requirement, press Ctrl+Shift+N; a second Requirement appears. | P1 |
| FR-DGM-255 | Dragging a stereotyped Toolbox item onto an unstereotyped element of a compatible type shall offer to apply the stereotype to the element or add the item as a new element; holding Ctrl applies the stereotype directly and holding Shift adds a new element directly. | Drag a Table item onto a Class with Ctrl; the Class becomes a Table-stereotyped Class. | P2 |
| FR-DGM-256 | Dragging a stereotype's Toolbox item onto an element that already has the stereotype shall synchronize the stereotype's Tagged Values on that element. | Add a tag definition; drag the item onto the element; the tag appears. | P2 |
| FR-DGM-257 | When a Templates Package contains a template element of the created type, the new element shall copy the template element's properties and default appearance, and its local appearance on the new diagram shall replicate the template element's appearance on the template diagram. | Configure a blue Class template; create a Class; it is blue. | P2 |
| FR-DGM-258 | An element re-added from the Browser after removal from a diagram shall use its default appearance, not the template diagram's local appearance. | Remove the Class and drop it back; it shows its default appearance. | P2 |
| FR-DGM-259 | The Templates Package shall be set (or cleared with "<none>") through a "Project Template Package" setting using a Find Package window; only one Templates Package may be active. | Set and clear the Templates Package. | P2 |
| FR-DGM-260 | With "Edit Object On New" on, creating an element shall immediately open its properties dialog; with it off, creation shall be silent. | Toggle and create elements. | P1 |
| FR-DGM-261 | Pressing T with an element selected on a diagram shall open the Test Cases window for that element. | Select an element, press T. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Toolbox", "Create Elements", "Add Elements Directly To Packages", "Set Up Templates Package", "Create Notes and Text"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 25. Element names, auto naming and counters

Elements created on diagrams receive default or rule-based names and can be renamed in place.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-262 | An element created on a diagram shall receive the default name "<ElementType><n>", where n increments over elements of that type in the same Package only (not across Package levels). | Create two Actors; they are Actor1 and Actor2; create one in a child Package; it is Actor1. | P1 |
| FR-DGM-263 | Q, F or F2 with an element selected shall start in-place editing of the element name; Enter accepts and Esc cancels. | Select, press F2, type, Enter. | P1 |
| FR-DGM-264 | The system shall provide an Auto Names and Counters dialog per element type and optional stereotype with: Name Prefix, Name Counter (zero-padding by the number of zeros typed), Name Suffix, Name Apply on creation, Alias Prefix, Alias Counter, Alias Suffix, Alias Apply on creation, Save, Save & Close and Close. | Define "REQ" + "000" for Requirement; create one; it is named REQ001. | P2 |
| FR-DGM-265 | Auto naming defined for a stereotype shall be independent of that defined for its base type. | Define different rules for Class and SysML Block. | P2 |
| FR-DGM-266 | With Apply on creation on, elements created on a diagram (Toolbox or Quick Linker) shall receive the auto name and alias; elements created through the New Element dialog shall receive them via the Auto button, which overwrites existing text. | Create from the Toolbox and from the dialog. | P2 |
| FR-DGM-267 | An auto-generated Alias shall only be visible on a diagram when "Use Alias if Available" is on for that diagram. | Toggle the diagram option. | P2 |
| FR-DGM-268 | The system shall apply auto naming to existing elements of a Package through an "Apply Auto Naming to Elements" dialog grouping elements by type (newest first), with per-element and per-group checkboxes, All and Clear buttons, Name options Prefix, Overwrite, Move current Name to Notes and No change, Alias options with the same four choices, Include sub packages, and Configure Auto Naming; OK applies, Cancel discards. | Apply "Prefix" to three Requirements; names become "REQ001 Old name". | P2 |
| FR-DGM-269 | Applying auto naming shall skip Packages locked under version control and shall report when no conventions exist. | Run on a Package with none; the message appears with a Configure button. | P2 |
| FR-DGM-270 | Auto naming shall also apply to structural elements added through the Insert New Embedded Element dialog via its Auto button. | Add a Port with Auto. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Auto Names and Counters", "Apply Auto Naming to Existing Elements", "Manage Structural Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Diagram Shortcuts".

## 26. Dropping Browser elements onto a diagram

Existing elements are reused by dragging them from the Browser; a drop dialog chooses how they are represented.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-271 | Dragging one or several Browser elements (multi-selected with Ctrl or Shift) onto a diagram shall add them at the drop point. | Drag three elements. | P1 |
| FR-DGM-272 | An element shall appear at most once on a diagram; dropping an element already on the diagram shall not create a duplicate. | Drop an element twice; one occurrence remains. | P1 |
| FR-DGM-273 | The drop dialog shall offer "Drop as" values: Link, Lifeline (Sequence diagrams), Instance (non-Sequence diagrams), Invocation (StateMachine or Activity sources, creating a State or Action classified by the source), Property, Attribute (when dropped on an element that supports attributes; the new attribute is put into in-place edit for naming) and Child (a new element with a Generalization to the dropped element). | Drop a Class onto a Class diagram as each option; verify results. | P1 |
| FR-DGM-274 | Only the drop options valid for the element type shall be offered; for many types only Link is valid. | Drop a Note-like or Package element; only valid options show. | P1 |
| FR-DGM-275 | The drop dialog shall have a Name field active for new-element drop types. | Drop as Instance named "acct1". | P1 |
| FR-DGM-276 | The drop dialog shall have a "Structural Elements" field with values Select (opens the Features window to choose Parts, Ports or connection points), None, All, or the name of another diagram whose instance configuration is copied; elements without structural elements show "No Embedded Elements"; the created Object shall be sized to show the chosen child elements laid out neatly. | Drop a Block with Ports as Instance choosing All; all Ports are reproduced. | P2 |
| FR-DGM-277 | The drop dialog shall have "Copy Connectors", enabled for Instance, Property and Invocation drops, reproducing connectors between the originals as connectors between the instances when both ends are dropped. | Drop two associated Classes as Instances with Copy Connectors; a link appears. | P2 |
| FR-DGM-278 | For multi-element drops the dialog shall offer "Select for all" (apply settings to all and add them together), Cancel (skip the first and drop the rest) and Cancel All. | Drop three with Select for all. | P1 |
| FR-DGM-279 | The drop dialog shall offer "Save selection as default"; it clears the "Auto Instance" preference, and separate defaults shall be kept for Sequence diagrams and for other diagrams. | Save Lifeline as default on Sequence; other diagrams keep Link. | P1 |
| FR-DGM-280 | The drop dialog shall offer "Hold Ctrl to Show this dialog"; when on, plain drops apply the last settings and the dialog appears only when Ctrl is held. | Enable; drop without Ctrl; no dialog. | P1 |
| FR-DGM-281 | With the "Auto Instance" preference on, dragging Class, Component and similar types onto a diagram shall create instances classified by the dropped element (not on Sequence diagrams); with "Instance has Classifier style" on, new instances shall take the classifier's default appearance. | Enable Auto Instance; drop a Class; an Object appears. | P2 |
| FR-DGM-282 | When an Instance has the same element type as its Classifier, the Classifier's stereotype shall be propagated to the Instance. | Drop a stereotyped Class as Instance where Instance type equals Class; the stereotype is copied. | P2 |
| FR-DGM-283 | A dropped element shall take its default style and size rather than styles used on other diagrams. | Resize an element on diagram A; drop it on B; default size. | P1 |
| FR-DGM-284 | When an element is dropped as a Link, any Boundary, Note, Text or Constraint elements attached to it shall be duplicated on the target diagram. | Drop an element with an attached Note; the Note appears. | P2 |
| FR-DGM-285 | Dropping an element that has existing relationships to elements already on the diagram shall show those connectors, unless the diagram has Freeze Visible on. | Drop an element related to one already present; the connector appears. | P1 |
| FR-DGM-286 | Dragging an attribute or operation from the Browser or the Inspector Details tab onto an element on a diagram shall copy that feature to the element; multiple features may be dragged at once from the Browser. | Copy an attribute onto another Class. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Drop Elements from Browser Window", "Copy Features Between Elements", "Create Connector in Browser Window"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Behavior Options".

## 27. Dropping Packages, diagrams, files and images onto a diagram

Dropping non-element items creates representations whose form is chosen from a short menu.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-287 | Dropping a Package from the Browser shall offer: Package element (listing its contents), Report Specification linked to the Package (opens Generate Documentation), Graph based on Package contents (Standard Chart Artifact with chart properties), Matrix profile (Matrix Specification Artifact), and Package as List (a Model View chart of type, name, scope, status and author). | Drop a Package and choose each option. | P1 |
| FR-DGM-288 | When several Packages are dropped together, the drop-type menu shall appear once and apply to all of them. | Drop two Packages; one menu. | P1 |
| FR-DGM-289 | Package elements on a diagram shall list their contents when "Package Contents" is on in the diagram Elements tab; "Show Linked Items in Package" and "Show Package Item Scope" preferences shall add external items and scope markers. | Toggle the options. | P1 |
| FR-DGM-290 | Dropping a diagram from the Browser shall open a Select Type dialog with: Diagram Frame (frame with the target diagram image), Diagram Reference (empty frame with the diagram name), Hyperlink (diagram icon plus Package and diagram names), Navigation Cell, and List (Model View chart of the diagram's elements, opening its chart Source properties). | Drop a diagram and choose each type. | P1 |
| FR-DGM-291 | Double-clicking a Diagram Frame, Diagram Reference or diagram Hyperlink shall open the target diagram; double-clicking a Diagram Frame name in the Browser shall also open it. | Double-click each. | P1 |
| FR-DGM-292 | When "Use Automatic SubActivities" is on, dropping an Activity diagram onto another Activity diagram and choosing Hyperlink shall create a Structured Activity instead. | Toggle and test. | P2 |
| FR-DGM-293 | Choosing Navigation Cell shall next show a Select Image dialog with an Image List (theme) field, Cancel leaving no image, and shall enable a "Run auto layout" option that arranges Navigation Cells in a grid with 10 units of separation. | Drop four diagrams as Navigation Cells with auto layout. | P2 |
| FR-DGM-294 | Dragging a file from the operating system onto a diagram shall offer Hyperlink (a link that opens the file, with code files opened in the internal editor) and Artifact; dragging an image file shall additionally offer Image Asset. | Drop a .sql file as Hyperlink and open it. | P2 |
| FR-DGM-295 | Dragging a script from the Execution Analyzer onto a diagram shall create a hyperlink that runs it as a Build, Test, Run, Debug or Deploy script, chosen at drop time. | Drop a script and click it. | P4 |
| FR-DGM-296 | Dragging an Image Asset onto an element shall offer "Set as Alternate Image". | Drop an Image Asset on a Class. | P2 |
| FR-DGM-297 | The diagram background context menu "Insert" shall offer Other Element (Select Element browser to add any existing element as a link), Store Document(s) in Model (file stored as a File Artifact), Link to Document(s) in File System (file hyperlink) and Show Toolbox. | Use each item. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Drop Package From Browser Window", "Show or Hide Package Contents", "Add Diagram Links to Diagrams", "Navigation Cells", "Hyperlinks", "Image Assets", "The Context Menu"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Behavior Options".

## 28. Dropping elements onto connectors and onto other elements

Drops onto existing diagram objects trigger structural or semantic actions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-298 | Dropping an element (from the Toolbox, the Browser or the diagram) onto a connector shall, in the general case, insert the element at the connector's mid point when the result is UML-compliant. | Drop an Action onto a Control Flow; it splits into two flows. | P2 |
| FR-DGM-299 | Dropping a Classifier onto an ItemFlow shall set it as a Conveyed Item; dropping a Classifier onto a connector in a SysML Internal Block diagram shall create an ItemFlow conveying it after prompting for direction. | Perform both drops. | P2 |
| FR-DGM-300 | Dropping a Signal onto a Sequence Message shall set it as the Message's signal; dropping a Trigger onto a Transition shall add it as a trigger. | Perform both drops. | P2 |
| FR-DGM-301 | Dropping an element onto another element shall, by default, embed it as a child when the parent type can own it. | Drop a Port item onto a Class. | P1 |
| FR-DGM-302 | Dropping an Activity onto a State shall prompt for entry, do or exit and assign it; dropping an existing Signal from the Browser onto a SendSignal Action shall apply it; onto an AcceptEvent Action shall create a Trigger and apply the Signal. | Perform each drop. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Drop Elements onto Connectors", "Drop Elements onto Other Elements".

## 29. Quick Linker

The Quick Linker arrow on a selected element creates a related element and connector, or a connector to an existing element, from context-sensitive menus.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-303 | Selecting an element shall show the Quick Linker arrow at its upper right corner, unless the Quick Linker is disabled in preferences. | Select an element; the arrow is drawn; disable the preference; it is not. | P1 |
| FR-DGM-304 | Dragging the arrow to empty space and releasing shall show an element-type menu; choosing a type shall show a connector-type menu; choosing a connector shall create the new element at the release point connected to the source, including subordinate objects such as Object Nodes and Action Pins. | Drag from an Action to empty space, choose Action then Object Flow; pins are created. | P1 |
| FR-DGM-305 | Dragging the arrow onto an existing element shall show only the connector-type menu and create the chosen connector between the two elements. | Drag from Class A to Class B; choose Generalization. | P1 |
| FR-DGM-306 | While dragging, a dotted guide line shall show the prospective connector and the element under the cursor shall show a hatched inner outline, including for Parts, Ports and other extensions. | Drag across closely packed Ports; the target highlights. | P1 |
| FR-DGM-307 | Ctrl+Shift+Arrow with an element selected shall open the Quick Linker menus and create the new element off the corresponding edge of the source element; on Sequence diagrams only Left and Right are allowed (creating a Lifeline), on Timing diagrams only Up and Down. | Press Ctrl+Shift+Right; the new element is created to the right. | P1 |
| FR-DGM-308 | The menus shall list the most common element and connector types for the source type (and target type), as defined by the active language and MDG Technologies, which may supply their own Quick Linker definitions. | Compare menus for a Class and an Actor; they differ. | P1 |
| FR-DGM-309 | The element menu shall include "Create Multiple Elements" and a "Filter to Toolbox" option (default on) that restricts types to the current Toolbox; the option shall be hidden on diagrams with an applied metamodel or View. | Clear Filter to Toolbox; more types appear. | P1 |
| FR-DGM-310 | Holding Ctrl while choosing an Action element type shall show the New Action dialog to pick a subtype (such as CallOperation or SendObject); for Artifact it shall show a subtype submenu (such as Report Specification or Checklist). | Ctrl-select Action; the dialog appears. | P2 |
| FR-DGM-311 | Holding Shift while choosing the connector type shall open a "Select existing element" dialog so that the connector targets an existing classifier, which is then added to the diagram. | Shift-select Association; browse for a Class; it is added and linked. | P2 |
| FR-DGM-312 | Dragging a Note's or Constraint's Quick Linker arrow onto a connector shall create a Notelink to that connector. | Drag from a Note to a connector. | P1 |
| FR-DGM-313 | Selecting a connector shall show a Quick Linker arrow at its mid point, allowing connectors from a connector to an element, to another connector, or to a new element. | Drag from a connector's arrow to a Requirement; choose Trace. | P2 |
| FR-DGM-314 | A "Help" entry at the end of the Quick Linker menu shall be controlled by a "Show Help" preference. | Toggle. | P2 |
| FR-DGM-315 | With "Strict Connector Syntax" on, the system shall refuse connectors that violate UML, BPMN 2.0 or SysML 1.2/1.3 rules; with it off, they shall be allowed. | Attempt an invalid connector in both states. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "The Quick Linker", "Create Connectors", "Create New Elements", "Add Multiple Elements", "Connect to a Connector", "Add a Note to a Connector"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Connector Display Options".

## 30. Context buttons beside a selected element

Small buttons beside a selected element give quick access to menus, appearance tools and previews.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-316 | Selecting an element shall show context buttons to its right beneath the Quick Linker arrow, unless "Show buttons for selected Object on diagram" is off. | Toggle the preference. | P1 |
| FR-DGM-317 | The first button shall show a menu to lock the element, show details in the Inspector, open the Design, Collaborate and Execute window selectors, open Journal, Discuss, Review, Model Message or Chat, locate the element in the Browser or other diagrams, and show Help on the element type. | Use each option. | P1 |
| FR-DGM-318 | The appearance button (paintbrush) shall show a format toolbar for text font, text color, fill color, border color, border width, apply sampled fill color and sample fill color, and a menu to set Default Appearance, reapply local appearance, reapply default appearance, choose a default or alternate image via the Image Manager, choose an Image Asset, open Compartment Visibility, and toggle rectangle notation for non-rectangular elements. | Use each tool on an element. | P1 |
| FR-DGM-319 | When the selected element is part of a multiple selection, the appearance toolbar shall add align left, right, top and bottom, bring forward, send back, same height, same width and same size, and a "Layout Selected" menu offering the layout algorithms except Fan Relations plus the Layout Tools window. | Multi-select and use the extra tools. | P1 |
| FR-DGM-320 | An element with a linked or child diagram shall show a preview button that opens the diagram in a floating pop-up; clicking elsewhere or pressing Backslash closes it, and double-clicking the pop-up opens the diagram. | Preview a composite element's child diagram. | P2 |
| FR-DGM-321 | When custom styles are enabled, a button shall open the custom style toolbar (see section 14). | Enable custom style; the button appears. | P2 |
| FR-DGM-322 | Type-specific buttons shall be shown: rotate Fork/Join between vertical and horizontal; on Package elements generate documentation or publish as HTML; toggle an Activity Partition between vertical and horizontal; toggle an Interaction Fragment between "contains messages" mode (vertical move carries following content, cannot shrink below contents; the default on load) and "move freely" mode (the default on creation). | Use each button on the corresponding element. | P2 |
| FR-DGM-323 | When "Show Feature Linker" is on and an element name, attribute, operation or reception is highlighted, a Feature Quick Linker icon shall appear at the left of the element (see section 54). | Highlight an attribute; the icon appears. | P2 |
| FR-DGM-324 | Right-clicking a selected element shall show the format toolbar above the context menu. | Right-click an element. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "The Context Buttons", "Changing Element Appearance"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Layout Ribbon".

## 31. Selection

Elements and connectors are selected with the mouse and keyboard; the last selected element is the context element for alignment and sizing.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-325 | Clicking an element shall select it, show black resize handles on its border and make it the context element; clicking the background or pressing Esc shall clear the selection. | Click and Esc. | P1 |
| FR-DGM-326 | Ctrl+click and Shift+click shall toggle elements in and out of the selection; Shift+click on the first and last objects shall select a range. On overlapping elements, Shift+click shall toggle the element with the lower Z-order and Ctrl+click the element with the higher Z-order. | Overlap two elements; Shift+click and Ctrl+click on the overlap. | P1 |
| FR-DGM-327 | Dragging on the background shall draw a selection rectangle and select every element inside it. | Marquee three elements. | P1 |
| FR-DGM-328 | In a multiple selection, the context element shall be drawn with a hatched border; clicking one selected element shall make it the context element; right-clicking a selected element shall make it the context element for alignment and resizing. | Select three, right-click the second; alignment uses the second. | P1 |
| FR-DGM-329 | Clicking (not right-clicking) a single element in a multiple selection without a modifier shall reduce the selection to that element. | Select three, click one; only one remains. | P1 |
| FR-DGM-330 | The "Always Highlight Context Element" preference shall draw a hatched border on a single selected element as well. | Toggle. | P1 |
| FR-DGM-331 | With nothing selected, Enter, comma or period shall select the element nearest the top left of the visible diagram. | Press "." with no selection. | P1 |
| FR-DGM-332 | With an element selected, period shall select its nearest child toward the top left, and comma its parent; with a connector selected, period shall select the target and comma the source. | Navigate a nested structure. | P1 |
| FR-DGM-333 | With an element selected, arrow keys shall select the next element above, below, left or right, preferring upward candidates when moving horizontally. | Press arrows. | P1 |
| FR-DGM-334 | Pressing S shall keep the current element selected while arrow keys move to another, building a multiple selection from the keyboard. | Select three elements with S and arrows. | P1 |
| FR-DGM-335 | With an element selected, "/" shall select a connector whose source is that element; with a connector selected, "/" shall move to the next connector of the same source, and then to connectors where the element is the target. | Cycle connectors with "/". | P1 |
| FR-DGM-336 | Tab with nothing selected shall select the element with the lowest Z-order, and with an element selected move to the next higher Z-order; Shift+Tab shall do the reverse starting from the highest Z-order. | Cycle with Tab and Shift+Tab. | P1 |
| FR-DGM-337 | When several connectors exist, arrow keys with a connector selected shall cycle through connectors. | Select a connector and press arrows. | P1 |
| FR-DGM-338 | Ctrl+Shift+Arrow in in-place edit context shall navigate between elements without the mouse ("Navigate Diagram Selection"). | Use it while an item is highlighted. | P2 |
| FR-DGM-339 | The system shall provide Select All Elements, Select Elements by Type (type and optional stereotype), Copy Selected Element(s), Clear Current Selection and Make All Elements Selectable commands. | Select all Classes by type. | P1 |
| FR-DGM-340 | A diagram filter with the Select effect shall select and hatch every matching item, and the selection shall be lost when the user clicks elsewhere (re-applying the filter restores it). | Apply a Select filter on Status=Approved. | P2 |
| FR-DGM-341 | Selecting a virtual connector end shall select and highlight the original element and all its other virtual ends. | Click a virtual end. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Navigation Hotkeys", "Highlight Context Element", "Operations on Multiple Elements", "Diagram Filters", "Connect Elements", "In-place Editing Tasks"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Panel"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Diagram Shortcuts".

## 32. Element grouping

Selections can be fixed into persistent groups.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-342 | "Group Elements" on a multiple selection shall create a persistent group stored with the diagram so that clicking any member selects all members, and "Ungroup Elements" shall dissolve it. | Group three elements, save, reopen; clicking one selects three. | P2 |
| FR-DGM-343 | Right-clicking an unselected group member shall offer the single-element context menu; right-clicking after selecting shall offer the multiple-selection menu. | Test both. | P2 |
| FR-DGM-344 | Ctrl+click on a group member shall exclude it from the group for the next operation only. | Ctrl+click one member, move the group; the excluded member stays. | P2 |
| FR-DGM-345 | Double-clicking another member of a selected group shall refresh docked windows with that member's properties without dissolving the selection. | Double-click a second member. | P2 |
| FR-DGM-346 | The "Auto Group Elements" preference shall make moving a container also move its contained elements; pressing or tapping Alt while moving shall toggle this behavior for that move (on Linux or Windows VMs Alt shall be tapped, not held). | Toggle and move a parent; observe children. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Element Grouping"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Behavior Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Diagram Shortcuts".

## 33. Moving elements and nesting by drop

Elements are moved by mouse or keyboard; dropping an element fully over a valid container nests it in the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-347 | Dragging a selected element or group shall move it, with a four-way move cursor. | Drag a group. | P1 |
| FR-DGM-348 | Shift+Arrow shall move the selection by small increments (1 pixel). | Nudge with Shift+Right. | P1 |
| FR-DGM-349 | Holding Shift while dragging shall constrain movement to the horizontal or vertical axis. | Drag with Shift. | P1 |
| FR-DGM-350 | An HV Lock helper shall, when on, restrict each drag to the direction (horizontal or vertical) in which it started until the button is released. | Enable and drag. | P2 |
| FR-DGM-351 | A Sweeper helper, or holding Alt while dragging on the diagram, shall move everything beyond a horizontal and/or vertical guide line at the cursor in the drag direction, including whole quadrants for diagonal moves. | Alt-drag left on the background; all elements left of the line move left. | P1 |
| FR-DGM-352 | When composite object support is on, dragging an element already on the diagram completely over a potential container shall change the container border to a dashed line if nesting is valid, and dropping shall embed the element in the container in the model; dragging it out shall un-embed it. | Drag a Signal into a Class (nests) and a Class into a Signal (does not). | P1 |
| FR-DGM-353 | The nesting indication shall not appear for items dragged from the Toolbox or Browser. | Drag from the Browser over a Class; no dashed border. | P1 |
| FR-DGM-354 | On nesting, the child's Z-order shall be adjusted so the container does not hide it. | Nest a low-Z element into a high-Z container; the child is visible. | P1 |
| FR-DGM-355 | Pressing Alt while moving a child inside its parent shall toggle between confining the child to the parent and allowing it to be dragged out (breaking the relationship). | Tap Alt during a drag. | P1 |
| FR-DGM-356 | Child elements in a Structure Compartment shall be dragged out only while Ctrl or Shift is held; Parts and Properties shall never be dragged out of their parent. | Drag a nested Class out with Ctrl; a Part cannot leave. | P2 |
| FR-DGM-357 | Nested elements shall remain inside their parents when layouts are applied. | Apply Box layout; children stay inside parents. | P1 |
| FR-DGM-358 | Ports and other edge-mounted elements shall bind to the parent border, and "Behavior > Bind Port to Compartment" shall confine them to the Structure Compartment border. | Enable binding; drag a Port; it stays on the compartment border. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Move Elements Within Diagrams", "Move Elements In Diagram Sections", "Feature Visibility", "Layout Diagrams"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Helpers Panel", "Object Display Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 34. Resizing and autosize

Elements are resized with handles, keys and same-size commands, or returned to their default size.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-359 | Dragging a corner or side handle of a single selected element shall resize it. | Resize an element. | P1 |
| FR-DGM-360 | Ctrl+Right, Ctrl+Left, Ctrl+Down and Ctrl+Up shall make the selected elements wider, narrower, taller and shorter by small increments. | Press each. | P1 |
| FR-DGM-361 | Alt+Z ("Autosize", also on the multiple-selection context menu and as "Autosize Selected Elements") shall resize selected elements around their center to the type default size (Class 90 x 70 pixels at 100% zoom) or the minimum size showing their content. | Autosize an enlarged Class; it becomes 90 x 70. | P1 |
| FR-DGM-362 | Autosize shall leave unchanged elements that do not resize (such as Events), elements on Timing and Sequence diagrams, and profile or Shape Script sizes; elements whose Shape Script defines defSize shall return to that size. | Autosize a defSize element. | P1 |
| FR-DGM-363 | "Same Height", "Same Width" and "Same Height and Width" shall resize all selected elements to the context element's dimensions; in Use Case diagrams they shall be blocked when "Allow elongated Use Cases" is off. | Make three elements the same size. | P1 |
| FR-DGM-364 | Port elements shall not be resizable unless "Port Size Customizable" is set on them. | Try resizing a Port; enable the option; resize works. | P2 |
| FR-DGM-365 | The Feature Visibility setting "When Resizing Elements" shall offer Resize to longest Feature, Wrap Features and Truncate Features (default) for Classes, Objects and Tables. | Set Wrap; a long attribute wraps. | P1 |
| FR-DGM-366 | Tracking handles shall be configurable: color (White, Light Gray, Dark Gray, Black, Use Highlight), position (Outside, Inside, Hidden), size (Small 8 px default, Medium 12 px, Large 16 px) and selection rectangle style (Normal, Thin); hidden handles shall still allow resizing by dragging corners, ends and mid points. | Change each setting. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Autosize Elements", "Resize Elements", "Feature Visibility", "Advanced Operations on Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Behavior Options", "Object Display Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 35. Alignment and spacing

Selected elements are aligned to the context element and spaced evenly.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-367 | The system shall align selected elements to the context element's left edge (Ctrl+Alt+Left), right edge (Ctrl+Alt+Right), top edge (Ctrl+Alt+Up) and bottom edge (Ctrl+Alt+Down). | Use each shortcut. | P1 |
| FR-DGM-368 | The system shall align centers vertically and horizontally, and align Left to Center, Right to Center, Top to Center and Bottom to Center relative to the context element. | Use each option. | P1 |
| FR-DGM-369 | "Space Evenly Across" (Alt+-) and "Space Evenly Down" (Alt+=) shall distribute three or more selected elements at equal spacing, at the average of their previous separations. | Space four elements evenly. | P1 |
| FR-DGM-370 | Alignment shall be reachable from the multiple-selection context menu "Align", the Layout ribbon Alignment panel equivalent, the appearance context toolbar and the Diagram toolbar. | Use each entry point. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Align Elements", "Operations on Multiple Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Alignment Panel", "Diagram Toolbar"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 36. Grid and Smart Placement

Two mutually exclusive placement aids help align elements: a snap grid and smart guides.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-371 | A grid and placement menu shall offer Standard Grid (Enable, Show Grid) and Smart Placement (Enable, Multi Select, Show Guides, Element Bounds, Same Size, Relative Spacing, Mid Points); enabling either shall disable the other, and neither may be on. | Enable each in turn. | P1 |
| FR-DGM-372 | With Standard Grid on, element edges shall snap to the nearest grid point during move and resize; Show Grid shall draw light gray dots and is independent of snapping. | Move an element; it snaps. | P1 |
| FR-DGM-373 | The grid size in pixels shall be configurable and retained while snapping is off. | Set grid size 20; move; positions are multiples of 20. | P1 |
| FR-DGM-374 | Smart Placement "Element Bounds" shall snap the moved element's edges and center lines to those of nearby elements. | Move near another element; edges align. | P2 |
| FR-DGM-375 | Smart Placement "Same Size" shall snap a resizing edge when the width or height equals another visible element's; it shall not apply to multiple selections. | Resize until equal width; it snaps. | P2 |
| FR-DGM-376 | Smart Placement "Relative Spacing" shall snap when the gap to a neighbor equals a gap between other visible elements. | Place a third Class at equal spacing. | P2 |
| FR-DGM-377 | Smart Placement "Mid Points" shall snap an element midway between two non-overlapping elements with room to fit. | Move between two elements; it snaps to the middle. | P2 |
| FR-DGM-378 | Smart Placement "Multi Select" shall snap the bounding rectangle of a moved multiple selection. | Move a group near another element. | P2 |
| FR-DGM-379 | "Show Guides" shall draw colored guide lines indicating the matched edges, centers, sizes or spacings, only between objects at the same hierarchy level and in the same diagram partition; snapping shall work without guides. | Enable guides; observe lines. | P2 |
| FR-DGM-380 | Smart Placement shall also guide connector ends anchored on other connectors and help align Notes on Sequence Messages. | Move a connector end along another connector; guides appear. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Move Elements Within Diagrams", "Resize Elements", "Connect to a Connector"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Alignment Panel", "Diagram Behavior Options".

## 37. Z-order, dockable, selectable and printable elements

Element stacking order and per-element behavior flags are set per diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-381 | Each diagram element shall have a Z-order number, the first added element having 1 and appearing behind later overlapping elements. | Add two overlapping elements; the second is in front. | P1 |
| FR-DGM-382 | The element context menu "Z-Order" shall offer Bring Forward, Send Backward, Bring to Top and Send to Bottom; ribbon-equivalent Bring to Top and Send to Back shall apply to all selected elements. | Use each option. | P1 |
| FR-DGM-383 | A "Configure Z Order" dialog shall list every element and allow precise reordering. | Reorder via the dialog. | P2 |
| FR-DGM-384 | The element context menu "Behavior" shall offer Selectable, Dockable and Printable toggles, applicable to multiple selections. | Toggle each on one and on several elements. | P1 |
| FR-DGM-385 | An unselectable element shall not move or offer context operations other than making it selectable, but double-click actions shall still work. | Make an element unselectable; try to move it. | P1 |
| FR-DGM-386 | Dockable elements with parallel joining edges shall snap together edge to edge as they approach, on the current diagram only; clearing Dockable shall not separate already docked elements; Activity Partitions shall be dockable by default. | Dock two Partitions. | P2 |
| FR-DGM-387 | Elements whose Printable flag is cleared, and their connectors, shall be omitted from printing, Print to PDF, Save as Image and report diagrams (unless the report option "Hide non-printable objects", default on, is cleared). | Make a Note non-printable; save an image; the Note is absent. | P1 |
| FR-DGM-388 | The diagram Filter panel shall filter for or against Selectable and Printable flags. | Filter on Selectable = false. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Z Order Elements", "Selectable, Dockable and Printable Options", "Non-printable Elements", "Diagram Properties - Detail"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Alignment Panel", "Filter Panel".

## 38. Copy, cut and paste of elements between diagrams

Elements move or copy between diagrams through the clipboard or by dragging between floating diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-389 | Ctrl+X on selected diagram elements followed by Ctrl+V or Shift+Insert on another diagram shall move them; the elements stay on the source until pasted. | Cut on A, paste on B; they move. | P1 |
| FR-DGM-390 | Ctrl+C on selected diagram elements shall copy them; Ctrl+V or Shift+Insert on a target diagram shall paste them as links (references) to the originals, including the connectors between them and duplicates of attached Notes, Text, Boundary and Constraint elements. | Copy two linked Classes; paste as link; the connector appears. | P1 |
| FR-DGM-391 | Ctrl+Shift+V shall paste the copied elements as new elements through a "Paste Element(s) as New" dialog listing each element with an include checkbox and an editable new name, an "Include Connectors" option (default on, copying connectors whose both ends are copied), Paste, and "Don't show this again". | Paste three elements as new, renaming two. | P1 |
| FR-DGM-392 | When "Hide diagram element paste as new dialog" is on, Paste as New shall create copies with the same names without the dialog. | Enable and paste. | P1 |
| FR-DGM-393 | Paste as New shall preserve nesting of copied structures, shall not copy Packages as structured elements, shall allow special embedded elements (such as SysML Properties) without a parent, shall require a parent for ordinary embedded elements such as Ports, and shall refuse to paste State region contents outside their parent. | Paste a nested structure; nesting is preserved. | P1 |
| FR-DGM-394 | Pasted new elements shall get the current date and time as Created; linked pastes keep the original values. | Inspect Created on both. | P1 |
| FR-DGM-395 | Ctrl+Shift+Insert, or "Paste > Image from Clipboard", shall paste a clipboard image (metafile) onto the diagram; "Paste > Image Asset" shall paste it as a new Image Asset Artifact. | Paste an image both ways. | P2 |
| FR-DGM-396 | "Paste Image as Element" shall paste a single non-editable image of the copied elements and their connectors enclosed in a System Boundary. | Copy elements, Paste Image as Element. | P2 |
| FR-DGM-397 | Dragging selected elements from one diagram to another where at least one is floating shall show a menu: Move to this diagram (Drag+Shift), Create link on this diagram (Drag+Alt), Copy as New Object(s) (Drag+Ctrl, via Paste as New), Instance (Object) and as New Child (Generalization, prompting for each name). | Drag between floating diagrams with each modifier. | P2 |
| FR-DGM-398 | Moved elements from a different Package shall show a label naming their Package when pasted. | Move an element from another Package. | P2 |
| FR-DGM-399 | Multiple dragged elements shall be processed individually so that one invalid element does not block the others; copying as instances or generalizations requires all selected elements to share type and stereotype; embedded elements move or copy only if selected with their parent. | Test with a mixed selection. | P2 |
| FR-DGM-400 | Ctrl+Shift+drag of an element shall create a duplicate of it on the diagram. | Ctrl+Shift+drag a Class. | P2 |
| FR-DGM-401 | The diagram background "Paste" menu shall offer Element(s) as Link, Element(s) as New, Image from Clipboard and Image Asset. | Inspect the menu. | P1 |
| FR-DGM-402 | Browser-level "Copy to Clipboard > Full Structure for Duplication" (Ctrl+Shift+C) and paste (Ctrl+V on a Package) shall duplicate elements with child elements and diagrams, suffixing "- Copy", "- Copy1" and so on for name clashes, keeping only connectors among copied elements. | Duplicate an element twice into the same Package. | P1 |
| FR-DGM-403 | "Convert Linked Element to Local Copy" shall replace a linked element on the diagram by a copy created in the diagram's Package, available only when element and diagram are in different Packages. | Convert a linked external element. | P2 |
| FR-DGM-404 | "Clone Element as New Version" and "Clone Element(s) as New Version" shall copy the element structure into the Browser as new elements after prompting for a version and a parent. | Clone an element. | P4 |
| FR-DGM-405 | "Save Selected Elements as Pattern" shall store the selection in a DiagramPattern Artifact for reuse. | Save and reuse a pattern. | P3 |
| FR-DGM-406 | The Default Tools toolbar equivalents of Cut, Copy and Paste shall act on diagram elements. | Use the toolbar commands. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Move Elements Between Diagrams", "Copy Elements Between Diagrams", "Move/Copy Elements To & From Floating Diagrams", "Copy Elements", "Make Linked Element a Local Copy", "Operations on Multiple Elements", "The Context Menu"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Panel", "Object Display Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 39. Deleting from the diagram versus from the model

Removing an element from a diagram never touches the model; deleting from the model removes it everywhere.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-407 | Delete or Ctrl+D, or "Delete <element name>" / "Delete selected elements", shall remove the selected elements from the diagram only, without confirmation. | Delete an element; it remains in the Browser. | P1 |
| FR-DGM-408 | Ctrl+Delete on selected diagram elements shall, after confirmation that also offers opening the Traceability window, delete them from the model and every diagram, with their properties, children and connectors. | Ctrl+Delete; confirm; the element is gone from all diagrams. | P1 |
| FR-DGM-409 | Deleting several elements from the model via the diagram shall use one confirmation; via the Browser the prompt shall offer Yes per element and "Yes to all". | Test both. | P1 |
| FR-DGM-410 | Diagram-only elements (Notes, Text, Hyperlinks, Diagram Links, Images, Boundaries, Navigation Cells) shall be held in an unnamed Annotation container per Package, visible in the Browser as three dots and brackets, reusable on other diagrams and surviving deletion of the diagrams that used them. | Add a Note; delete the diagram; the Note persists under the Annotation. | P1 |
| FR-DGM-411 | Deleting an element from a diagram shall be undoable; deleting from the model shall not. [unverified] | Delete from diagram, Ctrl+Z restores; delete from model, Ctrl+Z does not. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Delete Elements from Diagram and Model", "Annotations", "Undo Last Action"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 40. Element locking on a diagram

Elements can be locked against edits.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-412 | Without user security, "Lock Element" on the element context menu shall toggle a lock preventing edits of that element. | Lock an element; rename is refused. | P1 |
| FR-DGM-413 | With user security, the lock entry in the first context button menu and Ctrl+Shift+L shall open the element lock dialog. | Lock as user A; user B cannot edit. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Element Context Menu Operations", "The Context Buttons"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 41. Element appearance: default appearance versus local appearance

Appearance follows a precedence: Shape Script values, then local diagram appearance, then Default Appearance, then template, then global preferences.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-414 | "Appearance > Default Appearance" (F4 or Ctrl+Shift+E) shall open a dialog with Background Color, Border Color, Border Width (1 to 5), Font Style (opening a Font dialog without color), Font Color (name text only), Reset to defaults, Preview, OK and Cancel, applying to the element on every diagram. | Set red fill via F4; the element is red on two diagrams. | P1 |
| FR-DGM-415 | A Default Appearance border width equal to the model default shall keep tracking later changes of the model default until set to a non-default value. | Set the width equal to the default, change the default; the element follows. | P2 |
| FR-DGM-416 | Default Appearance shall apply to all selected elements at once. | Select three, F4, apply. | P1 |
| FR-DGM-417 | The Style tools (Set Font, Text Color, Fill Color, Line Color and Line Width 1 to 5) on the ribbon-equivalent Style panel, the paintbrush format toolbar and the right-click format toolbar shall set local appearance on the current diagram only, for elements (fill, border, text) and connectors (line color and width). | Set local blue fill on diagram A; diagram B unchanged. | P1 |
| FR-DGM-418 | Local appearance shall override Default Appearance; a Shape Script's fill and line settings shall override both. | Set default red and local blue; blue shows; apply a Shape Script with green fill; green shows. | P1 |
| FR-DGM-419 | "Reset Local Element Appearance" shall reset selected (or all) elements' local fill, line, font color and line width to their Default Appearance or global values. | Reset a locally styled element. | P1 |
| FR-DGM-420 | "Reset Default Element Appearance" shall reset Default Appearance of selected (or all) elements to the Standard Colors values, updating every diagram. | Reset a red default element. | P1 |
| FR-DGM-421 | "Set Local Appearance as Default" shall copy the local values of selected (or all) elements into their Default Appearance. | Set local blue as default; other diagrams turn blue. | P1 |
| FR-DGM-422 | "Get Style" shall copy the style of the selected object and "Apply Style" shall apply it to each subsequently selected object for which the style aspects apply (elements or connectors). | Copy a style and apply it to three objects. | P1 |
| FR-DGM-423 | A Style List shall hold named styles: Save as New Style, Save Style (update), Refresh List (back to Default Style) and Delete Current Style (objects using it keep their look). | Save a style named "Warning", apply it to two elements. | P2 |
| FR-DGM-424 | "Copy Appearance to Painter" shall load the element's default appearance into a painter, and "Paste Appearance" shall apply it to selected elements. | Copy and paste appearance. | P1 |
| FR-DGM-425 | The format toolbar shall support sampling an element's fill color and applying the sampled color to other elements. | Sample and apply. | P1 |
| FR-DGM-426 | Color pickers shall show a standard palette, a More Colors dialog with standard and custom tabs (HSL and RGB entry, eyedropper), the default color, the current custom color, and up to 16 project custom colors when "Show Project Custom Colors in Color Combo Boxes" is on; project custom colors shall be exportable to and importable from the model. | Define a custom color and use it on an element. | P1 |
| FR-DGM-427 | "Appearance > Set Font" shall open a Font dialog (font, style, size, underline, color list starting with Default then any Custom color, script, sample) for the selected elements; font and style apply to all text except the Note compartment, size applies to all text, and the dialog overrides Default Appearance fonts. | Set a bold 12 pt font on an element. | P1 |
| FR-DGM-428 | "Show Status Colors (All Diagrams)" shall draw status colors on Requirement, Change and Issue elements (and other configured types), and "Configure Status Colors" shall open the status type definitions. | Toggle status colors. | P2 |
| FR-DGM-429 | Diagram Legends with Auto Color shall override element and connector appearance dynamically on their diagram only, without changing stored appearance (see section 43). | Activate and deactivate a legend. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Set an Element's Default Appearance", "Set Element Font", "Changing Element Appearance", "Set Up Templates Package"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Layout Ribbon", "Diagram Panel", "Style Panel", "Standard Colors", "Create Custom Colors", "Get/Set Custom Project Colors", "Diagram Toolbar"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 42. Element images and alternative representations

Elements can be drawn as images, as rectangles, in Info View, and with their realized interfaces as lollipops.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-430 | "Appearance > Select Default Image" shall pick an Image Manager image as the element's image on all diagrams; "Select Alternate Image" (Ctrl+Shift+W) shall pick one for the current diagram only, overriding the default image; "--NONE--" shall remove an image. | Apply both and compare diagrams. | P2 |
| FR-DGM-431 | The Image Manager shall list images with a preview (Up and Down keys browse; double-click shows full size) and buttons View (Alt+V), Usage, Rename (with an impact warning), Add New From File (.bmp, .png, .emf, .wmf, .tga, .pcx, .jpg) or From Clipboard (Alt+A), Update Selected (Alt+U), Add Description, Convert to Image Asset, Delete (Alt+D, reporting usage count), Cancel and OK (Alt+O). | Import, rename, convert and delete an image. | P2 |
| FR-DGM-432 | Images shall be stored internally as PNG or metafile; images from deployed MDG Technologies shall be listed as "Technology::file" and also resolvable by short name, and shall not be convertible to Image Assets. | Inspect a technology image. | P2 |
| FR-DGM-433 | "Apply Image From Clipboard" shall apply a clipboard image as an alternate image and add it to the Image Library under an automatic name. | Paste an image onto an element. | P2 |
| FR-DGM-434 | "Select an Image Asset" shall pick an Image Asset element as the alternate image via a Select Element dialog filtered to Image Assets. | Apply an Image Asset. | P2 |
| FR-DGM-435 | "Show Name Under Image" and "Hide Name Under Image" shall toggle the name label under an imaged element. | Toggle. | P2 |
| FR-DGM-436 | Elements with Lifelines shall not accept alternate images. | Try on a Lifeline; the option is absent. | P2 |
| FR-DGM-437 | "Copy Image to Clipboard" on an element shall copy its rendered image. | Copy and paste into another application. | P2 |
| FR-DGM-438 | A custom diagram background shall be achievable by a Use Case page Boundary sent to bottom with an alternate image. | Build such a background. | P2 |
| FR-DGM-439 | An Image Asset on a diagram shall toggle between Artifact rendering and its owned image via "Show Owned Image"; its preview button shall show the image in a pannable pop-up; double-click shall open the image in the default external viewer. | Toggle and preview. | P2 |
| FR-DGM-440 | "Appearance > Use Rectangle Notation" (or the context button) shall draw shaped elements (Interface, Use Case, Actor and similar) as rectangles with compartments, with a keyword in guillemets or a corner icon, and shall toggle back via the same control or reciprocal options such as "Use Circle Notation" or "Use Actor Notation"; Shape Script elements shall disable it. | Toggle an Actor. | P1 |
| FR-DGM-441 | "Features > Show Realized Interfaces" on a Class shall draw each directly realized interface as a lollipop protruding from the Class's left side, applying to that element only. | Enable on a Class realizing two interfaces. | P2 |
| FR-DGM-442 | "Appearance > Enable Info View" shall render the element as a rounded rectangle split in two: name, type and stereotype at top left with a small native-shape icon at top right, and notes (italic, with ellipsis when truncated) in the lower half; it shall enforce a minimum size and restore the original size when turned off. | Enable Info View on a Table. | P2 |
| FR-DGM-443 | "Appearance > Info View Properties" shall choose shown properties (type, stereotype, Phase, Version, Status, Author, Priority for requirement types, notes), hide the icon, show the name in capitals, show Tagged Values and Maintenance compartments, and "Apply Element Color" to the icon. | Toggle each property. | P2 |
| FR-DGM-444 | Note elements shall offer appearance variants Standard, Memo, Memo (Style 2), Pin, Sticky and Paperclip; Memo styles shall list linked elements in an "Applies to:" field and allow hiding the Notelinks ("Advanced > Hide/Show attached links"). | Apply each style. | P2 |
| FR-DGM-445 | Diagram Frame elements shall offer "Diagram Frame Appearance" options, and Navigation Cells "Select Navigation Image". | Change a Navigation Cell image. | P2 |
| FR-DGM-446 | "Draw as Decision Table" (rules as columns or rows) and "Draw as Activity / Action" shall switch an Activity or Action between its shape and its decision table, auto-sized and not manually resizable. | Toggle on an Action with a decision table. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Using the Image Manager", "Changing Element Appearance", "Image Assets", "Create Custom Diagram Background", "Import Image Library", "Rectangle Notation", "Show Realized Interfaces of Class", "Info View Style", "Create Notes and Text", "Navigation Cells", "Element Context Menu Operations".

## 43. Diagram Legends

A Legend element explains colors and line styles and can apply them automatically.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-447 | A Diagram Legend shall be created from the Common Toolbox page or the UML Elements toolbar equivalent; it shall appear in the Browser but not in Package contents shown on diagrams. | Add a Legend; check the Browser. | P2 |
| FR-DGM-448 | The Legend dialog shall have: Name (default "Legend"), Apply auto color, Filter (element or connector property, or Tagged Value chosen globally or from a selected element, or a typed new tag), Applies to (type or <All>), Use numeric evaluation, Value, Display, Fill Color, Apply Fill, Line Color, Apply Line, Line Width (1 to 5), Apply width, New, Save, Delete, an item list with Hand Up and Hand Down, Style Options, OK and Cancel. | Create a legend with three items. | P2 |
| FR-DGM-449 | Values shall support "a..b" inclusive ranges, "<n", ">n", "=n" and "a:b:c" lists when numeric evaluation is on. | Color Phase "<4" elements. | P2 |
| FR-DGM-450 | With Apply auto color on, matching elements and connectors shall be recolored on the Legend's diagram only, reverting when the Legend is deactivated; Apply Fill, Apply Line and Apply width shall restrict which aspects are applied, for the whole Legend. | Deactivate the legend; colors revert. | P2 |
| FR-DGM-451 | Several auto-color Legends shall stack; when two act on the same aspect, the most recently created or highest Z-order Legend shall win. | Stack two legends on fill. | P2 |
| FR-DGM-452 | The Legend shall list element conventions first and connector conventions after a separator line. | Inspect a mixed legend. | P2 |
| FR-DGM-453 | Legend Style Options shall set heading size, font color, background and border color, with defaults from Standard Colors and a live preview. | Change style options. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Legends", "Create Legends", "Legend Properties", "Legend Key".

## 44. Diagram Layers

Layers are diagram-specific groupings of elements that can be shown, hidden or focused.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-454 | The Filters & Layers window Layers tab shall offer Create New Layer ("Layer n", checked, renamable), Add elements to layer, Filter by layer (fade elements not in the checked layer; click again to restore), Remove selected elements from layer, Clear all elements from layer, Delete layer, a master checkbox for all layers, and Help. | Exercise each command. | P2 |
| FR-DGM-455 | Clearing a layer checkbox shall hide its elements; connectors shall be hidden or faded when their source and/or target belongs to the affected layer. | Hide a layer; its elements and their connectors disappear. | P2 |
| FR-DGM-456 | Elements in a hidden layer shall not be selectable; a selected layer shall stay selected when focus leaves and returns to the diagram. | Try selecting a hidden element. | P2 |
| FR-DGM-457 | Layers shall be stored with and apply only to their diagram. | Open another diagram; the layers are absent. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Layers".

## 45. Diagram Filters and context filtering

Filters are model-wide rule sets applied per user to mute, hide or select diagram items.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-458 | Filters shall be stored in the model and visible to all users, while enabling a filter shall affect only the current user's view. | Create a filter as user A; user B sees it but is not affected until enabling it. | P2 |
| FR-DGM-459 | Creating a filter shall prompt for a name and open a Diagram Filter dialog with Active Filter Set Element, Connector or TagValue, a property list with a checkbox, Condition and Value per property. | Create an Element filter on Status not equal Approved. | P2 |
| FR-DGM-460 | Filter groups shall be creatable; filters in a group combine with AND by default, switchable to OR through "Set logical operator for Filter Grouping". | Create a group with two filters set to OR. | P2 |
| FR-DGM-461 | Filters shall be editable (double-click, Properties), renamable, copyable or movable between groups (cut, copy, paste), and deletable with confirmation; groups shall not be nested or moved. | Perform each operation. | P2 |
| FR-DGM-462 | The Filter Effect shall be one of Fade (non-matching items in a pale background tint), Gray Scale (pale gray), Hide (concealed) and Select (matching items selected with hatching). | Apply each effect. | P2 |
| FR-DGM-463 | Checking a filter shall apply it immediately and keep it applied to every diagram opened until unchecked; several filters may be combined; checking a group checks all its filters; "Reload Filters" shall disable all filters. | Leave a filter on and open other diagrams. | P2 |
| FR-DGM-464 | Element filters shall also apply to the Package Browser and Diagram List (Select having no effect there). | Apply a Hide filter to the Diagram List. | P3 |
| FR-DGM-465 | "Context Filtering" (Filters & Layers context menu or a Relationships filter) shall gray out every element not directly related to the clicked element, override Diagram Filters while on, apply across all open diagrams, clear with Esc, move within the related group with Tab, and move to the next element with arrow keys. | Enable; click an element; navigate with Tab. | P2 |
| FR-DGM-466 | Holding L on a selected element shall highlight its incoming and outgoing connectors in distinct colors. | Hold L. | P2 |
| FR-DGM-467 | A Show Direction helper shall color connectors of the selected element red for incoming and green for outgoing. | Enable and select an element. | P2 |
| FR-DGM-468 | A quick Filter panel shall offer filter types Filtering Off, Relationships, Hierarchy, Name / Alias, Alias, Author, DateCreated, DateModified, Difficulty, GenType, Filename, Keywords, Name, Notes, ObjectType, Phase, Version, Priority, RequirementType, Scope, Status, Stereotype, Selectable and Printable, an operator (contains, equal, not equal, range as applicable) and a value, muting non-matching elements. | Filter on Author equal "jane". | P2 |
| FR-DGM-469 | The Filters & Layers window shall be dockable and reachable via ribbon-equivalent commands and the shortcut sequence "A+1 > Diagram Filters". [unverified] | Open the window. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Filters", "Work With Diagram Filters", "Context Filter a Diagram", "Connect Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Filter Panel", "Helpers Panel", "Tools Panel".

## 46. Swimlanes

Swimlanes partition any diagram into vertical or horizontal bands with optional sub-lanes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-470 | A Swimlanes and Matrix dialog, Swimlanes tab, shall offer: Active (Swimlanes instead of Matrix), New, Orientation (Vertical or Horizontal), Line Color, Font Color, Font (overriding Font Color), Line Width (1, 2, 3), Locked, Show Names in Title Bar (vertical only), Bind Width to Lane, Bold Font, Hide Classifier, Hide Lines (only with Bind Width to Lane; shows only header cells), Hide Names, the lane list with Modify, Hand Up, Hand Down and Delete (with confirmation), OK and Cancel. | Create three vertical lanes. | P2 |
| FR-DGM-471 | A Swimlane Details dialog shall set lane Name, optional Classifier (or <none>) and Back Color, with lane backgrounds using the diagram background shading profile. | Set a classifier and color. | P2 |
| FR-DGM-472 | Swimlanes shall be resizable by dragging borders unless Locked; sub-lanes share their lane equally. | Drag a lane border. | P2 |
| FR-DGM-473 | With Bind Width to Lane on, elements shall resize with their lane width. | Widen a lane; contained elements widen. | P2 |
| FR-DGM-474 | The lane context menu shall offer Create sub lane, Copy sub lanes and Paste lane(s); the sub-lane menu shall offer Edit name, Delete lane (no prompt) and Copy Lane; sub-lanes reorder with Hand Up and Hand Down. | Create and copy sub-lanes. | P2 |
| FR-DGM-475 | Changes in the dialog shall take effect only on OK. | Cancel after edits; nothing changes. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Swimlanes", "Creating Sub-lanes", "Swimlane Details".

## 47. Swimlanes Matrix

A Matrix divides a diagram into cells by column and row headers.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-476 | The Matrix tab shall offer: Active, New, up to three Title fields per heading, Color, Font, Hidden (title text), Type (Heading, Column, Row), Back Color, Hide Item, Model Profiles selector (existing profile or Empty Profile), Model Profiles Save and Delete, Line Widths (1 to 3), Line Color, Lock, Matrix list (heading, then columns, then rows), Hand Up, Hand Down (respecting heading, column, row ordering), Save (without closing), Copy, Delete, OK and Cancel. | Build a 3x3 matrix and save it as a profile. | P2 |
| FR-DGM-477 | Only one Heading cell shall be allowed; intersection cells shall be transparent. | Try adding a second heading. | P2 |
| FR-DGM-478 | Dragging row and column borders shall resize them and shift contained elements, unless Ctrl is held; Lock shall prevent resizing. | Resize with and without Ctrl. | P2 |
| FR-DGM-479 | Applying a Matrix Profile shall replace the current matrix definition; profiles shall be transferable as reference data. | Apply a profile. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Swimlanes Matrix".

## 48. Roadmap, Kanban and grid-style diagram hooks

Roadmaps, Kanban and grid-style diagrams are diagram presentations whose full behavior is specified in other chapters; this chapter fixes the diagram-level entry points.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-480 | The diagram context menu "Roadmap" shall open Roadmap options: Enabled, Roadmap Title, Units (predefined and Custom), Show Unit Label (default on), Tick spacing, Timeline Start, Timeline End (disabled for Years, Quarterly, Months, Days), Scale, Marker offset and Ticks (Custom only), Roadmap Position (Top, Bottom, Top & Bottom), Timeline Height, Timeline Color, Line Color, Font, Lines at major intervals, Center marker labels and Use legend for phase colors. | Configure a quarterly roadmap. | P4 |
| FR-DGM-481 | The roadmap timeline shall stay visible while scrolling and appear on images and prints; changing tick spacing shall stretch elements to keep their alignment with time units. | Scroll and save an image. | P4 |
| FR-DGM-482 | With a legend-driven roadmap, each element shall show colored phase segments with draggable boundaries, and "Hide/Show Roadmap Segments" shall hide or show segments per element, neighbors absorbing hidden segments. | Hide one segment. | P4 |
| FR-DGM-483 | The diagram context menu "Kanban" shall open the Kanban dialog to define or convert a diagram to a Kanban board (content specified in the project management chapter). | Open the dialog. | P4 |
| FR-DGM-484 | Grid-style diagrams shall be enabled from Properties "Grid Style" (Enable, Disable, Edit), with a Grid Properties dialog for columns, grid lines, column headings, cell width, cell height and new-element placement by row or by column, and context menu items Show Grid Lines, Show Grid Headers, Edit Grid and Compact Grid. | Enable a 4-column grid; add elements; they fill cells. | P4 |
| FR-DGM-485 | Scriptlet elements shall run JavaScript with theDiagram, theElement and theInstance before display and on reload, in Z-order, changing only displayed copies (never the model); they shall offer Edit Script, Run Script and Debug Script, and grid functions GetObjectByGrid and GetElementByGrid using spreadsheet-style addresses. | Add a Scriptlet that recolors cell A2. | P4 |
| FR-DGM-486 | A "_scriptlet" attribute in a stereotype definition shall attach a Scriptlet to elements of that stereotype. | Define a stereotype scriptlet computing a tag. | P4 |
| FR-DGM-487 | "Clear all Checklists" on the diagram context menu shall clear every checked item in all Checklist Artifacts on the diagram; Checklist elements shall offer "Clear Checklist" and "Checklist Spacing". | Clear checklists. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Roadmap Diagrams", "Roadmap Diagram Options", "Grid-Style Diagrams", "Scriptlets", "Entry points and Multiple Scriplets", "Using Scriptlets in MDG Technologies", "The Context Menu", "Element Context Menu Operations".

## 49. Creating and selecting connectors

Connectors are drawn from the Toolbox, the Quick Linker or the keyboard, and selected for editing on the diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-488 | Choosing a connector item in the Toolbox and dragging from a source to a target element shall create the connector; while dragging, a hatched inner outline shall mark the element under the cursor. | Draw an Association with the Toolbox. | P1 |
| FR-DGM-489 | Pressing Shift while changing drag direction during connector creation shall insert a bend point at that position. | Draw a connector with two bends using Shift. | P1 |
| FR-DGM-490 | Dragging a connector item from a source element to empty space shall offer the Quick Linker element suggestions to create the target. | Drag a Dependency into empty space. | P1 |
| FR-DGM-491 | Selecting a source element and pressing F3 shall start a new connector of the same type as the last connector created. | Create one Association, select another Class, press F3, click the target. | P1 |
| FR-DGM-492 | The new connector guide line shall follow one of the preferences Exact placement (from the drag point to the cursor), Center to center, or Force perpendicular line (perpendicular between edges where possible, available with Exact placement); holding Ctrl during the drag shall toggle between perpendicular and exact. | Test each preference. | P2 |
| FR-DGM-493 | The default style of new connectors shall be set by a "Routing" preference with values Direct, Routed, Custom, Square and Rounded; the default line width by "Pen Width" (1 to 4 pixels). | Set Custom; new connectors are Custom Line. | P1 |
| FR-DGM-494 | With "Edit Connector on New" on, creating a connector shall immediately open its Properties dialog. | Toggle and create. | P1 |
| FR-DGM-495 | With "Association default = source --> target" on, new Associations shall be directed from source to target; otherwise undirected. | Toggle and create Associations. | P1 |
| FR-DGM-496 | With "Draw Aggregations Reversed" on, Aggregation and Composition shall be drawn by dragging from the whole to the part while still storing the part as source. | Toggle and draw an Aggregation. | P2 |
| FR-DGM-497 | With "Generalization link style Default = Tree" on, new Generalizations shall use the vertical tree style; otherwise Auto Routing. | Toggle and create Generalizations. | P2 |
| FR-DGM-498 | With "Show 'Override Operation' dialog on new connector" on, new Generalizations and Realizations to elements with overridable features shall open the Override Operations dialog. | Realize an Interface with operations. | P2 |
| FR-DGM-499 | Clicking a connector shall select it and show drag handles; double-click shall open its Properties dialog; with the Properties window open (Ctrl+2), clicking shall show its properties there. | Select and double-click a connector. | P1 |
| FR-DGM-500 | Right-clicking a connector shall show a context menu with sections: Specialize (when Add-Ins are installed), Properties (Properties, Advanced, Attach Note or Constraint), Type-specific items, Style and Appearance, Position, Type Information (Help) and Delete; right-clicking within 60 pixels of an end of a connector with roles shall add Source/Target Role, Multiplicity and Link to Element Feature. | Right-click mid and near an end. | P1 |
| FR-DGM-501 | Type-specific connector menu items shall include, where applicable: Locate in State Table and Set Value (Transitions), Find Triggers Associated, Queue Triggers in Simulation and Signal Triggers in Simulation, Find Association Class, Set Aggregation to Composite and Set Aggregation to Shared, and Find Items Conveyed (Information Flows). | Inspect menus on each connector kind. | P2 |
| FR-DGM-502 | A connector shall be creatable in the Browser through "Add > Create Link" or Insert then "Create Link", choosing Direction (Outgoing or Incoming), Link Type, target(s) and an optional target type filter. | Create a Dependency in the Browser; it appears on diagrams showing both ends. | P1 |
| FR-DGM-503 | When security is enabled, updating or deleting a connector shall require "Update Element" permission. | Remove the permission and try. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Toolbox", "Connect Elements", "Connector Management Options", "Connector Type-Specific Options", "Manage Connector Properties", "Create Connector in Browser Window", "Connector Tasks"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Connector Display Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 50. Connector line styles and bend points

Line styles control routing; Custom Line supports any number of way-points.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-504 | The connector "Line Style" menu shall offer Direct, Auto Routing, Custom Line, Bezier (only for Data Flow, Mind Mapping, State Flow, State Transition, Object Flow and Control Flow connectors), Tree Style Vertical, Tree Style Horizontal, Lateral Vertical, Lateral Horizontal, Orthogonal Square and Orthogonal Rounded. | Apply each style. | P1 |
| FR-DGM-505 | Direct shall draw a straight line between the elements, movable along the element borders to a limited extent. | Drag a Direct connector end along a border. | P1 |
| FR-DGM-506 | Auto Routing shall draw horizontal and vertical segments with 90-degree bends whose number and placement the user cannot set, and shall re-route as attached elements move. | Move an element; the route updates. | P1 |
| FR-DGM-507 | Custom Line shall allow any number of line points; Bezier shall draw a smooth curve; Tree styles shall draw a common trunk with fixed end points (one style vertical, one horizontal); Lateral styles shall draw a single right-angle bend with fixed end points; Orthogonal styles shall keep every segment horizontal or vertical with square or rounded corners and allow added line points. | Verify each style's geometry. | P1 |
| FR-DGM-508 | Ctrl+Shift+D, Ctrl+Shift+A, Ctrl+Shift+C and Ctrl+Shift+Z shall set the selected connector to Direct, Auto Routing, Custom and Bezier (where allowed) respectively. | Press each. | P1 |
| FR-DGM-509 | Multiple selected connectors shall accept a single Line Style change. | Select three connectors and set Orthogonal. | P1 |
| FR-DGM-510 | "Apply Line Style on Diagram" shall copy the selected connector's style to all diagram connectors of the same Type, of the same Subtype (including Type), or of the same Stereotype (including Type and Subtype); Subtype matching shall only work when the subtype was chosen explicitly at creation. | Reproduce the six-connector Aggregation example. | P2 |
| FR-DGM-511 | "Bend Line at Cursor" (Custom Line only) shall insert a line point at the cursor and "Straighten Line at Cursor" shall remove it; Ctrl+Q shall toggle between the two. | Add and remove points with Ctrl+Q. | P1 |
| FR-DGM-512 | Ctrl+click or Shift+click on a connector shall add a line point, and Ctrl+click on an existing point shall remove it. | Use both. | P1 |
| FR-DGM-513 | Pressing W with a connector selected shall add a way-point where the line style supports it. | Press W on a Custom connector. | P1 |
| FR-DGM-514 | Line points shall be draggable to reshape the connector. | Drag a point. | P1 |
| FR-DGM-515 | "Tidy Line Angles" shall nudge a Custom connector's segments into horizontal and vertical increments; an "Auto Tidy" preference shall do this automatically, with a "Tidy line gap" maximum adjustment in pixels. | Tidy an almost-orthogonal connector. | P2 |
| FR-DGM-516 | A "Perpendicular Lines" helper shall force adjusted connectors to vertical or horizontal positions, leaving unadjusted connectors as they are. | Enable and drag a connector. | P2 |
| FR-DGM-517 | "Suppress Line Segment" (Custom Line only) shall hide the right-clicked segment between two points, showing the connector name at both ends of the gap; "Show All Line Segments" shall restore it. | Suppress a segment crossing a page border and print across two pages. | P2 |
| FR-DGM-518 | When solid-line connectors cross, the later connector shall draw a jump (hoop) at the intersection unless "Enable Connector line jumps" is off. | Cross two connectors and toggle the preference. | P1 |
| FR-DGM-519 | Selecting and dragging a connector shall reposition it within limits that depend on its line style; pressing near one end shall give a different movement range. | Drag a connector body and near an end. | P1 |
| FR-DGM-520 | Generalizations in Tree Style shall keep branches conformant while root and child elements slide horizontally. | Slide a child; the tree adjusts. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Connector Style Options", "Connector Styles", "Arrange Connectors", "Tree Style Hierarchy"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Options", "Diagram Behavior Options", "Helpers Panel"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 51. Connector appearance and labels

Connector color, width and labels are formatted per diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-521 | "Appearance" on one or more selected connectors shall open a Connector Appearance dialog with Line Color and Line Thickness applied to all selected connectors on the diagram. | Recolor three connectors. | P1 |
| FR-DGM-522 | Right-clicking a connector shall show the format toolbar above the context menu for line color and width. | Use it. | P1 |
| FR-DGM-523 | Connector labels (name, stereotype, constraints, role names, multiplicities and similar) shall be draggable away from the connector and restorable to their initial position via "Default Position". | Drag a label; restore it. | P1 |
| FR-DGM-524 | The label context menu shall offer Edit Label (F2), Set Label Color, Hide Label, Bold, Label Rotation (horizontal default, vertical clockwise or anticlockwise; not available for stereotyped objects), Text Alignment (left, center, right), Direction (connector name label only: arrow toward source or target; not drawn when the label is empty or spaces), Default Position and Default Color. | Use each option. | P1 |
| FR-DGM-525 | In-place label editing shall bind each label to one connector field; Enter or leaving the editor saves, Esc cancels. | Edit a role name label. | P1 |
| FR-DGM-526 | "Visibility > Hide All Labels" shall toggle all labels of a connector, and "Visibility > Set Label Visibility" shall open a Label Visibility dialog with one checkbox per label. | Hide the multiplicity labels only. | P1 |
| FR-DGM-527 | Hidden element labels (embedded element names, run state, features shown as labels of imaged elements) shall be restored with "Appearance > Show Labels". | Hide and restore a Port name. | P2 |
| FR-DGM-528 | Opaque labels shall be configurable for Screen, Printing and other renditions, hiding the line or border beneath overlapping label text. | Enable opaque labels for Screen. | P2 |
| FR-DGM-529 | Connector preferences shall offer Shade Qualifier boxes, Suppress Qualifier boxes, Suppress Link Constraints, Show Uses arrowheads and Suppress "+" Role Scope; changes may require a reload. | Toggle each. | P2 |
| FR-DGM-530 | Connector Shadows On shall draw a shadow beneath connector lines and arrowheads. | Toggle. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Manage Object Labels", "Hide/Show Labels", "Connector Appearance Options", "Connector In-place Editing Options", "Show Uses Arrow Head"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Options", "Diagram Appearance Options", "Connector Display Options".

## 52. Connector visibility

Connectors can be hidden per diagram, hidden across diagrams, frozen, or deleted.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-531 | "Visibility > Hide Connector" shall hide the connector on the current diagram only. | Hide; other diagrams still show it. | P1 |
| FR-DGM-532 | Ctrl+Shift+I and "Set Visible Relationships" shall open a resizable Set Visible Relations dialog listing every connector between elements on the diagram, with checkboxes to show or hide each. | Hide two connectors via the dialog. | P1 |
| FR-DGM-533 | The element Properties dialog Links tab (or the Relationships window for elements without a Links tab) shall offer "Show Relation" and "Hide Relation" per connector for the current diagram. | Re-show a hidden connector from the Links tab. | P1 |
| FR-DGM-534 | "Visibility > Hide Connector in Other Diagrams" shall open a resizable Set Connector Visibility dialog listing every other diagram containing both ends, with a checkbox per diagram and a "Suppress All" button. | Hide a connector in two other diagrams. | P2 |
| FR-DGM-535 | "Delete Connector" shall open a Remove Connector dialog to hide the connector (same as Hide Connector, also hiding it in the Relationships window) or delete it from the model, with a "Don't ask again" option tied to the "Prompt on connector deletes" preference; without the prompt the last choice is reused. | Delete with each option; re-enable the prompt. | P1 |
| FR-DGM-536 | Freeze Visible shall stop connectors created later between diagram elements on other diagrams from appearing on this diagram until it is cleared and the diagram reloaded, while still allowing connectors to be drawn on this diagram; it has no effect on Sequence diagrams. | Freeze, add a relation elsewhere, reload; it is absent. | P2 |
| FR-DGM-537 | Hidden connectors shall be recoverable from the Layout ribbon Diagram panel equivalent (Set Visible Relationships). | Recover a hidden connector. | P1 |
| FR-DGM-538 | The Relationships window (Ctrl+Shift+2) shall list relationships of the selected element including those not shown, and offer "Place Related Element in Diagram" for related elements absent from the diagram, placed where the user clicks. | Place a related element. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Connector Appearance Options", "Relationship Visibility", "Freeze Visible Connectors", "Hide/Show Connectors", "Delete Connectors", "Locate Related Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Connector Display Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 53. Connector ends, direction and type

Connector ends can be reattached, pinned, reversed and retyped without recreating the connector.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-539 | Dragging a selected connector's end handle onto another element shall reattach that end, with a dotted preview and hatched target outline, the change applying only on release. | Move a target end to another Class. | P1 |
| FR-DGM-540 | "Advanced > Set Source and Target" shall open a dialog with From Element and To Element lists to change either end; on Sequence diagrams this changes message scope. | Change a message's target Lifeline. | P1 |
| FR-DGM-541 | "Pin End(s)" shall pin the start, the end or both ends to their current positions on the elements, with an option to unpin both; switching to an incompatible style (such as Tree) shall unpin. | Pin the start; move the element; the attachment point stays. | P2 |
| FR-DGM-542 | "Reverse Direction" (also under "Connection Detail") shall swap source and target while keeping the direction setting. | Reverse a Generalization; the arrowhead moves. | P1 |
| FR-DGM-543 | "Change Direction" shall set the direction to Unspecified, Source -> Destination, Destination -> Source or Bi-Directional without changing the ends. | Set Bi-Directional. | P1 |
| FR-DGM-544 | "Advanced > Change Type" shall open a dialog listing the connector types valid for the source and target, and apply the chosen type. | Change an Association to a Dependency. | P1 |
| FR-DGM-545 | The Advanced menu shall also offer Specialize Associations, Information Items Conveyed, Information Flows Realized, Generalization Set (New), Dependency Stereotypes (for Dependency, Trace, Role Binding, Occurrence, Represents) and Extension Points (set and show or hide the extension point Note on Extend connectors). | Use each item on applicable connectors. | P2 |
| FR-DGM-546 | A Generalization Set dialog shall set Name, Power Type, Is Covering ({complete} label), Is Disjoint ({disjoint} label) and member Generalizations. | Create a covering, disjoint set. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Advanced Connector Management Options", "Connector Style Options", "Change the Source or Target Element", "Reverse Connector", "Change Connector Type", "Creating Generalization Sets", "Set Association Specializations", "Change Sequence Message Scope".

## 54. Connecting to element features

Connector ends can attach to specific attributes, operations or receptions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-547 | "Link to Element Feature" on a connector end with roles shall open a dialog with Feature Type (Attribute, Operation, None) and a Feature list; the chosen feature shall be marked by a bracket at the connector end beside the feature. | Link an Association end to an attribute. | P2 |
| FR-DGM-548 | The feature link shall be removed by setting Feature Type to None, deleting the feature, changing to a roleless connector type or reattaching to an element without the feature; reversing direction shall keep it. | Test each removal path. | P2 |
| FR-DGM-549 | Link to Element Feature shall not be offered for self connectors. | Right-click a reflexive connector end. | P2 |
| FR-DGM-550 | With "Show Feature Linker" on, highlighting a feature, name or reception shall show a Feature Quick Linker icon; dragging it to an element or a feature and releasing shall offer valid relationship types and create a connector with bracketed anchored feature ends. | Link two attributes with Abstraction. | P2 |
| FR-DGM-551 | Selecting exactly two elements and choosing "Show Elements Matrix" shall open a Feature Matrix with fixed Source and Target, Type filters (<All>, Attributes, Operations, Receptions), Link Type, Direction (Source -> Target, Target -> Source, Both), Refresh and Options (save profile, export data, refine display); only the first two selected elements are used. | Open on two Classes; create a link in a cell. | P3 |
| FR-DGM-552 | Relationships shall be creatable in one or several Feature Matrix cells selected with Ctrl or Shift. | Create three links at once. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Connect to Element Feature", "Feature Quick Linker", "The Feature Matrix".

## 55. Connectors on connectors and notes on connectors

Connectors can attach to other connectors, and Notes or Constraints can annotate connectors.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-553 | A connector shall be able to start and/or end on another connector (connector to connector, element to connector, connector to element), with a circle symbol marking the attachment and no limit on the number of attached connectors. | Draw a Trace from a connector to a Requirement. | P2 |
| FR-DGM-554 | Connector-to-connector links shall be creatable from the Toolbox or from the connector's mid-point Quick Linker arrow. | Use both methods. | P2 |
| FR-DGM-555 | "Attach Note or Constraint" shall open a Link Relations dialog to choose Note or Constraint and the participating connectors, then a Note dialog for the text; constraints shall render with braces. | Attach a constraint to two connectors. | P1 |
| FR-DGM-556 | A Note element shall offer "Set Attached Links" (attach to one or more connectors), "Link to Connector Constraints", "Link to Connector Notes" and "Link to Connector Tagged Values", making the Note show the corresponding connector data. | Link a Note to connector notes and edit the connector notes. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Connect to a Connector", "Add a Note to a Connector", "Advanced Operations on Elements".

## 56. Feature and compartment visibility per element

Per-element visibility overrides the diagram's Features and Elements tab settings for that element on that diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-557 | "Compartment Visibility" (Ctrl+Shift+Y) shall open a dialog for the selected elements with Attribute Visibility and Operation Visibility scope checkboxes, a Custom button, When Resizing Elements options, Runstate (hide), Hide Stereotyped Features, Show Element Compartments and Element Notes, applying to the current diagram only. | Hide private attributes on one element only. | P1 |
| FR-DGM-558 | The Custom button shall open "Show Features in Diagram", switchable to "Suppress Features in Diagram", with Attributes or Operations radio buttons, a Filter by scope list, per-feature checkboxes, All and None. | Hide two specific operations. | P1 |
| FR-DGM-559 | Hide Stereotyped Features shall accept a case-sensitive, comma-separated list of feature stereotypes to hide. | Hide "property" stereotyped features. | P2 |
| FR-DGM-560 | Show Element Compartments shall offer the compartments of section 9 (including inherited variants and custom compartments such as SysML Ports, Parts and Flow Ports); inherited features shall merge all generalized parents and realized interfaces, omitting parent features redefined in the child. | Show inherited operations of a child Class. | P1 |
| FR-DGM-561 | Element Notes shall show the element notes in an unlabelled compartment limited to a Maximum number of characters (default 1000). | Show notes with a 200-character limit. | P1 |
| FR-DGM-562 | The Tags compartment shall list non-empty Tagged Values; with Fully Qualified Tags on it shall show "<Profile>::<Stereotype>::<Tag>=<Value>"; duplicate tags shall be hidden unless "Show Duplicate Tags" is on. | Inspect a BPMN element's tags. | P2 |
| FR-DGM-563 | The Resources compartment shall show active and completed allocations; Discussions and Reviews compartments shall show the first two lines of each open topic. | Show the Discussions compartment. | P4 |
| FR-DGM-564 | A Structure Compartment shall appear on elements with child elements such as Parts and Classes and shall contain them; a model option shall enable or disable Structure Compartments for the whole model. | Add a Part to a Block; it appears inside the compartment. | P2 |
| FR-DGM-565 | Compartments shall not be shown on elements drawn by Shape Scripts (for example ArchiMate or BPMN), and shall require rectangle notation on elements that do not default to it. | Try on a BPMN Activity. | P2 |
| FR-DGM-566 | Element display preferences shall include Group Operations by Stereotype, Group Attributes by Stereotype, Sort Features Alphabetically (after reload), Hide private inherited features, Show State Compartment, Highlight {abstract} elements, Show stereotype icon for requirements (E, C, I letters) and Show invoked Activity name (SysML and UML separately). | Toggle each preference and reload. | P2 |
| FR-DGM-567 | "Features > Interaction Points", "Features > Parts / Properties" and the Connection Points tab shall show a Visible checkbox per structural element controlling its visibility on the current diagram, with All, None and Show Owned/Inherited. | Hide a Port on one diagram. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Feature Visibility", "Compartments", "Manage Structural Elements", "Diagram Properties - Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Object Display Options".

## 57. In-place editing of features on the diagram

Attributes, operations, parameters and compartment items are edited directly on the diagram with keyboard flow.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-568 | Clicking an element and then one of its items shall highlight the item line in a lighter shade (default white) as the in-place selection. | Click an attribute. | P1 |
| FR-DGM-569 | The item context menu (also Shift+F10) shall offer Extensions, Edit Selected (F2), Insert New After Selected (Insert), View Properties (Enter), Find in Project Browser, Open in Specification Manager (sub-Package items), Add Attribute (Ctrl+Shift+F9), Add Operation (Ctrl+Shift+F10), Add Other (Ctrl+F11), Delete Selected from Model (Delete), View Source code (F12), Visual Analyzer breakpoints and markers, Set Type (Ctrl+L), Navigate Diagram Selection (Ctrl+Shift+arrow) and Highlight Element (Shift+Enter). | Use each item. | P1 |
| FR-DGM-570 | While editing an item: Enter shall accept; Ctrl+Enter shall accept and open a new item slot; Esc shall abort; Tab and Shift+Tab shall move between segments of the feature definition; Ctrl+Space shall show an autocompletion list of classifiers; Ctrl+Shift+Space shall open the Select <Item> dialog. | Type a full attribute with Tab, Ctrl+Space and Ctrl+Enter. | P1 |
| FR-DGM-571 | Typing "+", "-", "~" or "#" in the scope position shall set Public, Private, Package or Protected scope. | Change an attribute to "#". | P1 |
| FR-DGM-572 | Typing a stereotype or a comma-separated list of stereotypes in guillemets before the name shall set the feature stereotypes. | Type a stereotyped attribute. | P1 |
| FR-DGM-573 | Right-clicking an attribute's name while editing shall offer static, fixed and Goto Definition (opening the classifier properties, or reporting a raw data type). | Mark an attribute static. | P2 |
| FR-DGM-574 | Right-clicking a parameter data type while editing an operation shall offer static, isquery, abstract, fixed and Goto Definition (reporting raw or undefined types), and parameter kinds (in), (inout) and (out). | Set a parameter to inout. | P2 |
| FR-DGM-575 | Operation parameters shall be addable in place as "name: Type" inside the brackets, with the type completed by Ctrl+Space, Ctrl+Shift+Space or the context option "Insert Classifier". | Add a parameter. | P1 |
| FR-DGM-576 | Items in custom compartments (for example SysML Parts and Ports) shall be editable in place and offer Set Type. | Rename a Part in place. | P2 |
| FR-DGM-577 | "Add Other" (Ctrl+F11) on a highlighted element name shall open an Insert Feature dialog for Maintenance features, Project features (Decision, Event, Risk, Metric, Effort) and Testing features (Unit, Integration, System, Acceptance, Inspection, Scenario), each with Apply and New for repeated entry; the matching compartments must be enabled to see them. | Add a Risk and a Unit test. | P4 |
| FR-DGM-578 | If the edited item is off-screen when a keyboard command is used, the diagram shall scroll to show the whole element. | Scroll the element half off-screen and press F2. | P1 |
| FR-DGM-579 | Feature hotkeys on a diagram shall open related windows: O (Features window Operations tab, operation selected), A (Attributes tab, attribute selected), F10 (Attributes tab), Shift+Enter (Operations tab), Ctrl+5 (Features window), Ctrl+Shift+R (Set Property Values or Override Attribute Initializers), Ctrl+Shift+S (Set Object State). [unverified] | Press each with an applicable selection. | P2 |
| FR-DGM-580 | Right-clicking a highlighted feature shall offer "Create Linked Note", creating a Note that mirrors the feature's notes and cannot be edited directly; "Advanced > Unlink from Element Feature" or setting Feature Type to None shall unlink it. | Create a linked note for an attribute. | P2 |
| FR-DGM-581 | Dragging attributes or operations (multi-selected with Ctrl or Shift) from one element to another in the Browser shall move them. | Move two attributes. | P1 |
| FR-DGM-582 | Dragging a feature from one element to another directly on the diagram shall move it between the elements. [unverified] | Drag an attribute between Classes on a diagram. | P2 |
| FR-DGM-583 | When "Warn about spaces in class names" is on, entering a Class, attribute or operation name with spaces shall show a warning. | Type "my attr". | P2 |
| FR-DGM-584 | When "Highlight References" is on, parameters passed by reference shall show the configured reference characters as a prefix or suffix. | Enable with "&" suffix. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "In-place Editing Options", "In-place Editing Tasks", "Edit Element Item Name", "Edit Feature Stereotype", "Edit Feature Scope", "Edit Attribute Keyword", "Edit Operation Parameter Keyword", "Edit Parameter Kind", "Edit Custom Compartment", "Insert New Feature", "Insert Operation Parameter", "Insert Maintenance Feature", "Insert Project Features", "Insert Testing Features", "Link Note to Internal Documentation", "Move Features Between Elements", "Advanced Operations on Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Object Display Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 58. Composite elements and child diagrams

Elements can own child diagrams that are navigated to and optionally drawn inside the element.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-585 | "New Child Diagram" on an element shall offer composite diagram creation and display options, behavior-creating options for classifiers (Activity, Interaction, StateMachine, Rule Flow), type-specific child diagram types and a "New Diagram" option. | Create a composite child diagram for a Class. | P1 |
| FR-DGM-586 | A composite element shall show a small composite icon at its bottom right, and its child diagram node shall carry a composite indicator in the Browser. | Inspect both. | P1 |
| FR-DGM-587 | Double-click or "=" on a composite element shall open its child diagram (in a new tab, or in place with concise navigation). | Open the child. | P1 |
| FR-DGM-588 | "Select Composite Diagram" shall assign any existing diagram as the composite's child via a Select Classifier browser, without moving or changing that diagram's icon. | Assign another diagram. | P2 |
| FR-DGM-589 | The composite preview button or Backslash shall show the child diagram in a floating pop-up. | Press Backslash on a composite. | P2 |
| FR-DGM-590 | "Show Composite Diagram in Frame" shall replace the element by a frame containing the child diagram, sized to contain it (enlargeable, not shrinkable below it); technologies such as SysML may qualify the frame label; technologies such as ArchiMate disable the option. | Show a child in a frame. | P2 |
| FR-DGM-591 | "Show Composite Diagram in Compartment" shall add a compartment showing the child diagram with the same sizing rule; disabled where the technology forbids compartments. | Show a child in a compartment. | P2 |
| FR-DGM-592 | Selecting a different child diagram shall clear frame or compartment display settings. | Change the child; the frame setting resets. | P2 |
| FR-DGM-593 | Structural elements (ActivityParameter, RequiredInterface, ActionPin, Port, EntryPoint, ExpansionNode, ObjectNode, ProvidedInterface, ExitPoint, Part) shall be placeable on a composite's child diagram by dropping the composite element onto its own child diagram as a Link, showing it in a frame, saving and reloading, then populating the frame. | Follow the procedure; Ports attach to the frame. | P2 |
| FR-DGM-594 | Composite and owned diagrams shown as frames on SysML diagrams shall auto-resize to the diagram bounds when non-selectable, growing but not shrinking below their default size. | Add elements beyond the frame. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Composite Elements", "Show Structural Elements In Composite Diagram", "Add Diagram Links to Diagrams", "The Context Menu".

## 59. Hyperlink elements and diagram links

Hyperlink elements on diagrams open model items, files, web pages and commands.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-595 | A Hyperlink element shall be created from the Common Toolbox page or the UML Elements toolbar equivalent, with its text typed directly on the diagram and its target set by double-click in a Hyperlink Details dialog; afterwards double-click shall follow the link and "Properties" shall edit it. | Create and follow a web link. | P1 |
| FR-DGM-596 | Hyperlink Details shall support target types: Attribute, Browse for File (source path), Element Image, Diagram, Diagram Image, EA Command (with technology and parameters), Element, File (default; open for edit or view), Help, Image Manager, Learning Center, Matrix (profile), Operation, Package, Search (model search), SimRun, Team Document and Web Site. | Create one link of each type. | P2 |
| FR-DGM-597 | Link text shall be held in the Alias field, except for target types such as Diagram where it is read from Notes and Alias is disabled. | Create a Diagram link; Alias is disabled. | P2 |
| FR-DGM-598 | Diagram and Help hyperlinks shall use distinct icons from the standard Hyperlink icon. | Compare icons. | P1 |
| FR-DGM-599 | Following a link to an element, attribute, operation or Package shall highlight it in the Browser; to a diagram shall open it; to a file shall open it; to a web site shall open a browser window; to a search shall run it; to a matrix profile shall open the Relationship Matrix. | Follow each type. | P2 |
| FR-DGM-600 | A Hyperlink Action shall be created by dropping an Action, choosing Other and kind Hyperlink, then "Advanced > Set Hyperlink". | Create one. | P2 |
| FR-DGM-601 | Hovering over a hyperlink to an element or Image Asset shall show buttons to open Properties, find in diagrams, find in the Browser and open the Linked Document; Ctrl+click on an Image Asset link shall open the image externally. | Hover a link. | P2 |
| FR-DGM-602 | Navigation Cells shall open their diagram by double-click (new tab), by the corner icon (floating preview), by context menu "Open > In New Tab" or "Open > In Current View", by "=" when selectable, and by the preview button when selectable. | Use each method. | P2 |
| FR-DGM-603 | Navigation Cells shall add the NavigationCell stereotype and its Shape Script to the model for backward compatibility. | Create a cell; the stereotype exists. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Hyperlinks", "Hyperlink Target Objects", "Add Diagram Links to Diagrams", "Navigation Cells", "Image Assets".

## 60. Virtual connector ends and bookmarks

Virtual ends show an element several times on one diagram; bookmarks mark elements visibly.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-604 | "Virtualize Connector End > Target" or "> Source" shall replace the end element on that connector with a simple rectangle showing the element name in the element fill color, placed on the last (target) or first (source) waypoint, creating a waypoint and switching to Custom Line as needed. | Virtualize a target end. | P2 |
| FR-DGM-605 | Both ends of one connector shall not be virtualizable; selecting the option again shall remove the virtual end and restore the full connector. | Toggle the virtual end. | P2 |
| FR-DGM-606 | Properties edited through a virtual end shall change the original element; appearance changes other than fill color shall not affect virtual ends. | Rename via a virtual end. | P2 |
| FR-DGM-607 | Virtual ends shall appear in prints, report images and diagram copies, but not in lists of model structure, and shall be specific to their diagram. | Copy the diagram; add a virtual end to the copy; the original is unchanged. | P2 |
| FR-DGM-608 | Shift+Space shall bookmark the selected element with a red marker. | Press Shift+Space. | P2 |
| FR-DGM-609 | "Set Bookmark Value" shall open a Set Bookmark dialog with Enable Bookmark and a numeric or text value displayed in a red circle or ellipse above the element; it shall apply to all selected elements. | Bookmark three elements with "1". | P2 |
| FR-DGM-610 | "Show All Bookmark Values" and "Hide All Bookmark Values" on the diagram context menu shall reveal or hide all bookmarks. | Toggle. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Virtual Connector Ends - Represent One Element Several Times on a Diagram", "Element Context Menu Operations", "The Context Menu", "Operations on Multiple Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Diagram Shortcuts".

## 61. Notes and Text elements

Notes and Text annotate diagrams and can be connected to elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-611 | Note (bordered, filled, folded corner) and Text (no border or fill) elements shall be creatable from the Common page, from "New Child Element > Attach Note" on an element, from the Quick Linker "Common > Note" and from the UML Elements toolbar equivalent. | Create each. | P1 |
| FR-DGM-612 | After creating a Note or Text with "Edit Object On New" off, the Notes window shall open for its text; with it on, a Notes Properties dialog shall open; both shall support the Notes formatting toolbar. | Create with each setting. | P1 |
| FR-DGM-613 | Notes shall connect to one or more elements or connectors through Notelinks. | Link a Note to two elements. | P1 |
| FR-DGM-614 | "Italic Note Element text" shall render Note, Text and Notes compartment text in italics immediately. | Toggle. | P2 |
| FR-DGM-615 | "New Child Element" on an element shall attach structural children (Port, Part, Activity Parameter and similar) or annotation elements (Note, Constraint, Rationale, Problem). | Attach a Rationale. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Create Notes and Text", "Element Context Menu Operations"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Appearance Options".

## 62. Insert Related Elements

Related elements are pulled onto a diagram by criteria.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-616 | "Insert Related Elements" on a selected element (also from Relation Matrix headers) shall open a dialog with Connector types and Element types checklists, Link Direction (incoming, outgoing, <All>), Limit to Namespace (Package or <None>), Find relationships to levels 1 to 5, Refresh, a result list (depth, name, Package, already on diagram) with grouping, per-item checkboxes, All, small Clear, large Clear, Layout Diagram when complete, OK and Cancel. | Insert level-2 related Classes. | P1 |
| FR-DGM-617 | "Layout Diagram when complete" shall apply the Digraph layout after insertion and have no effect when nothing is inserted. | Insert with layout. | P1 |
| FR-DGM-618 | Inserting an edge-mounted element (Port, exposed Interface) shall also insert its parent element if absent. | Insert a related Port. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Insert Related Elements", "Element Context Menu Operations", "Diagram Relation Matrix".

## 63. Automatic layout: Layout Tools

The Layout Tools window applies one of the layout algorithms to the selection or the whole diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-619 | The Layout Tools window shall be opened from an "Open Diagram Layout Tools" command and from the toolbar context menu, and shall offer a layout selector (Circle, Ellipse, Box, Per Page, Digraph, Spring, Neaten, Converge/Diverge, Fan Relations, Auto Route, and layout chains), type-specific option fields, Apply, Undo and a Layout Chains editor button. | Open the window. | P2 |
| FR-DGM-620 | A layout shall apply to the selected elements (Ctrl, Shift or marquee selection) or, with no selection, to all diagram elements, except where documented otherwise. | Apply Box to three of ten elements. | P2 |
| FR-DGM-621 | "Layout Selected Elements" on the multiple-selection context menu shall open the layout choices for the selection. | Use it. | P2 |
| FR-DGM-622 | Each layout shall also be applicable directly with its stored settings from a menu listing the predefined layouts, plus "Apply Default Layout" which applies the default Digraph layout ignoring adjusted settings, while the menu's "Digraph" entry applies the adjusted settings. | Adjust Digraph, apply both entries, compare. | P2 |
| FR-DGM-623 | Circle and Ellipse layouts shall use the largest horizontal and vertical element extents for the arc radius and offer Sort By (None, Area Ascending, Area Descending, Name Ascending, Name Descending, Element Type), Placement (Top to Bottom zig-zag or Circular clockwise) and Center focused element (the last-selected element at the center). | Apply each placement. | P2 |
| FR-DGM-624 | Box layout shall arrange elements in a grid with Sort By, Padding (px) and distribution Automatically (columns from the square root of the count, so 16 elements form 4x4 and 5 to 9 elements use three columns) or Specify (Columns). | Apply Box to 7 elements. | P2 |
| FR-DGM-625 | Per Page layout shall divide each page into cells with Sort By, Padding (px), distribution Automatically (from the largest element extents) or Specify (Rows, Columns), Center Elements (otherwise top-left of the cell) and Start Page (pages numbered left to right from the top left). | Apply Per Page with 2x2 cells. | P2 |
| FR-DGM-626 | Digraph layout shall arrange elements as a directed graph emphasizing hierarchy with directed connectors pointing toward one edge, behaving like the classic Layout Diagram (section 65). | Apply Digraph. | P1 |
| FR-DGM-627 | Spring layout shall use a force-directed model (elements repel, connectors attract) with Iterations and "Scale to prevent overlap" (scaling positions, not sizes, until no overlap). | Apply Spring with 200 iterations. | P2 |
| FR-DGM-628 | Neaten layout shall pull roughly aligned elements into rows and columns with Threshold (px), Column Snap (Left, Center, Right) and Row Snap (Top, Center, Bottom). | Apply Neaten. | P2 |
| FR-DGM-629 | Converge/Diverge layout shall move elements toward or away from the center of their bounding rectangle by Amount (%) of their current distance, preserving angles of connectors with waypoints. | Converge by 20%. | P2 |
| FR-DGM-630 | Fan Relations layout shall require exactly one selected element and arrange its Incoming Nodes or Outgoing Nodes along the chosen Fan Edge (Left, Right, Top, Bottom) with Sort By and Padding (px). | Fan outgoing nodes to the right. | P2 |
| FR-DGM-631 | Auto Route layout shall route connectors orthogonally between the selected elements, seeking the shortest path while minimizing crossings, without moving elements, with Cell Size (px) and Element Margin (px). | Auto Route a tangled diagram. | P2 |
| FR-DGM-632 | Nested elements shall remain inside their parents under every layout. | Apply Circle to elements with children. | P2 |
| FR-DGM-633 | Layout results shall be undoable with the window's Undo button and with Ctrl+Z. | Undo a layout. | P2 |
| FR-DGM-634 | Given identical input, each layout shall produce the same element positions as EA 17.2 to within one grid unit, so that layouts are visually identical. [unverified] | Compare against reference diagrams laid out in EA. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Layout Diagrams", "Circular/Elliptical Layout", "Box Layout", "Per Page Layout", "Digraph Layout", "Spring Layout", "Neaten Layout", "Converge/Diverge Layout", "Fan Relations Layout", "Auto Route Layout", "The Context Buttons"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Tools Panel".

## 64. Layout chains

Layouts are chained into named sequences applied in order.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-635 | The system shall provide predefined layout chains and a Layout Chains dialog to create (New Chain), select, rename, delete (Delete Chain), add layouts from an Existing Layouts list, remove layouts, reorder them, rename layout entries, set each entry's parameters by double-click, and Save Chains; closing with unsaved changes shall warn. | Create a chain Box, Neaten, Auto Route. | P2 |
| FR-DGM-636 | Running a chain shall apply its layouts in order with their chain-specific parameters regardless of the standalone layout settings. | Run the chain. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Chain Diagram Layouts".

## 65. Classic automatic diagram layout

The classic Layout Diagram command lays out the whole diagram as a layered graph.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-637 | A "Layout Diagram" command (Diagram toolbar) shall lay out the entire diagram using the stored layout options, for every diagram type except Timing and Interaction Overview (and the toolbar command is not offered on behavioral diagrams). | Lay out a Class diagram; try a Timing diagram; refused. | P1 |
| FR-DGM-638 | The Diagram Layout Options dialog (from "Set Layout Style") shall offer Cycle Remove (Greedy, Depth First Search), Crossing Reduction (Iterations, where more than 8 rarely helps; Aggressive), Layering (Longest Path Sink, Longest Path Source, Optimal Link Length), Layout (Layer Spacing and Column Spacing in logical units), Initialize Indices (Naive, Depth First Search Outward, Depth First Search Inward), Direction (Up, Down, Left, Right), Set as Project Default and OK. | Set each option and lay out. | P1 |
| FR-DGM-639 | "Set as Project Default" shall make the options the default for all diagrams, replacing earlier defaults. | Set and lay out another diagram. | P2 |
| FR-DGM-640 | The "Layout uses all relations" preference shall decide whether Associations are considered by Digraph and classic layouts (connectors are still drawn either way). | Toggle and compare. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Lay Out a Diagram Automatically", "Digraph Layout"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Behavior Options", "Diagram Toolbar".

## 66. Diagram image output

Diagrams are copied to the clipboard or saved as image files.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-641 | Ctrl+B ("Save to Clipboard") shall copy an image of the diagram to the system clipboard, in bitmap or metafile format according to the "Clipboard Format" preference. | Paste into a word processor. | P1 |
| FR-DGM-642 | Ctrl+T ("Save to File") shall open a Save As Image dialog with folder, file name and type: Windows bitmap (BMP), GIF, Windows Enhanced Metafile (EMF), Windows Placeable Metafile (WMF), PNG, JPG, TGA and SVG. | Save in each format. | P1 |
| FR-DGM-643 | Saved images shall be clipped to the smallest rectangle enclosing all diagram content. | Save a diagram with content in one corner. | P1 |
| FR-DGM-644 | Bitmap images saved to file shall be scaled by "Scale Saved Bitmaps to" (100% to 400%, default 137%), mirrored by a "Scale Image" menu; "Apply scale to clipboard" shall apply it to bitmap clipboard images; metafile and other formats shall not be scaled. | Save a BMP at 200%; dimensions double relative to 100%. | P1 |
| FR-DGM-645 | An "Image Memory Limit" (default 48 MB) shall scale down report and file images that would exceed it. | Lower the limit; save a large diagram; it is scaled. | P2 |
| FR-DGM-646 | "Diagram Frames" preferences shall add a labeled frame around images saved to disk, printed, or copied to the clipboard, each independently; SysML diagrams showing their own frame shall ignore these. | Enable for disk; save; a frame surrounds the image. | P1 |
| FR-DGM-647 | Background tiles shall be included in saved images and copies but not in generated documents; with "Use Dark Theme Style", the diagram background color shall be used when saving or copying images. | Save with a tile. | P2 |
| FR-DGM-648 | Non-printable elements and their connectors shall be omitted from saved and copied images. | Mark a Note non-printable and save. | P1 |
| FR-DGM-649 | Saved images shall render identically to the on-screen diagram at the chosen scale, excluding selection decorations, handles and context buttons. | Compare a saved PNG with a screenshot. | P1 |
| FR-DGM-650 | "Document with background color" and "HTML Report with background color" preferences shall use the theme background in generated document and HTML images instead of white. | Enable and generate. | P3 |
| FR-DGM-651 | The element context menu "Copy/Paste > Copy Image to Clipboard" shall copy the image of a single element. | Copy one element's image. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Save Diagram Image to File", "Copy Image to Clipboard", "Element Context Menu Operations"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Image Panel", "Diagram Options", "Diagram Gradients and Background", "Standard Colors", "Diagram Appearance Options"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 67. Printing, print preview, page setup and PDF

Diagrams print with page setup, scaling, headers, footers and watermarks.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-652 | Ctrl+P and "Print" shall open the system Print dialog to choose printer, settings and copies for the active diagram. | Print a diagram. | P3 |
| FR-DGM-653 | "Print Setup" shall configure the default printer. | Open Print Setup. | P3 |
| FR-DGM-654 | Print Preview shall show two pages initially without a scroll bar, toggle between one-page and two-page display, page forward and back, show up to ten pages at once with a scroll bar, print directly and close. | Preview a four-page diagram. | P3 |
| FR-DGM-655 | "Print to PDF" shall write the diagram to a PDF file chosen in a file browser, omitting non-printable elements and their connectors. | Print to PDF and open the file. | P3 |
| FR-DGM-656 | Scaled printing on the Print Advanced dialog shall offer None (as many pages as needed), Scale to 1 page (default; shrink but never enlarge, preserving proportions) and Custom (number of pages wide and high), plus a Page Setup button. | Print with each option. | P3 |
| FR-DGM-657 | Page Setup shall set paper size, orientation, tray and margins in inches with a live page icon; the diagram page boundaries shall update and printouts shall be cropped to and divided along them. | Change margins; boundaries move. | P1 |
| FR-DGM-658 | Preferences shall set default page size, Print with Border and Landscape for new diagrams; Sequence diagrams shall have a separate landscape default. | Change defaults and create diagrams. | P2 |
| FR-DGM-659 | "Print in Color" off shall print diagrams in black and white. | Toggle and print. | P3 |
| FR-DGM-660 | "Use Watermark" shall print the configured watermark text on printed diagrams. | Print with a watermark. | P3 |
| FR-DGM-661 | Printing shall be available from the report window selector "Print Diagram" and from the Browser for several selected diagrams. | Print two diagrams from the Browser. | P3 |
| FR-DGM-662 | Suppressed line segments crossing page boundaries shall be labelled at both ends so the connection is identifiable across printed pages. | Print such a diagram on two pages. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Scale Image to Page Size", "Set Up Diagram Page", "Print Diagram", "Print Preview", "Connector Styles", "Non-printable Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Image Panel", "Diagram Options", "Sequence Diagram Options", "Diagram Appearance Options", "Diagram Menu - Browser Window".

## 68. Image maps and report hooks

Diagram images in published output carry links; the reporting chapter owns the details.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-663 | When a diagram is published as HTML, the system shall generate an image map over the diagram image so that clicking an element or hyperlink navigates to its page. [unverified] | Publish HTML; click an element in the image; its page opens. | P3 |
| FR-DGM-664 | Diagram-level document options (exclude image, include contained elements, divide into pages, rotate images) and the "Hide non-printable objects" report option shall be honored by report generation. | Generate a report with each option. | P3 |
| FR-DGM-665 | Hyperlinks to diagram images and Image Manager images shall render as images in generated reports; other hyperlinks shall render as references. | Generate a report from notes with both link kinds. | P3 |
| FR-DGM-666 | F8, Shift+F8 and Ctrl+Shift+F8 shall open Generate Documentation, Publish as HTML and a Diagrams Only report respectively. | Press each. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Detail", "Non-printable Elements", "Hyperlink Target Objects"; https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf.

## 69. Diagram baselines, snapshots and change indicators

Diagram states are compared to baselines and snapshots, with visual markers of changes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-667 | "Compare to Baseline" on an open diagram, or from a diagram listed in Package baseline comparison results, shall open a Baseline Diagram Compare dialog against a chosen baseline. | Move an element and compare. | P5 |
| FR-DGM-668 | When several Package baselines contain the diagram, a Load Baselines from Package dialog shall choose the Package, unless "Always open first parent with a Baseline" is on (kept in sync with the Baseline Compare Options dialog). | Compare in a nested Package. | P5 |
| FR-DGM-669 | The comparison shall list changed elements with Status Changed (moved or resized), Baseline only (removed from the diagram), Model only (added) or deleted external element, and mark the selected item on the diagram with a change-specific image and a colored focus dot. | Inspect each status. | P5 |
| FR-DGM-670 | Double-clicking an item shall scroll to its baseline position; Ctrl+double-click to its current position. | Use both. | P5 |
| FR-DGM-671 | Checking items (or Check All) shall show the rollback Action per item (restore, remove, move back, or cannot restore an external element) with blue direction arrows for repositioning, optionally only for the focused item via "Visually link new and old position for checked items"; Apply shall roll back checked items; OK with nothing checked shall keep the changes. | Roll back one move. | P5 |
| FR-DGM-672 | The Timelines window Diagram tab shall show Current Session snapshots (taken at open and at each save, held in memory, with Snapshot time, Objects and Connectors columns, and Show Snapshot, Save to Snapshots, Delete Snapshot and Delete All) and stored Snapshots (Snapshot time, User, Type Image, Baseline, Image & Baseline or Cached, with asterisks for filtered images and full-feature baselines). | Save twice; two session snapshots appear. | P5 |
| FR-DGM-673 | Stored snapshot commands shall include Create Image Snapshot, Create Baseline Snapshot (native XML), Create Both Snapshots, Show Snapshot, Compare Snapshot (with the current diagram) and Compare Selected Snapshots; automatic snapshots shall be enabled by a model option. | Create and compare snapshots. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Visual Diagram Changes", "The Diagram Tab".

## 70. Collaboration indicators on diagrams

Diagrams show other users' locks and collaboration activity.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-674 | Element lock indicators (section 6) shall reflect locks held by other users when the diagram is loaded or refreshed. | User B locks an element; user A reloads; a red indicator is shown. | P5 |
| FR-DGM-675 | With Support Collaboration set, elements with unread monitored Discussions and Actors matching chat posters shall show a notification icon. | Post a discussion reply; the icon appears. | P4 |
| FR-DGM-676 | The diagram and element "Collaborate" menus shall offer Reviews, Discussions, element Comments and, with security, Chats, Model Mail, "Send Message" with hyperlinks to the selected objects, and "Monitor Discussions". | Send a model message about selected elements. | P4 |
| FR-DGM-677 | Clicking a diagram while the Discuss & Review window is open shall make it the subject of a discussion; a diagram enclosed in a Navigation Cell on a Review diagram shall be included in a formal review. | Open the window and click a diagram. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Properties - Elements", "Model Diagrams", "Navigation Cells", "Operations on Multiple Elements", "The Context Menu"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Properties Window - Diagram".

## 71. Diagram slide shows and presentation aids

Diagrams can be presented as slide shows and in presentation modes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-678 | A slide show folder ("New Slideshow") under a Model Views Views folder shall hold links (not copies) to diagrams in display order, with "Remove Linked Item" and "Remove Slideshow" (with confirmation). | Create a slide show of three diagrams. | P4 |
| FR-DGM-679 | Slideshow Properties shall set automatic mode (Enable) and seconds per diagram (Time). | Run automatically at 5 s. | P4 |
| FR-DGM-680 | "Run Slideshow" and "Run Slideshow Fullscreen" shall present the diagrams, closing each after display, with next (also Spacebar), previous, first, last, pause, resume and stop controls. | Run fullscreen and navigate. | P4 |
| FR-DGM-681 | A Presentation helper and the "Enable Presentation Mode" preference shall draw selected elements with a solid highlight border (configurable Highlight color, default Aqua), without Quick Linker arrow, handles or hatching, and disallow connector selection while still allowing move and resize. | Enable and click elements. | P2 |
| FR-DGM-682 | "Show Presentation Logo" shall draw the product logo down the right edge of diagrams; Open Architect shall draw its own logo, never the EA logo. | Enable the option. | P2 |
| FR-DGM-683 | Diagrams shall be addable to Model Views folders for quick reopening. [unverified] | Add a diagram to a Model View. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Slide Show", "Helpers Panel", "Diagram Behavior Options".

## 72. Keyboard shortcuts and their customization

This section consolidates the EA 17.2 default diagram key bindings so that each is tested once as a set.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-684 | Every keyboard shortcut in this chapter shall be rebindable through a keyboard customization page, and the system shall show a keyboard accelerator map listing all functions that have shortcuts. | Rebind Ctrl+T; the new key saves an image. | P1 |
| FR-DGM-685 | Diagram selection keys Enter, comma, period, arrow keys, S, Q, F, F2, Shift+Space, "/", Tab, Shift+Tab and Esc shall behave as specified in sections 25, 31 and 60. | Run the selection test script. | P1 |
| FR-DGM-686 | Diagram insert and paste keys shall be: Ctrl+V and Shift+Insert (paste as link, with the paste dialog), Ctrl+Shift+V (paste as new), Insert and Spacebar (Toolbox Shortcut menu), Ctrl+Shift+Insert (paste a clipboard image), F3 (new connector of the last type), W (add way-point) and Ctrl+Shift+I (show or hide connectors through Set Visible Relations). | Exercise each key. | P1 |
| FR-DGM-687 | Diagram positioning keys shall be: Alt (toggle child confinement while moving), Alt+Z (autosize), Alt+- and Alt+= (space evenly across and down), Shift+arrows (move), Ctrl+arrows (resize), Ctrl+Alt+Down, Up, Left and Right (align bottom, top, left, right). | Exercise each key. | P1 |
| FR-DGM-688 | Diagram save keys shall be: Ctrl+Z (undo), Ctrl+Y (redo), Ctrl+S (save), Ctrl+T (save image to file), Ctrl+B (save image to clipboard) and Ctrl+P (print). | Exercise each key. | P1 |
| FR-DGM-689 | Diagram delete keys shall be Delete or Ctrl+D (remove from diagram) and Ctrl+Delete (delete from model). | Exercise each key. | P1 |
| FR-DGM-690 | Diagram window keys shall be: N (Notes window), P (Properties window), R (Relationships window), E (Responsibility window), V (Properties window), Z (Inline Specification), O (Features at Operations for a selected operation), A (Features at Attributes for a selected attribute), G (Generate Code dialog), Y (synchronize code), M (New Element dialog), T (Test Cases window), L (hold to highlight connectors), "=" (open linked diagram) and Backslash (preview child diagram). | Exercise each key. | P1 |
| FR-DGM-691 | Digit keys 1 to 8 on a diagram shall open the Recent Places, Workspaces, Perspectives, Windows, Extend, Execute, Guidebook and Learning portals respectively. | Press each digit. | P2 |
| FR-DGM-692 | Connector keys Ctrl+Shift+D, Ctrl+Shift+A, Ctrl+Shift+C, Ctrl+Shift+Z and the bend toggle Ctrl+Q shall act on the selected connector. | Exercise each key. | P1 |
| FR-DGM-693 | Element keys on a diagram shall be: F4 and Ctrl+Shift+E (Default Appearance), Ctrl+Shift+W (alternate image), Ctrl+Shift+Y (compartment visibility), Ctrl+Shift+L (lock dialog), Ctrl+I (parents and interfaces), Ctrl+L (instance classifier or Set Type), Ctrl+J (custom references), Ctrl+U (find in all diagrams), Alt+G (find in Browser), Ctrl+Alt+G (find classifier or called operation), Shift+Alt+G (find diagram in Browser), Ctrl+K (open Package default diagram), Ctrl+Alt+D (Linked Document), Ctrl+H (transform) and Ctrl+Alt+Enter (classifier properties). | Exercise each key. | P2 |
| FR-DGM-694 | Mouse combinations shall be: Ctrl+click (new element of the last type; toggle selection; add or remove a bend point on a connector), Shift+click (range or toggle selection; add a bend point), Ctrl+Shift+drag (duplicate), Shift+drag (axis-constrained move; bend while drawing a connector), Alt+drag (sweeper), Ctrl+wheel (zoom), Shift+wheel (horizontal scroll), middle button (pan), Ctrl+middle click (zoom to 100%) and middle click on a tab (close). | Exercise each combination. | P1 |
| FR-DGM-695 | Global keys relevant to diagrams shall be: Ctrl+Insert (new diagram), Ctrl+Shift+3 (Toolbox), Ctrl+Shift+4 (Pan & Zoom), Ctrl+Shift+2 (Relationships window), Ctrl+2 and Ctrl+Enter (Properties window), Ctrl+Tab (view switcher), Alt+Left and Alt+Right (previous and next view), Ctrl+F4 (close window), Ctrl+F9 (preferences) and Ctrl+Shift+` (focus the active view). | Exercise each key. | P1 |
| FR-DGM-696 | Where the EA documentation assigns one key to two functions (for example Ctrl+Shift+N listed both for the Pan and Zoom window on a diagram and for creating another element of the same type in the Browser, and Ctrl+Alt+R listed both for auto-hiding a window and for opening a diagram as a list), Open Architect shall resolve the binding by focus context (diagram versus Browser versus docked window) and document the resolution. [unverified] | Press each key in each context. | P1 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/keyboard-shortcuts.pdf "Keyboard Shortcuts", "Keyboard-Mouse Shortcuts", "Diagram Shortcuts"; https://sparxsystems.com/enterprise_architect_user_guide/17.2/quick_keys.html; https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf "Diagram Navigation Hotkeys", "Align Elements", "Resize Elements", "Connector Styles", "Finding Elements"; https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Customize Keyboard Shortcuts".

## 73. Diagram-related user preferences

User preferences that change diagram rendering or editing behavior and that are not covered by earlier sections.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-DGM-697 | The renderer preference shall offer Basic (no anti-aliasing or gradient fills), Enhanced-1 (internal anti-aliased renderer) and Enhanced-2 (platform anti-aliased renderer); Open Architect shall provide at least one anti-aliased renderer whose output matches EA's enhanced renderers visually. | Switch renderers and compare. | P1 |
| FR-DGM-698 | Image Quality (High default, Low) shall control the quality of scaled raster images on diagrams, not affecting EMF or WMF images. | Toggle with a scaled bitmap. | P2 |
| FR-DGM-699 | "Anti-aliased text", "Use extended guillemet characters", "Invert rotated text for metafiles", "Bold Element Names", "Fit text to element" and "Round corners" shall change diagram rendering immediately. | Toggle each with a diagram open. | P2 |
| FR-DGM-700 | "Use Element Group Style" and its "as Border" option shall color element types by system-defined group colors, applied to fill or to border, overriding other fill settings. | Toggle. | P2 |
| FR-DGM-701 | "Element Shadows On" and "Suppress shadows for child elements" shall control element shadows (including Checklists, Info View elements, Constraints, Interaction Occurrences, State/Continuation elements and instanced Actors). | Toggle. | P2 |
| FR-DGM-702 | Diagram background preferences shall offer Tile (file path, Select Tile, Clear Tile), Paper color (disabled while a tile is set), Page Border Style (Solid default, Dash, Dash with white line, Dot, Dot with white line, Chiselled) and background Gradient (Up, Down, <none>). | Change each. | P2 |
| FR-DGM-703 | Element fill preferences shall offer Gradient Fill Direction, Gradient Style, Fill color with Hue, Saturation and Luminosity sliders and Revert, Tint Amount (-50% to 50%, default 0%), Fill Amount (default 80%) and Suppress Child Gradients (default on). | Change each. | P2 |
| FR-DGM-704 | Standard Colors shall define element fill, line, text, shadow, attribute, method, behavior and notes colors; Note and Constraint fill, text and line colors; connector line, Screen fill and Hyperlink colors; up to 16 custom colors; and "Use Dark Theme Style". | Change each color. | P2 |
| FR-DGM-705 | Default fonts shall be settable per user (Font Face, Font Size, Restore Defaults), overridden by model fonts (requiring "Manage Project Settings" under security), which are in turn overridden by element fonts. | Set a user font and a model font. | P2 |
| FR-DGM-706 | "Default Element Border Width" shall offer 1, 2 or 3 pixels. | Change and create elements. | P2 |
| FR-DGM-707 | Sequence preferences that affect diagram editing shall include message numbering display, "Assume right to left messages are Return", default asynchronous concurrency, reorder tooltips (reordering requires Alt), focus-of-control width (0 to 20 points), implicit returns, garbage-collect lifeline truncation and the caption bar font. | Toggle message numbering. | P2 |
| FR-DGM-708 | A "Reorder Messages" helper shall allow dragging a Sequence message past its neighbors to swap order when on, and only adjust spacing when off. | Toggle and drag a message. | P2 |
| FR-DGM-709 | "Show Life Lines" shall adjust Sequence element lifeline alignment, and "Classes honor analysis stereotypes" shall draw stereotyped Classes as their analysis shapes. | Toggle each. | P2 |
| FR-DGM-710 | "Copy inheritance links on duplicate" shall duplicate Generalization and Realization connectors when their elements are copied. | Copy a subclass. | P2 |
| FR-DGM-711 | "Allow elongated Use Cases" shall allow Use Cases and extension points to stretch for long names; when off, resizing is proportional. | Toggle and resize. | P2 |
| FR-DGM-712 | "Reset BPMN Prompts" shall re-enable BPMN prompts suppressed with "Do not show this message again". | Suppress a prompt and reset. | P2 |
| FR-DGM-713 | When a diagram behavior preference only takes effect after the diagram is reopened, the system shall indicate that a reopen is needed. | Change such an option with a diagram open. | P2 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf "Diagram Options", "Diagram Gradients and Background", "Standard Colors", "Diagram Appearance Options", "Set User Default Fonts", "Diagram Behavior Options", "Sequence Diagram Options", "Object Display Options", "Helpers Panel".
