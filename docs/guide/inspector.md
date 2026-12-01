# The Inspector

The Inspector on the right shows the properties of what is selected and lets you change them in place. Every change is one undo step, and the diagram follows at once. Show or hide it with `Ctrl+Alt+B` (EA keymap: `Ctrl+2` or `Ctrl+Enter` shows it).

It inspects whatever you selected last: an item in the Browser, an element or a relationship on the diagram, or the diagram itself when nothing on it is selected. Sections fold away with a click on their title.

## Elements

| Section | Properties |
|---------|------------|
| General | Name, alias, stereotypes (comma separated), scope, status, abstract, leaf and root, version, phase, author, keywords. |
| Notes | Free text. |
| Attributes | Each attribute's name, type, scope, multiplicity, initial value, static and notes. Add one with the plus button; reorder with `Ctrl+Up` and `Ctrl+Down`; remove with `Delete`. |
| Operations | Each operation's name, return type, scope, static, abstract and parameters. |
| Tagged values | Name and value pairs; add, change and remove them. |
| Appearance on this diagram | Fill, border and font colour and border width of the element on the open diagram only. |

With several elements selected, the Inspector shows the properties they share; a change applies to all of them as one step.

## Relationships

| Section | Properties |
|---------|------------|
| General | Name, type, stereotypes, direction and guard. |
| Source and target | For each end: role, multiplicity, navigability and aggregation. |
| Notes | Free text. |
| Appearance on this diagram | Line colour and line width on the open diagram. |

## Diagrams

| Section | Properties |
|---------|------------|
| General | Name and type, and how many elements and relationships it shows. |
| Notes | Free text. |
| Elements | Which parts of elements the diagram shows: stereotypes, attributes, operations, notes, tags, constraints, package contents. |
| Features | How features are shown: attribute and parameter detail, operation return types, feature stereotypes, which visibilities, qualifiers, empty brackets, aliases. |
| Connectors | Connector label options, such as suppressing all connector labels. |

These are the diagram's own display options, stored with it the way Enterprise Architect stores them.

## Packages

Name, version and notes.
