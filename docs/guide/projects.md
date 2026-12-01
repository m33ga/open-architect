# Projects

A project is one file on your disk that holds the whole model: packages, elements, their attributes and operations, relationships, diagrams and their layout. Open Architect uses the file format of Enterprise Architect, so the same file opens in both tools; see [File format](../file-format.md).

| Extension | Meaning |
|-----------|---------|
| `.qea` | A project for one user at a time. While Open Architect has it open for writing, it holds a lock on the file, so another program cannot change it at the same time. |
| `.qeax` | The shared variant of the same format: several programs may have it open at once. |

## Creating and opening

- **File > New Project...** (`Ctrl+N`) asks for a file name and creates an empty project with one root package, `Model`.
- **File > Open Project...** (`Ctrl+O`) opens an existing `.qea` or `.qeax` file. You can also drop a project file on the window, double-click it in your file manager after installing, or start `open-architect open model.qea` from a terminal.
- **File > Open Project Read Only...** opens a file without the possibility of changing it and without locking it. The status bar says "Read only".
- **File > Close Project** closes it and returns to the start page.
- The start page and the **File** menu list the projects you opened recently. On the start page, pin a project to keep it at the top, or remove it from the list without touching the file.

Opening the project that is already open (for example read only) closes it first, so the file is never open twice in one window. Each window has its own project; **File > New Window** opens another.

## Saving

There is no Save command and no unsaved state. Every change is written to the file the moment you make it, the way Enterprise Architect works. The status bar says "Saved" once a change is on disk.

The first time Open Architect writes to a project that another program created, it first copies the file next to it as `<name>.oa-backup-<date and time>.qea`, so you always have the file as it was.

## Undo and redo

Every change is one named undo step: **Edit > Undo** (`Ctrl+Z`) and **Edit > Redo** (`Ctrl+Y` or `Ctrl+Shift+Z`). The Edit menu names the step it will undo, such as "Undo Move element". Unlike Enterprise Architect, deleting an element from the model can be undone too.

Changes made by an AI agent are undo steps as well, named `MCP: ...`; see [Connect your agent](../agents.md).

## Checking a project

`open-architect check model.qea` runs the integrity check on a project file and lists what it finds; `--recover` repairs what it can. See the [command line](../cli.md).

## When a project does not open

| Message | What to do |
|---------|-----------|
| `<file>` is in use by another program. Close it there, or open it read only. | Another program has the `.qea` file open for writing. Close it there, or use **Open Project Read Only**. |
| `<file>` is not a project file. | Open Architect opens `.qea` and `.qeax` files. Older `.eap` and `.eapx` files and XMI files cannot be opened yet; convert them to `.qea` in Enterprise Architect first. |
