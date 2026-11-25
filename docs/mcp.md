# MCP server

## Tool reference

<!-- tool reference: generated, do not edit -->

### `project_info`: Project information

Describes the open project: file, model roots (start every path with a root name, usually `Model`), counts of packages, elements, connectors and diagrams, and the access level. Call it first. (reads)

No arguments.

### `project_open`: Open project

Opens a project file. A server started with a project is bound to it and opens no other file; a server started without one opens files inside the directories the user allowed. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `path` (required) | string | Absolute path of a `.qea` or `.qeax` project file. |

### `project_create`: Create project

Creates a new, empty project file with a `Model` root and opens it. Only for a server started without a project; the file must be inside an allowed directory. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `path` (required) | string | Absolute path of a `.qea` or `.qeax` project file. |

### `project_save`: Save project

Every change is written to the project file when its call returns, so saving is never needed; this confirms where the project is stored. (changes the model)

No arguments.

### `package_list`: List package contents

Lists the packages, diagrams and elements below a package (all model roots when `package` is omitted) to `depth` levels, as a flat list in browser order with depth and parent. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `cursor` | string | `next_cursor` of the previous page. |
| `depth` | integer | Levels to descend (default 1). |
| `limit` | integer | Page size (default 100). |
| `package` | string | Package or element to list; every model root when omitted. |

### `element_get`: Get element

Returns every property of an element: type, stereotypes, notes, attributes, operations with parameters, tagged values, constraints, owner, nested elements, connectors with their other ends and the diagrams showing it. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item: GUID (`{...}`) or browser path (`Model/Package/Name`). |

### `connector_get`: Get connector

Returns a connector: type, name, stereotypes, direction, guard and both ends with role, multiplicity, aggregation and navigability. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item: GUID (`{...}`) or browser path (`Model/Package/Name`). |

### `diagram_list`: List diagrams

Lists diagrams of the whole model or of a package, optionally of one type. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `cursor` | string | `next_cursor` of the previous page. |
| `limit` | integer | Page size (default 100). |
| `package` | string | Only diagrams inside this package (at any depth); the whole model when omitted. |
| `type` | string (one of the metamodel types) | Only diagrams of this type. |

### `diagram_get`: Get diagram

Returns a diagram with its placed elements (x, y, width, height in pixels, y downward) and shown connectors. Use diagram_render to see it. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `item` (required) | string | The item: GUID (`{...}`) or browser path (`Model/Package/Name`). |

### `model_search`: Search model

Finds packages, elements, diagrams, connectors and features whose name, alias or notes contain the query, with optional filters. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `cursor` | string | `next_cursor` of the previous page. |
| `element_type` | string (one of the metamodel types) | Only elements of this type. |
| `kinds` | array of one of several forms | Kinds of item to return; all kinds when omitted. |
| `limit` | integer | Page size (default 100). |
| `modified_since` | string | Only items modified at or after this time (`YYYY-MM-DD HH:MM:SS`). |
| `package` | string | Only items inside this package or below it. |
| `query` | string | Text found in names, aliases and notes, case insensitive; empty matches everything the filters allow. |
| `status` | string | Only elements with this status. |
| `stereotype` | string | Only items with this stereotype. |
| `tag` | string | Only elements with this tagged value name... |
| `tag_value` | string | ...and, when given, this value. |

### `element_relationships`: Related elements

Lists the elements reachable from an element through connectors, up to 5 hops, optionally by connector type and direction. Paginated. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `connector_types` | array of string (one of the metamodel types) | Only these connector kinds; all when omitted. |
| `cursor` | string | `next_cursor` of the previous page. |
| `direction` | one of several forms | Direction to follow. |
| `element` (required) | string | The element to start from. |
| `hops` | integer | Connector hops to follow, 1 to 5 (default 1). |
| `limit` | integer | Page size (default 100). |

### `metamodel_describe`: Describe metamodel

Lists the diagram types; for a diagram type, the element and connector types it offers with the rule each connector follows and legal examples; for an element type, the connectors that may attach to it. Call it before building an unfamiliar kind of diagram. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram_type` | string (one of the metamodel types) | Describe the element and connector types of this diagram type. |
| `element_type` | string (one of the metamodel types) | Describe this element type and what may connect to it. |

### `model_validate`: Validate model

Runs the project integrity check and returns its findings (empty when the model is sound). (reads)

No arguments.

### `changes_list`: List changes

Lists the undoable and redoable steps of this session, newest first. (reads)

No arguments.

### `package_create`: Create package

Creates a package under a parent package (`Model` is the usual root). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `as` | string | Alias for later references in the same batch (`$alias`). |
| `name` (required) | string | Name. |
| `notes` | string | Notes. |
| `parent` (required) | string | Parent package, for example the model root `Model`. |

### `package_update`: Update package

Changes the name, notes or version of a package. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `name` | string | New name. |
| `notes` | string | New notes. |
| `package` (required) | string | The package. |
| `version` | string | New version. |

### `package_move`: Move package

Moves a package with its contents under another package. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `package` (required) | string | The package. |
| `parent` (required) | string | New parent package. |

### `package_delete`: Delete package

Deletes a package with everything in it. Undoable with undo. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |
| `item` (required) | string | The item to delete with everything it owns. |

### `element_create`: Create element

Creates an element (Class, Interface, Enumeration, Component, Actor, UseCase, Note, ...) with its attributes, operations, stereotypes and tagged values in one call; `diagram` also places it there. For several elements and relationships at once prefer diagram_build or model_apply. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `alias` | string | Alias property (an alternative display name). |
| `as` | string | Alias for later references in the same batch (`$alias`). |
| `attributes` | array of object | Attributes in order. |
| `diagram` | string | Also place the element on this diagram, at a free position and sized to its content. |
| `is_abstract` | boolean | Abstract classifier (name shown in italics). |
| `name` (required) | string | Name. |
| `notes` | string | Notes. |
| `operations` | array of object | Operations in order. |
| `owner` (required) | string | Owning package, or an element to nest the new one in. |
| `scope` | one of several forms | Visibility (default public). |
| `status` | string | Status (default `Proposed`). |
| `stereotypes` | array of string | Stereotypes, such as `entity` or `interface`. |
| `tags` | array of object | Tagged values. |
| `type` (required) | string (one of the metamodel types) | Element type. |

### `element_update`: Update element

Changes the given properties of an element; omitted properties stay as they are. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `alias` | string | Alias property. |
| `author` | string | Author. |
| `classifier` | string | Classifier of an instance (an Object's class). |
| `element` (required) | string | The element. |
| `is_abstract` | boolean | Abstract. |
| `is_active` | boolean | Active class. |
| `is_leaf` | boolean | Leaf (cannot be specialized). |
| `is_root` | boolean | Root (has no general element). |
| `keywords` | string | Keywords. |
| `multiplicity` | string | Multiplicity. |
| `name` | string | Name. |
| `notes` | string | Notes. |
| `phase` | string | Phase. |
| `scope` | one of several forms | Visibility. |
| `status` | string | Status. |
| `stereotypes` | array of string | Stereotypes, replacing the current list. |
| `version` | string | Version. |

### `element_move`: Move element

Moves an element to another package, or nests it in another element. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `element` (required) | string | The element. |
| `owner` (required) | string | New owning package or element. |

### `element_delete`: Delete element

Deletes an element with its features, nested elements, connectors and diagram placements. To only take it off a diagram use diagram_remove_objects. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |
| `item` (required) | string | The item to delete with everything it owns. |

### `element_change_type`: Change element type

Changes the type of an element, keeping its features and connectors. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `element` (required) | string | The element. |
| `type` (required) | string (one of the metamodel types) | New type. |

### `feature_add`: Add features

Adds attributes and operations to an element, or parameters to an operation. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `attributes` | array of object | Attributes to add. |
| `operations` | array of object | Operations to add. |
| `owner` (required) | string | The element that gets the attributes and operations, or the operation that gets the parameters. |
| `parameters` | array of object | Parameters to add (`owner` is then an operation). |
| `position` | integer | Position of the first new feature in its list (0 is first); the end when omitted. |

### `feature_update`: Update feature

Changes the given properties of an attribute, operation or parameter. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `default` | string | Initial or default value (attributes and parameters). |
| `direction` | one of several forms | Direction (parameters). |
| `feature` (required) | string | The attribute, operation or parameter (GUID). |
| `is_abstract` | boolean | Abstract (operations). |
| `is_const` | boolean | Read only constant (attributes). |
| `is_derived` | boolean | Derived (attributes). |
| `is_literal` | boolean | Enumeration literal (attributes). |
| `is_query` | boolean | Query, does not change state (operations). |
| `is_static` | boolean | Static (attributes and operations). |
| `multiplicity` | string | Multiplicity (attributes). |
| `name` | string | Name. |
| `notes` | string | Notes. |
| `return_type` | string | Return type (operations). |
| `scope` | one of several forms | Visibility (attributes and operations). |
| `stereotypes` | array of string | Stereotypes, replacing the current list (attributes and operations). |
| `type` | string | Type (attributes and parameters). |

### `feature_remove`: Remove features

Removes attributes, operations or parameters. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |
| `features` (required) | array of string | Attributes, operations or parameters to remove (GUIDs). |

### `feature_reorder`: Reorder feature

Moves an attribute, operation or parameter to a position in its list. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `feature` (required) | string | The attribute, operation or parameter. |
| `position` (required) | integer | New position in its list, 0 first. |

### `connector_create`: Create connector

Creates a relationship between two elements: Association (with roles and multiplicities in source_end and target_end), Aggregation or Composition (source = part, target = whole), Generalization (source = specific, target = general), Realization (source implements target), Dependency, Usage, NoteLink and the others of the schema. It appears on every diagram that shows both ends. Rules of the metamodel are checked; the error says why a pair is not allowed. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `as` | string | Alias for later references in the same batch (`$alias`). |
| `direction` | one of several forms | Direction; the kind's default when omitted (navigable to the target for directed kinds). |
| `guard` | string | Guard condition (flows and transitions). |
| `name` | string | Name, shown at the middle of the line. |
| `notes` | string | Notes. |
| `source` (required) | string | Source element (the specific element of a Generalization, the part of an Aggregation or Composition). |
| `source_end` | object | Role, multiplicity and navigability at the source end. |
| `stereotypes` | array of string | Stereotypes. |
| `target` (required) | string | Target element (the general element, the realized interface, the whole). |
| `target_end` | object | Role, multiplicity and navigability at the target end. |
| `type` (required) | string (one of the metamodel types) | Relationship kind. |

### `connector_update`: Update connector

Changes the name, direction, guard, stereotypes or end properties of a connector; omitted properties stay as they are. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `connector` (required) | string | The connector. |
| `direction` | one of several forms | Direction. |
| `guard` | string | Guard. |
| `name` | string | Name. |
| `notes` | string | Notes. |
| `source_end` | object | Source end properties to change. |
| `stereotypes` | array of string | Stereotypes, replacing the current list. |
| `target_end` | object | Target end properties to change. |

### `connector_reverse`: Reverse connector

Swaps the source and target of a connector with their end properties. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `connector` (required) | string | The connector (GUID). |

### `connector_delete`: Delete connector

Deletes a connector from the model and from every diagram. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |
| `item` (required) | string | The item to delete with everything it owns. |

### `tagged_value_set`: Set tagged value

Sets a tagged value on an element, package, feature or connector (or one of its ends), adding it when missing. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `end` | one of several forms | For a connector: the end that carries the tag; the connector itself when omitted. |
| `name` (required) | string | Tag name. |
| `owner` (required) | string | Element, package, attribute, operation, parameter or connector. |
| `value` (required) | string | Tag value. |

### `tagged_value_remove`: Remove tagged value

Removes a tagged value from an element, package, feature or connector (or one of its ends). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `end` | one of several forms | For a connector: the end that carries the tag. |
| `name` (required) | string | Tag name. |
| `owner` (required) | string | The owner. |

### `stereotype_apply`: Apply stereotype

Adds a stereotype (`name` or `Profile::name`) to an element, package, feature, diagram or connector. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `end` | one of several forms | For a connector: the end that carries the stereotype. |
| `owner` (required) | string | Element, package, feature, diagram or connector. |
| `stereotype` (required) | string | Stereotype, `name` or `Profile::name`. |

### `stereotype_remove`: Remove stereotype

Removes a stereotype from an element, package, feature, diagram or connector. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `end` | one of several forms | For a connector: the end that carries the stereotype. |
| `owner` (required) | string | Element, package, feature, diagram or connector. |
| `stereotype` (required) | string | Stereotype, `name` or `Profile::name`. |

### `model_apply`: Apply batch

Runs several changing tools as one atomic batch and one undo step: either all operations apply or none does (FR-MCP-048). Give created items an alias with `"as": "name"` and refer to them later as `$name`. Example operations: [{"tool": "element_create", "args": {"owner": "Model", "type": "Class", "name": "Order", "as": "order"}}, {"tool": "connector_create", "args": {"type": "Association", "source": "$order", "target": "Model/Customer"}}]. (may delete)

| Argument | Type | Description |
|----------|------|-------------|
| `confirm` | boolean | Set to true only after the user agreed to the deletions in the batch; needed when the client cannot ask the user itself. |
| `name` | string | Name of the undo step; `Batch` when omitted. |
| `operations` (required) | array of object | Operations, run in order. |

### `undo`: Undo

Reverts the most recent change step (one tool call or one batch). (may delete)

No arguments.

### `redo`: Redo

Applies the most recently undone step again. (changes the model)

No arguments.

### `diagram_build`: Build diagram

Builds a complete diagram in one call from a description: it creates the elements with their attributes and operations, places them, creates the relationships and notes, lays the diagram out (layered, generalizations pointing up) and returns the diagram with an image to check. Connectors refer to elements by their names in the description. Everything is one undo step. This is the recommended way to draw a new diagram; refine afterwards with the other tools. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `connectors` | array of object | Relationships. |
| `diagram` | string | Add to this existing diagram instead of creating one. |
| `elements` | array of object | Elements to create (or existing ones to place). |
| `image` | one of several forms | Image of the result (default png). |
| `layout` | object | Layout options; `{"skip": true}` keeps positions as placed. |
| `name` | string | Diagram name. |
| `notes` | array of object | Notes attached to elements. |
| `package` (required) | string | Package that owns the new diagram and the new elements, for example `Model` or `Model/Shop`. |
| `type` | string (one of the metamodel types) | Diagram type (default Class). |

### `diagram_create`: Create diagram

Creates an empty diagram of a type under a package (or an element). Add elements with diagram_add_elements, or use diagram_build instead. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `as` | string | Alias for later references in the same batch (`$alias`). |
| `name` (required) | string | Name. |
| `notes` | string | Notes. |
| `owner` (required) | string | Owning package, or an element for a child diagram. |
| `type` (required) | string (one of the metamodel types) | Diagram type. |

### `diagram_update`: Update diagram

Changes the name, notes, zoom or display options of a diagram. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `name` | string | Name. |
| `notes` | string | Notes. |
| `parameter_detail` | integer | Operation parameters: 0 none, 1 types only, 2 full, 3 names only. |
| `scale` | integer | Zoom percent, 10 to 400. |
| `show_attributes` | boolean | Show attribute compartments. |
| `show_constraints` | boolean | Show a constraints compartment. |
| `show_element_stereotypes` | boolean | Show element stereotypes. |
| `show_feature_stereotypes` | boolean | Show feature stereotypes. |
| `show_foreign` | boolean | Show `(from Package)` on elements owned by other packages. |
| `show_notes` | boolean | Show element notes in a compartment. |
| `show_operations` | boolean | Show operation compartments. |
| `show_tags` | boolean | Show a tagged values compartment. |
| `suppress_connector_labels` | boolean | Hide all connector labels. |
| `use_alias` | boolean | Show aliases instead of names. |

### `diagram_delete`: Delete diagram

Deletes a diagram; the elements it shows stay in the model. (may delete, asks for confirmation)

| Argument | Type | Description |
|----------|------|-------------|
| `confirm` | boolean | Set to true only after the user agreed to the deletion; needed when the client cannot ask the user itself. |
| `item` (required) | string | The item to delete with everything it owns. |

### `diagram_copy`: Copy diagram

Copies a diagram with its layout: shallow (shows the same elements) or deep (copies the elements and connectors too). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `as` | string | Alias for later references in the same batch (`$alias`). |
| `deep` | boolean | `true`: copy the elements and connectors too (a new, independent model fragment). |
| `diagram` (required) | string | The diagram to copy. |
| `name` | string | Name of the copy; the original name when omitted. |
| `owner` | string | Owner of the copy; the original's owner when omitted. |

### `diagram_add_elements`: Add elements to diagram

Places existing elements on a diagram. Positions default to free places, sizes to the type's default enlarged to fit the content; connectors between shown elements appear automatically. `layout: true` lays the diagram out afterwards. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `elements` (required) | array of object | Elements to place. |
| `layout` | boolean | Lay the whole diagram out afterwards (default false). |

### `diagram_move_objects`: Move diagram objects

Sets position, size or z-order of placed elements (pixels, y downward). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `objects` (required) | array of object | New bounds; omitted values stay. |

### `diagram_remove_objects`: Remove from diagram

Takes elements off a diagram without deleting them from the model. (may delete)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `elements` (required) | array of string | Elements to take off the diagram; they stay in the model. |

### `diagram_set_link`: Set diagram link

Hides or shows a connector on a diagram, or sets its line style, bend points or label visibility. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `connector` (required) | string | The connector. |
| `diagram` (required) | string | The diagram. |
| `hidden` | boolean | Hide (true) or show (false) the connector on this diagram. |
| `labels_hidden` | boolean | Hide (true) or show (false) the connector's labels. |
| `line_style` | one of several forms | Line style. |
| `waypoints` | array of array of integer | Bend points `[x, y]`, from source to target. |

### `diagram_set_appearance`: Set appearance

Sets fill colour, border colour and width, font, bold and italic of placed elements, and the diagram's display options (compartments, stereotypes, parameter detail, connector labels). (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `objects` | array of object | Per object appearance. |
| `options` | object | Per diagram display options. |

### `diagram_layout`: Lay out diagram

Lays a diagram (or some of its elements) out automatically with the layered layout: no overlaps, generalizations and realizations pointing up, notes beside their elements, connectors re-routed. One undo step. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `column_spacing` | integer | Space between neighbours in a layer in pixels (default 50). |
| `cycle_removal` | one of several forms | Cycle removal method. |
| `diagram` (required) | string | The diagram. |
| `direction` | one of several forms | Where hierarchy arrows point: `up` (default) puts general elements and interfaces above their specializations. |
| `elements` | array of string | Only these elements; the whole diagram when omitted. |
| `iterations` | integer | Crossing reduction sweeps, 1 to 100 (default 8). |
| `layer_spacing` | integer | Space between layers in pixels (default 70). |
| `layering` | one of several forms | Layer assignment method. |

### `diagram_add_note`: Add note

Adds a note (optionally attached to elements with dashed note links), a text or a boundary to a diagram. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `as` | string | Alias for later references in the same batch (`$alias`). |
| `attach_to` | array of string | Elements or connectors to attach a note to with dashed note links. |
| `diagram` (required) | string | The diagram. |
| `height` | integer | Height. |
| `kind` | one of several forms | What to create. |
| `owner` | string | Package to create the annotation in; the diagram's package when omitted (required when the diagram is created in the same batch). |
| `text` (required) | string | The text (for a boundary, its name). |
| `width` | integer | Width. |
| `x` | integer | Left edge; a free position when omitted. |
| `y` | integer | Top edge; a free position when omitted. |

### `diagram_render`: Render diagram

Renders a diagram as a PNG image (default) or SVG text with the same renderer as image export, so the result can be checked visually. Use it after changes. (reads)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `format` | one of several forms | `png` (default) returns an image; `svg` returns SVG text. |
| `profile` | string | Visual profile: `VP-A` classic, `VP-B` group style, `VP-C` grey line, `VP-D` flat (default). |
| `region` | object | Render only the elements intersecting this region (diagram pixels) and the connectors between them. |
| `scale` | number | Scale of a PNG, 0.1 to 4 (default 1); reduced so that the longer side stays within 4096 pixels. |

### `diagram_export`: Export diagram

Writes a diagram image file (.png or .svg) into the project's directory or a directory the user allowed. (changes the model)

| Argument | Type | Description |
|----------|------|-------------|
| `diagram` (required) | string | The diagram. |
| `path` (required) | string | File to write, inside the project's directory or a directory the user allowed. |
| `profile` | string | Visual profile. |
| `scale` | number | Scale of a PNG (default 1). |

<!-- end of tool reference -->
