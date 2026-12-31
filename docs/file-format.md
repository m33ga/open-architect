# File format

Open Architect stores a project the way Enterprise Architect does: as a SQLite database with Enterprise Architect's repository schema (schema release 1558, the one found in current `.qea` files). There is no import or conversion step; the file you open is the file you work on.

## Compatibility

- **Same schema and starting rows.** A new project is created with the same 99 tables and 223 indexes as an empty project created by Enterprise Architect 17.2, and with the same rows as its base project: the data types of every language and database it offers, its built-in stereotypes, its code generation options, its system settings and the root package `Model`. The only differences are that the built-in stereotypes have no description, the company and project names are empty, and one row records that Open Architect created the file ([decision 0014](decisions/0014-enterprise-architect-stored-forms.md)). The schema reference, with the evidence and the confidence of every statement, is in [`research/repository-schema.md`](research/repository-schema.md).
- **Empty values as Enterprise Architect stores them.** An empty text is stored as NULL, as Enterprise Architect does in every model table.
- **New items as Enterprise Architect writes them.** A new element, attribute or stereotype list gets the values Enterprise Architect 17.2 gives it: the defaults of its type, its custom properties, and the GUID of the stereotype's definition. A datastore is stored as an Object with the `datastore` stereotype, as Enterprise Architect stores it. New items keep tree position 0, so the browser sorts them by name, until you order a package by hand. A new object node is stored as an Object, as Enterprise Architect's activity toolbox stores it, and a new diagram gets the diagram options and custom properties Enterprise Architect gives it, so Enterprise Architect does not rewrite them when it saves the project.
- **Nothing unknown is lost.** Tables, columns, rows and style keys that Open Architect does not understand are kept, and an update writes only the columns whose value changed. Models made with Enterprise Architect features that Open Architect does not support yet survive being edited in Open Architect.
- **Same appearance data.** Diagram layout, line styles, bend points, label positions, colours and display options are read from and written to the same columns and style strings Enterprise Architect uses, so a diagram looks the same in both.
- **A backup before the first write.** When a project was not created by Open Architect, the first change copies the file to `<name>.oa-backup-<date and time>.<extension>` next to it.
- **Behavioural parts as Enterprise Architect stores them.** Combined Fragment operands, State regions and Loop and Conditional Node sections are stored bottom first with a size on each, the order and form Enterprise Architect 17.2 reads and writes, so they appear in the same order in both programs. Projects saved by Open Architect 0.1, which stored them top first, open with their parts in the order they were made. The observations are in [`research/sequence-storage.md`](research/sequence-storage.md).
- **Send and accept events as Enterprise Architect draws them.** An `Event` with `NType` 0 is a Send Signal and one with `NType` 1 an Accept Event, as Enterprise Architect 17.2 draws them (its user guide says the reverse). Projects saved by Open Architect 0.1 stored the guide's values, so their send and accept events now show flipped in Open Architect, as they always did in Enterprise Architect. Create such an event again to store it the right way ([decision 0006](decisions/0006-uml-coverage.md#send-and-accept-events)).
- **Tested against real files.** The repository tests round trip `.qea` files written by Enterprise Architect (set `OA_SAMPLE_QEA_DIR` to run them; the samples are third party files and are not in the repository).

Enterprise Architect 17.2 opens, updates and saves projects written by Open Architect without errors, and Open Architect reads the saved projects back. Some columns are still stored differently from Enterprise Architect's own forms; milestone M6 ([plan](plans/m6-enterprise-architect-parity.md)) is closing these differences, measured with the Enterprise Architect reference harness described in [CONTRIBUTING](../CONTRIBUTING.md#the-enterprise-architect-reference-harness). If you find a difference, please [report it](https://github.com/m33ga/open-architect/issues).

## File types

| Extension | Supported | Notes |
|-----------|-----------|-------|
| `.qea` | Yes | Single user: locked while open for writing. |
| `.qeax` | Yes | Shared: several programs may open it at once. |
| `.eap`, `.eapx` | No | The older Access based format. Convert it to `.qea` in Enterprise Architect. |
| XMI | Not yet | Import and export of XMI are planned. |
| Database repositories (SQL Server, PostgreSQL, ...) and cloud repositories | Not yet | The storage layer is built so they can be added. |

## Inspecting a file

The [command line](cli.md) reads a project without the window:

```sh
open-architect info model.qea          # schema release, roots and counts
open-architect tree model.qea          # packages, elements and diagrams
open-architect check model.qea         # the integrity check
```

Because a project is an ordinary SQLite file, any SQLite tool can read it too. Change it only with Open Architect or Enterprise Architect: the tables carry references and encoded fields that other tools do not keep consistent.
