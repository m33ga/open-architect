# 03 - UML and EA extended diagram, element and connector catalogue

Area code: `UML`

## Baseline and scope

This chapter is written against the Sparx Systems Enterprise Architect User Guide **version 17.2** (the "Enterprise Architect User Guide Series" PDF edition dated 2026-05-28, which is the latest published series; no 18.x guide is published). The HTML edition of the same guide lives under `https://sparxsystems.com/enterprise_architect_user_guide/17.2/`. The HTML pages refuse automated retrieval, so the facts in this chapter were taken from the PDF edition of the same 17.2 guide (same content, same version, same publisher) and, where the guide is thin, from the OMG UML 2.5.1 specification (formal/17-12-05).

The chapter catalogues everything that can be modeled with Enterprise Architect's built-in UML notation and its built-in, non-MDG "extended" notations: diagram types, their default Toolbox pages, element types, element features, connector types, connector properties, diagram-specific modeling behaviour, the connector legality rules and the Model Validation rule set.

Out of scope (owned by other chapters): visual appearance and shape geometry, generic diagram editing mechanics (selection, layout, zoom, alignment, Quick Linker mechanics, Toolbox window mechanics), SysML, BPMN, ArchiMate and other MDG Technologies, database and schema engineering beyond the basic data modeling catalogue, code generation, simulation execution, document generation, project management windows, and the repository format. Where a requirement here names such a facility, it only requires that the modeling construct exists and stores its data; the behaviour is specified by the owning chapter.

Terminology: "the Toolbox page X" means the named group of items that Open Architect shows in its Diagram Toolbox for a diagram type. The application shell may present Toolbox pages differently, but each page shall offer exactly the items listed, in the listed order, under the listed page names, so that EA users recognise them.

Common sources used in every section (abbreviated in the `Sources:` lines):

- [UML] Enterprise Architect 17.2 User Guide Series, "Unified Modeling Language (UML)": https://sparxsystems.com/resources/user-guides/17.2/model-domains/uml-models.pdf
- [FUND] Enterprise Architect 17.2 User Guide Series, "Modeling Fundamentals": https://sparxsystems.com/resources/user-guides/17.2/modeling/modeling-fundamentals.pdf
- [OTHER] Enterprise Architect 17.2 User Guide Series, "Other Domains": https://sparxsystems.com/resources/user-guides/17.2/model-domains/other-domains.pdf
- [BIZ] Enterprise Architect 17.2 User Guide Series, "The Business Model": https://sparxsystems.com/resources/user-guides/17.2/model-domains/business-models.pdf
- [UI] Enterprise Architect 17.2 User Guide Series, "The Application Desktop / User Interface": https://sparxsystems.com/resources/user-guides/17.2/basics/user-interface.pdf
- [GUIDE] Enterprise Architect 17.2 User Guide (HTML): https://sparxsystems.com/enterprise_architect_user_guide/17.2/
- [OMG] OMG Unified Modeling Language 2.5.1: https://www.omg.org/spec/UML/2.5.1/PDF

## 1. Diagram type catalogue

Enterprise Architect groups its built-in diagram types into UML Structural, UML Behavioral and Extended groups. Each diagram type selects a default set of Toolbox pages, determines whether the diagram may be owned by an element (for example a Sequence diagram under a Use Case), and is otherwise permissive: any element type may be placed on any diagram type unless the strict connector syntax option or Model Validation flags it. The Common pages are appended to every diagram type's Toolbox.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-001 | The system shall offer the seven UML structural diagram types Class, Object, Composite Structure, Component, Deployment, Package and Profile, grouped under "UML Structural" in the new diagram dialog. | Open the new diagram dialog, select the UML Structural group and verify exactly these seven types are listed and each creates a diagram of that type. | P1 |
| FR-UML-002 | The system shall offer the seven UML behavioral diagram types Use Case, Activity, StateMachine, Sequence, Communication, Timing and Interaction Overview, grouped under "UML Behavioral". | Open the new diagram dialog, select UML Behavioral and verify the seven types are listed and creatable. | P1 |
| FR-UML-003 | The system shall offer the Extended diagram types Analysis, Custom, Requirements, Maintenance, User Interface, Data Modeling, Documentation, Business Modeling and Business Interaction. | Open the new diagram dialog, select the Extended group and verify each listed type is creatable. | P2 |
| FR-UML-004 | The system shall offer the additional built-in diagram types Metamodel, Test Domain, XML Transform, WSDL and XML Schema, each with the default Toolbox page named in sections 9 and 34. [unverified] | Create each diagram type and confirm the default Toolbox page opens. | P2 |
| FR-UML-005 | Each diagram type shall store a diagram type identifier from which its default Toolbox pages are derived when the diagram is opened. | Create one diagram of each type, reopen the repository, open each diagram and verify the Toolbox switches to that type's pages. | P1 |
| FR-UML-006 | The system shall allow a Sequence, Communication, Timing, Interaction Overview, Activity or StateMachine diagram to be owned by an element (such as a Use Case, Class, Interaction, Activity or StateMachine) as well as by a Package. | Create a Sequence diagram under a Use Case and a StateMachine diagram under a Class in the Browser and verify both are stored as children of the element. | P1 |
| FR-UML-007 | The system shall permit placing any element type from any Toolbox page on any diagram type, without restricting the Toolbox to the diagram's default pages. | On a Class diagram, use the Toolbox search to place an Activity Action and a State; verify both are created. | P1 |
| FR-UML-008 | The system shall allow the type of an existing diagram to be changed to another diagram type while keeping its contents. | Change a Class diagram to a Package diagram and verify all elements and connectors remain and the Toolbox switches. | P1 |
| FR-UML-009 | The system shall append the Common Elements and Common Relationships pages (section 2) and the Artifact pages (section 24) to the Toolbox of every diagram type. | Open a diagram of each type and verify the Common and Artifact pages are present after the type-specific pages. | P1 |
| FR-UML-010 | The system shall offer Pattern items on Toolbox pages ("Basic Use Case", "Basic Activity", "Basic Deployment", "Functional Requirements", "Non-Functional Requirements") that, when dropped, open an add-pattern confirmation and then insert the pattern's predefined elements and connectors into the diagram. | Drop "Basic Activity" on an Activity diagram, confirm the dialog and verify a set of connected Activity elements is created. | P2 |

Sources: [UML] pp. 10-11, 31; [FUND] "Add New Diagrams", "Diagram Toolbox", "Common Pages"; [OTHER] "Domain Based Diagrams"; [GUIDE].

## 2. Common Toolbox pages

The Common pages provide the annotation and general-purpose elements and the general relationships that are available on every diagram.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-011 | The Toolbox page "Common Elements" shall contain, in this order: Note, Constraint, Text, Diagram Legend, Diagram Notes, Hyperlink, Artifact, Information Item, Boundary, Image, Image Asset. | Open any diagram and compare the Common Elements page items and order with this list. | P1 |
| FR-UML-012 | The Toolbox page "Common Relationships" shall contain, in this order: Dependency, Realize, Trace, Information Flow, Abstraction, Substitution, Usage, Derive, Refine, Responsibility, Note Link. | Open any diagram and compare the Common Relationships page items and order with this list. | P1 |
| FR-UML-013 | The "Boundary" item on the Common Elements page shall create a System Boundary element (section 23), not the analysis Boundary stereotyped Object. | Drop the Common "Boundary" item and verify the created element type is System Boundary. | P1 |
| FR-UML-014 | The "Artifact" item on the Common Elements page shall, when dropped, present a choice of Artifact types (section 24) and create the selected type. | Drop the item, choose "Checklist" and verify a Checklist Artifact is created. | P2 |
| FR-UML-015 | The "Derive" relationship shall be created as an Abstraction connector with the stereotype «deriveReqt» or «derive» applied. [unverified] | Create a Derive between two Requirements and inspect the connector type and stereotype in its properties. | P2 |
| FR-UML-016 | The "Refine" relationship shall be created as an Abstraction connector with the stereotype «refine». | Create a Refine and verify connector type Abstraction and stereotype refine. | P2 |
| FR-UML-017 | The "Responsibility" relationship shall be created as a Dependency stereotyped «responsibility». [unverified] | Create a Responsibility connector and inspect type and stereotype. | P2 |

Sources: [FUND] "Common Pages"; [UML] "Standard Stereotypes".

## 3. Class diagram

The Class diagram captures the static logical structure: Classes, Interfaces, data types and their relationships. Its default Toolbox pages are "Class" and "Class Relationships"; the "UML Standard Profile" page is also available.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-018 | The Toolbox page "Class" shall contain, in this order: Package, Class, Interface, Data Type, Enumeration, Primitive, Table, Signal, Association (n-ary). | Open a Class diagram and compare the page items with this list. | P1 |
| FR-UML-019 | The Toolbox page "Class Relationships" shall contain, in this order: Associate, Generalize, Compose, Aggregate, Association Class, Assembly, Realize, Template Binding, Nesting, Package Merge, Package Import, Abstraction, Substitution, Usage. | Compare the page items with this list. | P1 |
| FR-UML-020 | The "Table" item on the Class page shall create a Class stereotyped «table» for data modeling (section 30). | Drop Table and verify element type Class with stereotype table. | P1 |
| FR-UML-021 | The "Association" element item on the Class page shall create an n-ary Association element that can be connected by Association connectors to three or more classifiers. | Drop the item, connect it to three Classes with Associate and verify the model stores one n-ary Association element with three ends. | P1 |
| FR-UML-022 | Composite structure items Part, Port, Expose Interface and the Connector and Delegate connectors shall also be usable on a Class diagram. | Place a Port on a Class on a Class diagram and connect it with Delegate; verify both are created. | P1 |
| FR-UML-023 | The Toolbox page "UML Standard Profile" (Class and Package diagrams) shall provide Model Packages stereotyped «framework», «metamodel», «modelLibrary» and «systemModel». | Drop each item and verify a Package with the named stereotype is created. | P2 |
| FR-UML-024 | The system shall allow the remaining UML 2.5.1 standard profile stereotypes (section 35) to be applied to the matching base element types. | Apply «utility» to a Class and «create» to a Message and verify both are stored. | P2 |

Sources: [UML] "Class Diagram"; [FUND] "Class Toolbox" (page image); [OMG] clause 22.

## 4. Object diagram

Object diagrams show instances of classifiers and their links at a point in time. Default pages are "Object" and "Object Relationships".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-025 | The Toolbox page "Object" shall contain, in this order: Actor, Object, Collaboration, Collaboration Use, Boundary, Control, Entity. | Open an Object diagram and compare items. | P1 |
| FR-UML-026 | The Toolbox page "Object Relationships" shall contain Associate and Dependency. | Compare items. | P1 |
| FR-UML-027 | Boundary, Control and Entity items shall create Object elements carrying the stereotypes «boundary», «control» and «entity» respectively. | Drop each and verify element type Object and the stereotype. | P1 |
| FR-UML-028 | The system shall allow Information Flow and n-ary Association to be used on Object diagrams. | Create an Information Flow between two Objects and verify it is stored. | P1 |
| FR-UML-029 | When a classifier is dragged from the Browser onto an Object, Sequence or Communication diagram, the system shall offer to create an instance (Object) of that classifier with its classifier reference set. | Drag a Class onto an Object diagram, choose instance, and verify a new Object whose classifier is that Class. | P1 |

Sources: [UML] "Object Diagram"; [FUND] "Object Toolbox" (page image).

## 5. Composite Structure diagram

Composite Structure diagrams show the internal structure of a classifier as Parts, Ports and Connectors, and the use of Collaborations. Default pages are "Composite" and "Composite Relationships".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-030 | The Toolbox page "Composite" shall contain, in this order: Class, Interface, Part, Port, Collaboration, Collaboration Use, Expose Interface. | Open a Composite Structure diagram and compare items. | P1 |
| FR-UML-031 | The Toolbox page "Composite Relationships" shall contain, in this order: Connector, Assembly, Delegate, Role Binding, Represents, Occurrence. | Compare items. | P1 |
| FR-UML-032 | A Part dropped inside a Class on a Composite Structure diagram shall become a property owned by that Class. | Drop a Part into a Class and verify in the Browser it is a child of the Class. | P1 |
| FR-UML-033 | The system shall allow a Part's type to be set to a classifier ("Set Property Type"). | Set the type of a Part to Class "Books" and verify the Part displays and stores the type. | P1 |
| FR-UML-034 | A Part shall carry an IsReference property; when IsReference is True the Part represents a property not owned by composition. | Set IsReference=True on a Part, save, reopen and verify the value persists and the Part is flagged as a reference property. | P1 |
| FR-UML-035 | The system shall allow properties of a classifier to be expressed alternatively as association roles to separate Parts outside the containing classifier. | Model two Parts outside a Class connected by Associations to it; verify the model is accepted. | P1 |
| FR-UML-036 | The system shall allow an element to be made a composite element with a child Composite Structure diagram, and shall show that diagram's structural elements inside the parent on the parent diagram on request. | Make a Class composite, add Parts to its child diagram, then choose to show the composite diagram inside the element and verify the Parts appear. | P2 |

Sources: [UML] "Composite Structure Diagram", "Properties"; [FUND] "Composite Toolbox", "Composite Elements".

## 6. Component diagram

Component diagrams show components, their provided and required interfaces and their wiring. Default pages are "Component" and "Component Relationships".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-037 | The Toolbox page "Component" shall contain, in this order: Package, Packaging Component, Component, Class, Interface, Object, Port, Expose Interface, Artifact, Document Artifact. | Open a Component diagram and compare items. | P1 |
| FR-UML-038 | The Toolbox page "Component Relationships" shall contain, in this order: Assembly, Delegate, Associate, Realize, Generalize. | Compare items. | P1 |
| FR-UML-039 | An Assembly connector shall connect a required interface of one component (or Port) to a provided interface of another. | Create Assembly from a required Expose Interface of C1 to a provided Expose Interface of C2 and verify the stored source and target. | P1 |

Sources: [UML] "Component Diagram"; [FUND] "Component Toolbox" (page image).

## 7. Deployment diagram

Deployment diagrams show the execution architecture: Nodes, Devices, Execution Environments, the Artifacts deployed on them and the communication paths between them. Default pages are "Deployment", "Deployment Relationships" and "Deployment Patterns".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-040 | The Toolbox page "Deployment" shall contain, in this order: Node, Device, Execution Environment, Component, Interface, Artifact, Deployment Specification, Package. | Open a Deployment diagram and compare items. | P1 |
| FR-UML-041 | The Toolbox page "Deployment Relationships" shall contain, in this order: Associate, Communication Path, Association Class, Generalize, Realize, Deployment, Manifest, Nesting. | Compare items. | P1 |
| FR-UML-042 | The Toolbox page "Deployment Patterns" shall contain the "Basic Deployment" pattern item. | Compare items and drop the pattern. | P2 |
| FR-UML-043 | The system shall allow Nodes, Devices and Execution Environments to be nested inside one another, recording ownership. | Nest an Execution Environment in a Device in a Node and verify the Browser hierarchy. | P1 |
| FR-UML-044 | The system shall allow Node instances (Objects classified by a Node) with run-time states and values to appear on a Deployment diagram. | Create an instance of a Node, set a run state "status = online" and verify it is stored. | P1 |

Sources: [UML] "Deployment Diagram"; [FUND] "Deployment Toolbox" (page image).

## 8. Package diagram

Package diagrams show the organisation of the model into Packages and the dependencies among them, including import, merge and profile application.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-045 | The Package diagram element Toolbox shall provide Package, Profile (a Package stereotyped «profile») and Model (a Package stereotyped «model»). [unverified] | Open a Package diagram and drop each item; verify element types and stereotypes. | P1 |
| FR-UML-046 | The Package diagram relationship Toolbox shall provide Nesting, Package Merge, Package Import and Profile Application. | Create each connector between two Packages and verify its stored type. | P1 |
| FR-UML-047 | Dropping a Package on any diagram shall create a diagram object that references the Package and can show its contents compartment when the diagram option "Package Contents" is enabled. | Enable Package Contents on the diagram properties and verify the dropped Package lists its child elements. | P1 |
| FR-UML-048 | A Profile Application connector shall be drawn from a Package to a «profile» Package and stored as a profile application. | Create one and inspect its type. | P2 |

Sources: [UML] "Package Diagram".

## 9. Profile and Metamodel diagrams

A Profile diagram is any diagram inside a «profile» Package; it defines Stereotypes extending Metaclasses. The Metamodel diagram models MOF-style metamodels.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-049 | The Profile Toolbox shall provide the elements Profile (Package «profile»), Stereotype, Metaclass, Enumeration, Data Type and Model Pattern. | Open a diagram in a profile Package and verify each item creates the stated type. | P2 |
| FR-UML-050 | The Profile Toolbox shall provide the attribute items Diagram Property and Removed Attribute that add a stereotyped attribute to a Stereotype element. | Drop each onto a Stereotype and verify an attribute with the matching stereotype is added. | P2 |
| FR-UML-051 | The Profile Toolbox shall provide the relationships Extension, Generalize and Tagged Value. | Create each between Stereotype and Metaclass or Stereotype and verify the type. | P2 |
| FR-UML-052 | The Profile Toolbox shall provide Profile Helper items that create an MDG Technology package, Stereotypes and Metaclasses, a Toolbox profile, Toolbox pages and a Diagram profile. | Drop each helper and verify the corresponding structure is created. | P2 |
| FR-UML-053 | An Extension connector shall only be allowed from a Stereotype to a Metaclass or to another Stereotype; every Stereotype shall ultimately extend a Metaclass directly or through a chain of Generalizations. | Try to draw Extension from a Class to a Metaclass with strict syntax on and verify refusal; validate a Stereotype with no Metaclass chain and verify a violation. | P2 |
| FR-UML-054 | A Tagged Value connector from Stereotype S to Stereotype T shall define a reference-type (RefGUID) Tagged Value on S, named after the target role, restricted to elements with stereotype T. | Create the connector with target role "owner" and verify S gains a tag "owner" whose candidate values are only T-stereotyped elements. | P2 |
| FR-UML-055 | A Model Pattern element shall have the Tagged Values "pattern" (referencing a Package) and "rtf" (referencing a Document Artifact). | Drop a Model Pattern and inspect its tags. | P2 |
| FR-UML-056 | The Toolbox page "Metamodel" shall contain Package, Class, Enumeration, Primitive, and the page "Metamodel Relationships" shall contain Generalize, Associate, Compose, Aggregate. | Open a Metamodel diagram and compare items. | P2 |

Sources: [UML] "Profile Diagram"; [FUND] "Profile Toolbox", "Metamodel Toolbox" (page image).

## 10. Use Case diagram

Use Case diagrams capture the functional requirements of a subject as Use Cases and the Actors that interact with them. Default pages are "Use Case", "Use Case Relationships" and "Use Case Patterns".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-057 | The Toolbox page "Use Case" shall contain, in this order: Actor, Use Case, Test Case, Collaboration, Collaboration Use, Boundary (System Boundary), Package. | Open a Use Case diagram and compare items. | P1 |
| FR-UML-058 | The Toolbox page "Use Case Relationships" shall contain, in this order: Use, Associate, Generalize, Include, Extend, Realize, Invokes, Precedes. | Compare items. | P1 |
| FR-UML-059 | The Toolbox page "Use Case Patterns" shall contain the "Basic Use Case" pattern item. | Compare items. | P2 |
| FR-UML-060 | Invokes and Precedes shall be created as Dependency connectors with the stereotypes «invokes» and «precedes» respectively. | Create each and inspect type and stereotype. | P1 |
| FR-UML-061 | A Use Case shall own an ordered list of Extension Points, each a text string, editable from the element. | Add extension points "on startup" and "before connect" to a Use Case, reorder them and verify persistence. | P1 |
| FR-UML-062 | An Extend connector shall reference zero or more Extension Points of its target Use Case; selecting an extension point shall create a Note linked to the connector midpoint that names the extension point, and the system shall allow that Note to be shown or hidden. | Set an extension point on an Extend, verify the linked Note appears naming it, hide it and show it again. | P1 |
| FR-UML-063 | An Extend connector shall support an optional condition stored on the connector. [unverified] | Set a condition on an Extend and verify persistence. | P1 |
| FR-UML-064 | A Use Case shall support a rectangle notation option under which its attributes, operations, constraints and extension points compartments can be shown. | Switch a Use Case to rectangle notation and verify the compartments are available. | P1 |
| FR-UML-065 | An Actor shall support a rectangle notation option; on Sequence diagrams an Actor may be shown in either notation. | Toggle an Actor to rectangle notation and back. | P1 |
| FR-UML-066 | The Use relationship shall be distinct from Usage: Use is offered on Use Case pages, Usage on Class pages, and both are Dependency specialisations. | Create both and verify their stored types differ. | P1 |
| FR-UML-067 | The system shall provide the stereotyped Use Cases Test Case and Business Use Case. | Drop a Test Case and verify element type Use Case with the test case stereotype. | P1 |
| FR-UML-068 | The system shall allow a Use Case to be associated with Actors, to include and extend other Use Cases, to generalize Use Cases, and to be realized by Collaborations and other elements, with Association treated as the standard UML link between Actor and Use Case. | Validate a model containing each of these relationships and verify no violation. | P1 |

Sources: [UML] "Use Case Diagram", "Use Case", "Use Case Extension Points", "Extend", "Use"; [FUND] "Use Case Toolbox" (page image); [OMG] clause 18.

## 11. Activity diagram

Activity diagrams model behaviour as flows of control and data tokens between activity nodes. Default pages are "Activity", "Activity Relationships" and "Activity Patterns".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-069 | The Toolbox page "Activity" shall contain, in this order: Activity, Structured Activity, Action, Partition, Object, Central Buffer Node, Datastore, Decision, Merge, Send, Receive, Synch, Initial, Final, Flow Final, Region, Exception, Fork/Join (horizontal), Fork/Join (vertical). | Open an Activity diagram and compare items. | P1 |
| FR-UML-070 | The Toolbox page "Activity Relationships" shall contain, in this order: Control Flow, Object Flow, Interrupt Flow. | Compare items. | P1 |
| FR-UML-071 | The Toolbox page "Activity Patterns" shall contain the "Basic Activity" pattern item. | Compare items. | P2 |
| FR-UML-072 | An Activity diagram shall have a flow direction property with values None (default), Horizontal and Vertical; with Horizontal, Partitions span the full diagram width, with Vertical the full height. | Set each value on a diagram with two Partitions and verify the stored value and the Partition extent. | P1 |
| FR-UML-073 | The system shall allow creating a child Activity diagram under an Activity element. | Create an Activity, add a child Activity diagram, verify ownership. | P1 |
| FR-UML-074 | An Analysis diagram shall be offered as a simplified Activity diagram (section 25). | Create an Analysis diagram and verify its Toolbox. | P2 |

Sources: [UML] "Activity Diagram"; [FUND] "Activity Toolbox" (page image).

## 12. Activity elements

This section specifies the element types used on Activity, Analysis and Interaction Overview diagrams and their type-specific properties.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-075 | An Activity element shall be a Behavior that may own Actions, Activity Parameters, Partitions and a child Activity diagram. | Create an Activity with two Actions and a parameter and verify ownership in the Browser. | P1 |
| FR-UML-076 | An Activity shall store the properties Single Execution and Read Only and shall allow pre-conditions and post-conditions, settable on its advanced properties. [unverified] | Set each property, save and reopen; verify values. | P1 |
| FR-UML-077 | An Activity shall store a behaviour specification text field (used for duration in simulation) on its Behavior properties. | Enter a specification expression and verify it persists. | P4 |
| FR-UML-078 | The system shall allow an Activity to be stereotyped «process» to represent a business process (the Process element). | Drop Process from the Analysis page and verify an Activity with stereotype process. | P1 |
| FR-UML-079 | An Activity Parameter (Activity Parameter Node) shall be creatable as an embedded element on an Activity's border and shall store Type, Default Value, Direction (in, inout, out, return), Is Fixed value flag, multiplicity lower and upper bounds, Allow Duplicates, Is Ordered, Exception and Stream. | Add an Activity Parameter, set every listed property and verify persistence. | P1 |
| FR-UML-080 | An Action shall be an atomic executable node that cannot be decomposed and shall store an Action kind. | Create an Action and verify it has a kind property defaulting to Atomic. | P1 |
| FR-UML-081 | Dropping an Action from the Toolbox shall present a short list of common Action kinds plus "Other"; "Other" shall open a dialog listing every Action kind; an option shall suppress the list unless Ctrl is held while dragging. | Drop an Action, choose Other, pick ReadSelf; enable the suppress option and verify the list only appears with Ctrl+drag. | P1 |
| FR-UML-082 | The Action kind shall be changeable after creation from the Action's properties. | Change an Atomic Action to CallOperation and verify the kind persists. | P1 |
| FR-UML-083 | The system shall support the Action kinds Atomic, AcceptEvent, AcceptEventTimer, CallBehavior, CallOperation, SendSignal, BroadcastSignal, SendObject, AddStructuralFeatureValue, ClearStructuralFeature, ReadStructuralFeature, RemoveStructuralFeatureValue, WriteStructuralFeature, ReadSelf, CreateObject, DestroyObject, ReadVariable, WriteVariable, ClearVariable, AddVariableValue, RemoveVariableValue and ValueSpecification. | Create one Action of each kind and verify each kind is stored. | P1 |
| FR-UML-084 | The system shall additionally support the UML 2.5.1 Action kinds AcceptCall, Reply, RaiseException, ReadExtent, ReadIsClassifiedObject, ReclassifyObject, StartClassifierBehavior, StartObjectBehavior, TestIdentity, ReadLink, CreateLink, DestroyLink, ClearAssociation, ReadLinkObjectEnd, ReadLinkObjectEndQualifier, CreateLinkObject, Reduce, Unmarshall and Opaque. [unverified] | Create one Action of each kind and verify each kind is stored. | P2 |
| FR-UML-085 | An AcceptEvent Action shall own one or more Triggers, each with Name, Type (Call, Change, Signal, Time) and Specification, and a result output pin. | Add two Triggers of different types to an AcceptEvent Action and verify. | P1 |
| FR-UML-086 | An AcceptEventTimer Action shall store a time Specification expression. | Set a specification "10" and verify. | P1 |
| FR-UML-087 | SendSignal and BroadcastSignal Actions shall reference a Signal and store a list of argument bindings (Signal attribute, Value, bound input Action Pin); SendSignal shall additionally reference a target Action Pin. | Configure a SendSignal with a Signal, two argument bindings and a target pin; verify all values. | P1 |
| FR-UML-088 | A CallBehavior Action shall reference a Behavior (Activity, Interaction or StateMachine) and a CallOperation Action shall reference an Operation and a target Action Pin. | Configure each and verify the references. | P1 |
| FR-UML-089 | A SendObject Action shall have a request input pin and a target input pin. | Assign both pins and verify. | P1 |
| FR-UML-090 | Dragging an operation from the Browser onto a diagram shall create a CallOperation Action referencing it, whose displayed name is "Class::operation" when the Action's own name is empty, and which follows renames of the operation. | Drag an operation, then rename the operation and verify the Action label updates. | P1 |
| FR-UML-091 | The system shall allow the operation referenced by a CallOperation Action to be changed and the operation to be located in the Browser from the Action. | Re-target the Action to another operation and locate it; verify. | P1 |
| FR-UML-092 | Structural Feature Actions shall reference a structural feature (attribute, Port or Part) chosen with a property selector. | Set the feature of a ReadStructuralFeature Action and verify. | P1 |
| FR-UML-093 | Variable Actions shall store a "variable" Tagged Value naming the run-time variable. | Create a ReadVariable Action and verify the tag exists. | P4 |
| FR-UML-094 | A ValueSpecification Action shall store the value specification on its Action properties. | Set a value "42" and verify. | P1 |
| FR-UML-095 | An Action shall support local pre-conditions and post-conditions created as attached Constraint notes whose constraint type is Precondition or Postcondition. | Attach a precondition to an Action and verify the Constraint type. | P1 |
| FR-UML-096 | An Action shall store an Effect field and a flag to show the effect on the diagram. | Set an Effect expression and enable display; verify. | P4 |
| FR-UML-097 | An Action or Activity with a Decision Table shall be renderable as that Decision Table with rules as rows or as columns, and switchable back to normal notation. | Toggle the rendering options and verify each state persists. | P4 |
| FR-UML-098 | An Action Pin shall be an Object Node attached to an Action's border, with direction Input or Output, and shall store type, multiplicity, objectState (in-state), isControl, Exception and Stream flags. | Add an input pin and an output pin, set every property and verify. | P1 |
| FR-UML-099 | Action Pins of a CallBehavior or CallOperation Action shall be mappable one to one to the parameters of the referenced behaviour or operation through an Argument panel that is enabled only when the Action references a valid behaviour with parameters. | Map a pin to an Activity Parameter of the called Activity and verify the mapping; verify the panel is disabled for an Atomic Action. | P1 |
| FR-UML-100 | When a CallBehavior Action's classifier is set to an Activity, the system shall offer to create pins for the Activity's parameters through the Interaction Points list with a "Show Owned/Inherited" option. | Set the classifier, tick the parameter in Interaction Points and verify the pin is created. | P1 |
| FR-UML-101 | Actions of a specific kind shall expose kind-specific pin slots (for example target, result, value, object, request) that are assigned existing or newly created Action Pins; assigned pins shall be listed under the Action in the Browser even when not shown on the diagram. | On a ReadStructuralFeature Action assign object and result pins and verify they appear in the Browser. | P1 |
| FR-UML-102 | An Object Node shall be typed by a classifier (Instance Classifier, Ctrl+L) and Object Nodes connected by an Object Flow shall have compatible types, with incompatible types reported by Model Validation. [unverified] | Set the classifier of two Object Nodes to unrelated types, connect them and validate; verify a warning. | P1 |
| FR-UML-103 | A Central Buffer Node shall accept object tokens from multiple incoming Object Flows and offer them to multiple outgoing Object Flows; it shall not connect directly to Actions by Control Flow. | Validate a model with a Control Flow into a Central Buffer Node and verify a violation. | P2 |
| FR-UML-104 | A Datastore shall be a Central Buffer Node holding tokens persistently. | Create a Datastore and verify its type. | P1 |
| FR-UML-105 | Selection and transformation behaviour of an Object Flow or Datastore access shall be recordable as a Note attached to one or more flows, prefixed with the keyword «selection» or «transformation». | Attach a «selection» note to two Object Flows and verify both links. | P1 |
| FR-UML-106 | A Decision node shall allow a decisionInput Behavior and a decisionInputFlow (one incoming Object Flow) to be set, and the decisionInput shall be displayable through a Note linked to the "Decision Input" feature. | Set both properties, link a Note to Decision Input and verify. | P1 |
| FR-UML-107 | A Decision node shall be usable as a Merge (multiple incoming flows, one outgoing flow). | Connect two flows into a Decision and one out; validate without error. | P1 |
| FR-UML-108 | A Merge node shall have multiple incoming and one outgoing edge, all Control Flows or all Object Flows. | Validate a Merge with mixed incoming flow types and verify a violation. | P2 |
| FR-UML-109 | Fork/Join elements shall exist in horizontal and vertical orientations, each usable as a fork, a join or a combined join-fork. | Drop both variants and verify each can have several incoming and outgoing edges. | P1 |
| FR-UML-110 | Initial, Final (Activity Final) and Flow Final nodes shall be supported; Activity Final terminates the whole Activity while Flow Final terminates only the flow that reaches it. | Create each and verify the stored node kinds. | P1 |
| FR-UML-111 | Diagram-local control nodes (Initial, Final, Flow Final, Decision, Merge) shall move to the new parent Package together with their diagram when the diagram is moved to another Package. | Move a diagram containing a Decision and verify the Decision moves too. | P1 |
| FR-UML-112 | A Send element shall represent a send signal action and a Receive element an accept event action; a Receive shall be convertible to an Accept Time Event action. | Drop Receive, choose Accept Time Event, verify the kind changes. | P1 |
| FR-UML-113 | The Event element (State and Analysis pages) shall be created as a Send event (default) or a Receive event and shall be convertible with "Make Sender" and "Make Receiver". | Convert an Event in both directions and verify. | P1 |
| FR-UML-114 | A Synch element shall be available on Activity, Interaction Overview and StateMachine diagrams. | Drop Synch on each diagram type. | P1 |
| FR-UML-115 | Dropping a Structured Activity shall offer Loop Node, Conditional Node and Other; Other shall offer Simple Composite Activity, Loop Node, Conditional Node, Structured Activity Node and Sequential Node. | Create each of the five types and verify stored types. | P1 |
| FR-UML-116 | A Structured Activity Node shall own the nodes and edges placed inside it, may nest other Structured Activity Nodes, and shall store a Must Isolate flag. | Place Actions and a Loop Node inside, verify ownership and set Must Isolate. | P1 |
| FR-UML-117 | A Sequential Node shall order its contained executable nodes sequentially; adding a child diagram shall convert it to a simple composite Activity. | Add a child diagram to a Sequential Node and verify the type change. | P2 |
| FR-UML-118 | A Loop Node shall have Setup, Test and Body partitions and shall store Must Isolate, Tested First, Decider (output pin of Test), Loop Variable Input (input pins), Loop Variable, Body Output and Result (output pins). | Create a Loop Node, populate all three partitions and all pin slots, and verify persistence. | P1 |
| FR-UML-119 | An element in a Loop Node or Conditional Node shall belong to the partition whose top edge it lies wholly below; an element overlapping two partitions belongs to the upper partition. | Place an Action overlapping Setup and Test and verify it is listed under Setup. | P1 |
| FR-UML-120 | Contents of Loop and Conditional Node partitions shall stay aligned to the partition's top left when the node is resized, and the node shall not shrink below its content ("best fit"). | Shrink a Loop Node below its content and verify it snaps to best fit. | P1 |
| FR-UML-121 | A Conditional Node shall own one or more Clauses, each with a Test and a Body partition, a Decider pin, a Body Output pin, and predecessor and successor clauses; the node shall own a Result pin and a Must Isolate flag. | Create a node with three clauses, delete the second, verify renumbering to Clause 1 and Clause 2 and removal of the deleted clause's contents. | P1 |
| FR-UML-122 | The Region item shall create either an Expansion Region or an Interruptible Activity Region, chosen on drop. | Drop Region and create one of each. | P1 |
| FR-UML-123 | An Expansion Region shall store a mode of parallel, iterative or stream, chosen on creation and changeable later, and shall own input and output Expansion Nodes. | Create a region in stream mode, change it to iterative and verify. | P1 |
| FR-UML-124 | An Action or Activity shall be convertible to Expansion Node notation, indicating it consists of an Expansion Region. | Apply the conversion and verify the stored flag. | P2 |
| FR-UML-125 | An Interruptible Activity Region shall contain activity nodes and be the scope of one or more Interrupt Flows leaving the region. | Draw an Interrupt Flow from an Action inside the region to an Action outside and verify it is stored as interrupting the region. | P1 |
| FR-UML-126 | An Exception Handler element shall be connected from its protected node by an Interrupt Flow and shall own an input Object Node for the exception. | Create a protected Action, an Exception Handler and the Interrupt Flow; validate and verify no violation. | P1 |
| FR-UML-127 | An Activity Partition element shall default to horizontal orientation, be convertible to vertical, be dockable by default and may represent an element (its classifier). | Create a Partition, switch to vertical, set its represented Class and verify. | P1 |
| FR-UML-128 | An Activity element shall support feature partitions defined by name ("Partition Activity") that partition the Activity's own content and can be shown or hidden on the element. | Define two partitions on an Activity, toggle display and verify. | P1 |
| FR-UML-129 | Partitions shall group nodes without affecting token flow semantics. | Validate a flow crossing partitions and verify no violation. | P1 |
| FR-UML-130 | Control Flow and Object Flow connectors shall store a Guard and a Weight. | Set guard "ok" and weight "2" on each and verify. | P1 |
| FR-UML-131 | An Object Flow shall be creatable from a Control Flow or Transition by setting an ObjectFlow flag on the connector properties. | Set the flag on a Control Flow and verify the connector type becomes Object Flow. | P1 |

Sources: [UML] "Action", "Action Types", "Variable Actions", "Local Pre/Post Conditions", "Class Operations in Diagrams", "Action Pin", "Assign Action Pins", "Activity", "Activity Notation", "Activity Parameter Nodes", "Activity Partition", "Central Buffer Node", "Datastore", "Decision", "Event", "Exception", "Expansion Node", "Expansion Region", "Final", "Flow Final", "Fork/Join", "Initial", "Interruptible Activity Region", "Merge", "Object Node", "Partition", "Receive", "Region", "Send", "Structured Activity", "Loop Node", "Conditional Node", "Control Flow", "Object Flow", "Interrupt Flow"; [OMG] clauses 15 and 16.

## 13. StateMachine diagram

StateMachine diagrams (formerly State diagrams, also called State Charts) show how an element moves between States in response to triggers, constrained by guards. Default pages are "State", "State Relationships" and "State Additional".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-132 | The Toolbox page "State" shall contain, in this order: State, State Machine, Initial, Final, History, Synch, Object, Choice, Junction, Entry, Exit, Terminate, Fork/Join (horizontal), Fork/Join (vertical). | Open a StateMachine diagram and compare items. | P1 |
| FR-UML-133 | The Toolbox page "State Relationships" shall contain, in this order: Transition, Object Flow. | Compare items. | P1 |
| FR-UML-134 | The Toolbox page "Additional" of the State Toolbox shall contain, in this order: Event, Signal, Trigger. | Compare items. | P1 |
| FR-UML-135 | A State shall be a simple State unless it contains Substates or Regions, in which case it is a Composite State; both shall be created from the same State item. | Create a State, nest two States inside it and verify it is reported as composite. | P1 |
| FR-UML-136 | A State shall own exactly three behaviour slots entry, do and exit, each holding either free text or a reference to a Behavior element or operation, edited on a Behavior tab shown only for States. | Set entry to text, do to an Activity reference and exit to text; reopen and verify. | P1 |
| FR-UML-137 | A State shall own internal transitions (Internal Triggers), each with trigger, guard and effect, listed in the State's internal behaviour compartment together with entry, do and exit. | Add two internal transitions with the same trigger and different guards and verify both are stored. | P1 |
| FR-UML-138 | A self Transition shall be convertible to an internal Transition by setting its kind property to "internal", after which it is removed from the diagram as a line and shown inside the State. | Create a self transition, set kind internal and verify it disappears as a line and appears in the compartment. | P1 |
| FR-UML-139 | The Transition kind property shall accept external, internal and local. [unverified] | Set each value and verify persistence. | P1 |
| FR-UML-140 | A State or StateMachine element shall be subdividable into Regions ("Define Concurrent Substates"), each with an optional name (default anonymous); the State is orthogonal when it has two or more Regions. | Create two named Regions and one anonymous Region and verify. | P1 |
| FR-UML-141 | Vertices placed in a Region shall be owned by that Region; dragging a State to another Region shall require an explicit "Move embedded element to region" confirmation. | Drag a State between Regions and verify the confirmation and resulting ownership. | P1 |
| FR-UML-142 | A StateMachine element shall be a container for States and may itself own Regions, Entry Points and Exit Points on its border. | Add Regions and Entry/Exit points to a StateMachine and verify. | P1 |
| FR-UML-143 | A StateMachine shall be markable as a Protocol StateMachine through a "Protocol StateMachine" flag on its Behavior properties, after which it carries the «protocol» keyword. | Set the flag and verify the keyword is stored and shown. | P1 |
| FR-UML-144 | The system shall support the pseudostates Initial, Choice, Junction, Shallow History, Deep History, Entry Point, Exit Point, Terminate, Fork and Join, and the Final State. | Create each kind and verify the stored kind. | P1 |
| FR-UML-145 | A History pseudostate shall be created as shallow and be convertible to deep through the element's advanced options; a composite State shall hold at most one shallow and one deep History. | Convert a History to deep; validate a State with two deep Histories and verify a violation. | P1 |
| FR-UML-146 | Each Region shall contain at most one Initial pseudostate. | Validate a Region with two Initials and verify a violation. | P2 |
| FR-UML-147 | Transitions leaving a Fork or entering a Join shall not carry triggers or guards. | Try to set a guard on a Fork segment and verify it is refused or flagged by validation. | P1 |
| FR-UML-148 | The system shall allow each Transition into or out of a Junction or Choice to carry a guard, and shall accept the predefined guard "else" on an outgoing Transition of a Choice, whose guards are evaluated dynamically. | Create a Choice with guarded outgoing transitions including else and verify persistence. | P1 |
| FR-UML-149 | Entry Point and Exit Point pseudostates shall be addable to the border of a State, StateMachine or composite frame through "New Child Element". | Add both to a State border and verify they are owned by the State. | P1 |
| FR-UML-150 | A State whose classifier is a StateMachine (Submachine State, set with Ctrl+L) shall support Connection Point References created as Entry or Exit points on its border; editing one shall list the classifier StateMachine's Entry (or Exit) points as checkboxes, allowing one or more to be referenced. | Create a submachine State, add an entry connection point reference and tick two classifier entry points; verify both references persist. | P1 |
| FR-UML-151 | A Transition shall store Guard, Effect (free text or, when "Effect is a Behavior" is set, a reference to an Activity or other Behavior), and a list of Triggers each with Name, Type (Call, Change, Signal, Time) and Specification. | Create a Transition with two triggers, a guard and a behaviour effect; verify all values. | P1 |
| FR-UML-152 | A Trigger referenced by a Transition shall be selectable from existing Trigger elements in the model, and the system shall locate the Triggers associated with a Transition in the Browser. | Select an existing Trigger for a Transition and use the locate command; verify the Trigger is highlighted. | P1 |
| FR-UML-153 | A Trigger element shall store Type (Call, Change, Signal, Time), Specification (text or a referenced Operation, Signal or event) and a list of Ports. | Create a Trigger element with type Signal, a referenced Signal and two Ports; verify. | P1 |
| FR-UML-154 | Triggers created in a StateMachine table shall be stored as Event elements while triggers created elsewhere are stored as Trigger elements. | Create a trigger from a state table and one from a Transition, and verify their element types. | P2 |
| FR-UML-155 | A State shall optionally show a compartment separator line whenever it has features, and globally when the "Show State Compartment" preference is on. | Toggle the preference and verify the state compartment flag. | P1 |
| FR-UML-156 | The child diagram of a composite State shall be displayable inside a labelled frame, either opened separately or shown in the context of the parent diagram ("Show Composite Diagram"), and the frame shall be hideable. | Open a composite State's child diagram, hide and show its frame, then show it within the parent diagram. | P2 |
| FR-UML-157 | Object Flow connectors shall be allowed between States and Objects on a StateMachine diagram. | Connect a State to an Object with Object Flow and verify. | P1 |

Sources: [UML] "StateMachines", "Pseudostates", "Regions", "Create a Connection Point Reference", "State", "Composite State", "History", "Junction", "Choice", "Fork", "Join", "Entry Point", "Exit Point", "Terminate", "Trigger", "Transition", "Internal Transition"; [FUND] "State Toolbox" (page image); [OMG] clause 14.

## 14. StateMachine table view

A StateMachine can be displayed and edited as a table instead of a diagram. The table is a second view of the same model content.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-158 | A StateMachine diagram shall be switchable between Diagram, Table (State-Next State), Table (State-Trigger) and Table (Trigger-State) presentations. | Switch through all four and verify each renders the same model data. | P2 |
| FR-UML-159 | In State-Trigger format rows shall be States, columns Triggers and each cell the Transition (target State and guard); Trigger-State shall transpose this. | Build a two-state, two-trigger machine and verify cell contents in both formats. | P2 |
| FR-UML-160 | In State-Next State format rows and columns shall both be States and each cell shall show trigger, guard and effect of the Transition from row to column. | Verify cell contents for a known Transition. | P2 |
| FR-UML-161 | The trigger heading row shall end with a "<None>" column for Transitions with no trigger. | Create a triggerless Transition and verify it appears under None. | P2 |
| FR-UML-162 | Table options shall include Transition Cell Width, Transition Cell Height, Left Edge Cell Width, Top Edge Cell Height, title cell colour, enumeration cell colour, transition cell colour, highlight of zones related to the selected transition, highlight colour, distinct target zone colour, always display an empty state zone, enable state enumeration with prefix (default "S", numbering from 0) and enable event enumeration with prefix (default "E", numbering from 0), with Restore Defaults and Apply. | Change each option, apply, and verify persistence and effect. | P2 |
| FR-UML-163 | The whole table shall be selectable (Ctrl+A or double-click top left cell), movable by drag or Shift+arrow keys and resizable by Ctrl+arrow keys or handles. | Perform each action and verify the stored table position and size. | P2 |
| FR-UML-164 | New Triggers shall be insertable from the top left cell (+ on "Event", or "Add Trigger"), with Insert before a selected Trigger, and with "Insert New Trigger Before" and "Insert New Trigger After". | Insert triggers by each method and verify order. | P2 |
| FR-UML-165 | New States shall be insertable from the top left cell (+ on "State", or "Add State"), with Insert above a selected State, with "Insert New State Before" and "Insert New State After", and by Toolbox drop of State, Initial, Final, Entry, Exit or Terminate onto the table background (appends) or onto a State cell (inserts above). | Insert states by each method and verify. | P2 |
| FR-UML-166 | A Substate shall be addable to a State cell ("Add Substate"), and dragging a State cell onto another shall make it a Substate; "Remove Parent Relation" or dragging onto the top left cell shall make it top-level again. | Perform both operations and verify ownership changes. | P2 |
| FR-UML-167 | Transitions shall be insertable in a cell from its context menu (choosing the target State in State-Trigger formats, "Insert Transition" in State-Next State) or by clicking the Transition tool on a cell; dragging a Transition to another cell shall change its source, target or trigger. | Create and drag a Transition and verify its source, target and trigger. | P2 |
| FR-UML-168 | Guard and effect shall be editable in place in a transition cell, with an ellipsis placeholder when empty. | Edit a guard in place and verify. | P2 |
| FR-UML-169 | State and Trigger title cells shall be reorderable by "Order" menu commands and Shift+arrow keys. | Reorder and verify the stored order. | P2 |
| FR-UML-170 | An empty cell shall accept a legend symbol I (Ignore) or N (Never Happen) via the I or N key or context menu, removable with Delete. | Set and remove both legends and verify persistence. | P2 |
| FR-UML-171 | The system shall locate a selected State, Trigger or Transition from the table in the StateMachine diagram and vice versa; the locate command shall be disabled for a Trigger not present on the diagram. | Locate in both directions and verify. | P2 |
| FR-UML-172 | Deleting a Trigger from the table shall delete it from the model and shall not be undoable. | Delete a trigger and verify it is gone from the Browser and Undo is unavailable. | P2 |
| FR-UML-173 | The table shall be exportable to a CSV file. | Export and compare the file content with the table. | P3 |
| FR-UML-174 | The table view shall be simulatable in the same way as the diagram, highlighting active States, candidate next States, active Transitions and Triggers, with non-active States grey. | Run a simulation in table view and verify highlighting. | P4 |

Sources: [UML] "StateMachine Table" through "StateMachine Table Simulation".

## 15. Sequence diagram

Sequence diagrams show Interactions as Messages exchanged between Lifelines over time. Default pages are "Interaction", "Interaction Relationships" and "Additional".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-175 | The Toolbox page "Interaction" shall contain, in this order: Actor, Lifeline, Boundary, Control, Entity, Fragment, Endpoint, Diagram Gate, State/Continuation. | Open a Sequence diagram and compare items. | P1 |
| FR-UML-176 | The Toolbox page "Interaction Relationships" shall contain, in this order: Message, Self-Message, Call, Recursion. | Compare items. | P1 |
| FR-UML-177 | The Toolbox page "Additional" of the Interaction Toolbox shall contain the Interaction element. | Compare items. | P1 |
| FR-UML-178 | A Lifeline shall be an Object element with the stereotype «Lifeline» and an optional Instance Classifier; Lifelines shall have no multiplicity. | Drop a Lifeline, set its classifier and verify type, stereotype and classifier. | P1 |
| FR-UML-179 | Any element dropped on a Sequence diagram shall be given a lifeline (dashed stem); Actor, Boundary, Control and Entity shall be usable as sequence elements. | Drop an Actor and a Class and verify both gain lifelines. | P1 |
| FR-UML-180 | Sequence elements shall be arranged horizontally and Messages ordered vertically; the vertical order of Messages shall define their sequence. | Reorder two Messages and verify their stored sequence numbers swap. | P1 |
| FR-UML-181 | A Message shall store: name or referenced operation of the target classifier (including inherited operations when "Show Inherited Methods" is set), Parameters, Argument(s), Return Value, Assign To (source attribute or free text), Stereotype, Alias, Condition, Constraint, Is Iteration, Start New Group, Synch (Synchronous or Asynchronous), Kind (Call or Signal), Lifecycle (none, New, Delete) and Is Return. | Create a Message, set every field and verify persistence. | P1 |
| FR-UML-182 | Selecting a Message operation shall offer an action to define a new operation on the target classifier; creating a Message without choosing an operation shall not add an operation. | Create a Message with a free name and verify the target class has no new operation; then add one via the dialog. | P1 |
| FR-UML-183 | Setting Synch to Synchronous shall disable Kind (synchronous messages are always calls). | Set Synchronous and verify Kind is disabled. | P1 |
| FR-UML-184 | Setting Synch to Asynchronous and Kind to Signal shall disable Return Value and Assign To, replace the operation selector with a Signal selector, and accept arguments for the Signal's attributes. | Configure an asynchronous signal message with a Signal and arguments; verify. | P1 |
| FR-UML-185 | Is Iteration shall mark the Message as repeated while its condition is true, shown with an asterisk prefix on the condition. | Set Is Iteration with a condition and verify the stored flag. | P1 |
| FR-UML-186 | Lifecycle New shall mark the Message as creating its target Lifeline and Lifecycle Delete shall mark it as destroying its target. | Set both and verify. | P1 |
| FR-UML-187 | A Self-Message shall create a nested activation on the same Lifeline; a second Self-Message with Is Return set shall represent the return from it. | Create a Self-Message and a return Self-Message; verify activation levels. | P1 |
| FR-UML-188 | A Call shall be a Message that continues the source's existing activation rather than starting a new one. | Create Message then Call from the same lifeline and verify activation continuity. | P1 |
| FR-UML-189 | A Recursion shall be a Message type representing a recursive call on one Lifeline. | Create a Recursion and verify its type. | P1 |
| FR-UML-190 | The system shall maintain activation (execution specification) extents per Lifeline automatically, with per-Message overrides: Start New Message Group, Extend Source Activation Down, Extend Source Activation Up, End Source Activation, End Target Activation, Raise Activation Level and Lower Activation Level, and an option to suppress activations on the diagram. | Apply each override and verify the stored activation data. | P1 |
| FR-UML-191 | "Branch with Previous Message" shall make a Message share its source anchor with the preceding Message to show pre-UML 2 concurrency, and be reversible. | Apply and remove the option and verify. | P2 |
| FR-UML-192 | Messages shall be numbered hierarchically (for example 1, 1.1, 1.2, 2) by group and activation level, with numbering shown when the "Show Sequence Numbering" preference is on. | Enable numbering and verify numbers for a nested call structure. | P1 |
| FR-UML-193 | Sequence preferences shall include: Default page layout is Landscape, Show Sequence Numbering, Assume right to left messages are Return, Default concurrency is Asynchronous, Enable tooltips when re-ordering messages, focus of control width (0 to 20), Assume message returns, GarbageCollect, and caption font name and size with a "Use System" override. | Change each preference and verify its effect on newly created Messages. | P1 |
| FR-UML-194 | When GarbageCollect is on, Lifelines of elements with a defined lifecycle shall be truncated with a destruction mark after their last Message. | Enable and verify the truncation flag. | P1 |
| FR-UML-195 | Dragging a Message vertically shall move it and all Messages and Fragments below it by the same amount; with the "Reorder Messages" option or Shift (Alt on Windows) held, passing another Message shall swap their order. | Drag with and without the modifier and verify order. | P1 |
| FR-UML-196 | A Message shall have timing details: Duration Constraint, Duration Constraint Between Messages, Duration Observation, Timing Constraint and Timing Observation; a Duration Constraint shall allow the Message to be sloped (not beyond the target lifeline and not under 5 degrees). | Set each timing detail and slope a Message; verify. | P2 |
| FR-UML-197 | A General Ordering shall be creatable from a Message to a later Message, more than one per Message. | Create two General Orderings from one Message and verify. | P2 |
| FR-UML-198 | Co-Region notation shall be settable on a Message end with options Start at head, End at head, Start at tail, End at tail. | Apply each option and verify. | P2 |
| FR-UML-199 | Message labels shall be individually hideable through a Label Visibility dialog. | Hide one label and verify persistence. | P1 |
| FR-UML-200 | The top margin of a Sequence diagram shall default to 50 units and be settable from 30 to 250 units. | Set 30 and 250, reject 20, verify. | P1 |
| FR-UML-201 | Child Parts and Ports of a sequence element shall be showable as inline sequence elements under the parent through the Interaction Points list. | Tick a Port in Interaction Points and verify it becomes an inline lifeline. | P2 |
| FR-UML-202 | Dropping a classifier from another Package onto a Sequence or Communication diagram shall offer to paste it as an instance (Object) in the diagram's Package. | Drop a Class, choose instance and verify a new Object in the diagram Package. | P1 |
| FR-UML-203 | A Message shall be usable as an Information Flow realization (section 21). | Realize an Information Flow on a Message and verify. | P2 |
| FR-UML-204 | Model Validation shall report a Sequence violation when a Message references an operation that does not belong to the target Lifeline's classifier. | Change a lifeline classifier after setting a Message operation and validate. | P2 |
| FR-UML-205 | An Endpoint shall be the target of a lost Message or source of a found Message. | Draw a Message to an Endpoint and verify it is stored as lost. | P1 |
| FR-UML-206 | A Diagram Gate shall be a message end on the boundary of an Interaction, Interaction Occurrence or Combined Fragment. | Connect a Message to a Gate on a Fragment and verify. | P1 |
| FR-UML-207 | The State/Continuation item shall prompt for State Invariant or Continuation; a State Invariant attached near a Lifeline shall snap to its centre and move with it. | Create each; move the lifeline and verify the invariant follows. | P1 |
| FR-UML-208 | A Continuation shall be usable in seq and alt Combined Fragments, matching continuations by name. | Create two same-named Continuations and verify. | P2 |
| FR-UML-209 | The Fragment item shall create a Combined Fragment with an interaction operator chosen from alt, opt, break, par, loop, critical, neg, assert, strict, seq, ignore and consider, and one or more operands each with a guard (interaction constraint). | Create one fragment per operator and verify. | P1 |
| FR-UML-210 | Operand order shall be changeable with up and down controls when the Fragment is selected. | Reorder operands and verify. | P1 |
| FR-UML-211 | A loop operand guard shall accept minint and maxint iteration bounds and a Boolean condition. | Set "loop(1,5) [x>0]" and verify persistence. | P1 |
| FR-UML-212 | ignore and consider fragments shall store the list of message names ignored or considered. [unverified] | Set message names and verify. | P2 |
| FR-UML-213 | Messages within a Fragment or operand shall remain contained when moved vertically and the Fragment shall resize to keep them; Alt-drag shall move a Message out of a Fragment. | Move a contained Message and verify containment. | P1 |
| FR-UML-214 | A selected Fragment shall offer "move freely" and "move contents" modes, and nested Fragments shall resize with their container unless in move-freely mode. | Toggle modes and verify behaviour. | P1 |
| FR-UML-215 | A ref Fragment (Interaction Occurrence) shall be created by dragging a diagram from the Browser onto the Sequence diagram. | Drag a Sequence diagram and verify an Interaction Occurrence referencing it. | P1 |
| FR-UML-216 | An Interaction Occurrence shall reference an Interaction element and store actual arguments on a Call tab, and the referenced Interaction shall be changeable. | Set arguments and retarget; verify. | P1 |
| FR-UML-217 | An Interaction element shall be a behavior of its owning classifier, contain Sequence, Communication or Timing diagrams, have parameters and return type, and be usable as classifier of an Interaction Occurrence or CallBehavior Action; it shall be created through element context menus rather than by Toolbox drop. | Create an Interaction under a Class, add a Sequence diagram and parameters; verify. | P1 |
| FR-UML-218 | Fragment, Interaction Occurrence and Partition fills shall support opacity levels 0, 25, 50, 75 and 100 percent. | Set each level and verify persistence. | P1 |

Sources: [UML] "Sequence Diagram" through "Inline Sequence Elements", "Combined Fragment", "Create a Combined Fragment", "Interaction Operators", "Gate", "Endpoint", "State/Continuation", "Continuation", "State Invariant", "Interaction", "Interaction Occurrence", "Lifeline", "Message", "Recursion"; [UI] "Sequence Diagram Options"; [OMG] clause 17.

## 16. Communication diagram

Communication diagrams show the same Interactions as Sequence diagrams, laid out by link rather than by time, with hierarchical message numbering. Default pages are "Communication" and "Communication Relationships".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-219 | The Toolbox page "Communication" shall contain, in this order: Actor, Object, Boundary, Control, Entity, Package. | Open a Communication diagram and compare items. | P1 |
| FR-UML-220 | The Toolbox page "Communication Relationships" shall contain, in this order: Associate, Realize, Nesting. | Compare items. | P1 |
| FR-UML-221 | A Communication Message shall always be attached to an Association between the two instances; Messages shall be added from the Association's context menu in either direction. | Create an Association, add a Message in each direction and verify both reference the Association. | P1 |
| FR-UML-222 | Communication Messages shall be addable on Communication, Analysis, Interaction Overview, Object, Activity and StateMachine diagrams. | Add one on an Object diagram and verify. | P1 |
| FR-UML-223 | Communication Messages shall be numbered hierarchically with the default pattern 1, 2, 2.1, 2.2, 3, and shall support multi-level patterns such as 2.1, 2.1.1. | Build a nested set and verify numbers. | P1 |
| FR-UML-224 | Setting "Start New Group" on a Message shall start a new numbering group from that Message onward. | Set it on the third of four messages and verify numbering 1.1, 1.2, 2.1, 2.2. | P1 |
| FR-UML-225 | A "Sequence Communication Messages" dialog shall move a Message up or down in sequence and left or right in nesting level. | Use each move and verify the resulting numbers. | P1 |
| FR-UML-226 | Message names on a Communication diagram shall offer the operations of the target's classifier. | Verify the operation list for a classified target. | P1 |
| FR-UML-227 | Communication message colouring shall be enabled by a "Use Communication Message Coloring" preference with one colour per message group. | Enable it and set colours; verify the stored settings. | P2 |

Sources: [UML] "Communication Diagram" through "Re-Order Messages"; [FUND] "Communication Toolbox" (page image); [UI] "Communication Message Colors".

## 17. Timing diagram

Timing diagrams show State and Value Lifelines changing over a time axis, with Messages between them. Default pages are "Timing" and "Timing Relationships".

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-228 | The Toolbox page "Timing" shall contain, in this order: State Lifeline, Value Lifeline, Message Label, Message Endpoint, Diagram Gate. | Open a Timing diagram and compare items. | P1 |
| FR-UML-229 | The Toolbox page "Timing Relationships" shall contain Message. | Compare items. | P1 |
| FR-UML-230 | A Timing diagram shall have a timeline range with numeric Start Time and End Time (start less than end), Time Units text and a Suppress In Diagram flag. | Set range 0 to 100 in "ms" and verify; reject start 100 end 0. | P1 |
| FR-UML-231 | A Timing diagram shall have a timeline start position from 80 (default) to 300 pixels shared by all lifelines. | Set 150, reject 50 and 400, verify. | P1 |
| FR-UML-232 | A State Lifeline shall own an ordered list of discrete states shown on its y-axis and a list of transition points. | Add states On and Off, reorder them and verify. | P1 |
| FR-UML-233 | A Value Lifeline shall own an ordered list of states of which only the first is shown until transitions reference others; its states shall be edited only through the Configure Timeline dialog. | Add three states and verify only the first appears without transitions. | P1 |
| FR-UML-234 | Each transition point shall store At Time, Transition To, Event, Time Constraint, Duration Constraint, Time Observation and Duration Observation; the first transition on a Value Lifeline is fixed at time 0. | Create a transition with all fields and verify; attempt to change the first Value Lifeline time and verify refusal. | P1 |
| FR-UML-235 | Transitions on a State Lifeline shall be created, moved in time, moved between states, merged with the nearest transition on any lifeline, and deleted, directly on the timeline; moving a transition to the same state as the previous one deletes it. | Perform each operation and verify the stored transition list. | P1 |
| FR-UML-236 | A Configure Timeline dialog shall manage states (add, rename, delete, reorder) and transitions (add, edit, delete) for a lifeline. | Use the dialog to perform each operation. | P1 |
| FR-UML-237 | A Numeric Range Generator shall replace all states and transitions of a lifeline with numeric states from Low Value to High Value by Step Value with Units, after confirmation; Low shall be less than High and Step positive and smaller than the range. | Generate 0 to 10 step 2 and verify six states; reject step 0. | P2 |
| FR-UML-238 | Time Intervals shall be creatable on the interval bar (context menu, Shift-click, or from a transition), shall span all lifelines, may meet but not overlap, and shall be movable, resizable and deletable without deleting transitions. | Create two meeting intervals, try to overlap them and verify refusal. | P2 |
| FR-UML-239 | Time Intervals shall be compressible and expandable individually and all at once; compressing a timeline segment from a transition shall create and compress an interval to the next transition. | Compress and expand and verify stored flags. | P2 |
| FR-UML-240 | Interval operations shall include Select, Deselect, Toggle Interval Selection, Compress, Remove, Copy, Cut, Cut and Remove Time, Delete, Delete and Remove Time, Insert Time, Paste Combine, Paste Remove and Paste Insert; pasting creates missing states and never leaves two consecutive transitions to the same state. | Exercise each operation on two lifelines and verify transitions. | P2 |
| FR-UML-241 | Shift-dragging selected intervals shall shift their transitions in time, stopping at collisions with stationary transitions. | Shift a transition into another and verify it stops. | P2 |
| FR-UML-242 | A Timing Message shall connect a point on a source lifeline to a transition on the target lifeline and store Start, End, Start Time, End Time, Name, Time Observation, Duration Observation, Transition To, Event, Time Constraint and Duration Constraint; its target end shall always attach to a transition, snapping to the nearest one when none is given. | Create a Message with no target transition and verify it attaches to the nearest transition. | P1 |
| FR-UML-243 | A Message Label pair with matching names shall represent one Message between two lifelines. | Create two labels named "m1" connected to different lifelines and verify they are linked by name. | P2 |
| FR-UML-244 | A Message Endpoint shall represent a message start or end at an undefined point outside a lifeline; a Diagram Gate shall represent a defined point on an Interaction Fragment border. | Create Messages to both and verify. | P1 |

Sources: [UML] "Timing Diagram" through "Create a Timing Message", "State Lifeline", "Value Lifeline", "Message Label", "Message Endpoint"; [FUND] "Timing Toolbox" (page image).

## 18. Interaction Overview diagram

Interaction Overview diagrams are Activity-style control flows whose nodes are Interactions and Interaction Occurrences.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-245 | The Interaction Overview Toolbox shall provide the elements Diagram Frame and Interaction Occurrence and the connector Control Flow. | Open an Interaction Overview diagram and verify these items. | P1 |
| FR-UML-246 | The Interaction Overview control nodes page shall provide Initial, Decision, Merge, Synch, Fork/Join (horizontal), Fork/Join (vertical), Flow Final and Final. | Verify the items. | P1 |
| FR-UML-247 | An Interaction element placed on an Interaction Overview diagram shall show its contained Sequence, Timing, Communication or Interaction Overview diagram inline. | Place an Interaction with a Sequence diagram and verify the inline content reference. | P2 |
| FR-UML-248 | Dragging an Interaction diagram from the Browser shall create an Interaction Occurrence (ref frame) referencing it. | Drag a Sequence diagram and verify the Occurrence. | P1 |
| FR-UML-249 | Messages shall not be offered on Interaction Overview diagrams. | Verify the Message tool is absent. | P1 |

Sources: [UML] "Interaction Overview Diagram", "Interaction", "Interaction Occurrence", "Message".

## 19. Structural element catalogue

This section specifies the structural element types and their type-specific semantic properties. Generic element properties (name, alias, notes, status, author, version, phase, keywords, complexity, Tagged Values) are owned by the modeling fundamentals chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-250 | A Class shall own attributes, operations, receptions, Ports, Parts, nested classifiers, owned behaviours (StateMachines, Activities, Interactions) and child diagrams, and shall store the flags Abstract, Is Leaf, Is Root, Is Active and multiplicity. [unverified] | Set each flag and add one of each owned item; verify. | P1 |
| FR-UML-251 | An Active Class shall be designated by the Is Active flag on the Class details. | Set the flag and verify persistence. | P1 |
| FR-UML-252 | A Class (and other classifiers) shall own an ordered list of template parameters, each with Name, Type, Constraint (constraining classifier) and Default (the constraining classifier or a descendant). | Add two template parameters with constraint and default and verify. | P1 |
| FR-UML-253 | A Class shall be usable as the Class part of an Association Class (section 21). | Create an Association Class and verify the Class part. | P1 |
| FR-UML-254 | The system shall support web-modeling stereotyped Classes (section 33) and analysis stereotyped Classes «boundary», «control» and «entity». | Apply each stereotype to a Class and verify. | P1 |
| FR-UML-255 | An Interface shall own operations, attributes and receptions, shall not be instantiable, and shall be switchable between rectangle notation and circle ("lollipop") notation. [unverified] | Toggle circle notation and verify; try to classify an Object by an Interface and verify a validation message. | P1 |
| FR-UML-256 | A Realization to an Interface shown in circle notation shall be drawn without a target arrowhead. | Toggle circle notation on a realized Interface and verify the connector's arrowhead flag. | P1 |
| FR-UML-257 | When a Generalization or Realization is added from a Class to a Class or Interface with overridable features, the system shall offer an Override Operation dialog (preference controlled). | Realize an Interface with two operations and verify the dialog lists them. | P1 |
| FR-UML-258 | A Data Type shall be a classifier whose instances are identified only by value and which may own attributes and operations. | Create a Data Type with attributes and verify. | P1 |
| FR-UML-259 | An Enumeration shall own enumeration literals (attributes flagged Is Literal) and may own attributes and operations. | Add three literals and verify the Is Literal flag. | P1 |
| FR-UML-260 | A Primitive shall be a data type without substructure; the deprecated Metamodel Primitive shall still be readable. | Create a Primitive and verify its type. | P1 |
| FR-UML-261 | A Signal shall own attributes that define the data it carries. | Add attributes to a Signal and verify. | P1 |
| FR-UML-262 | A Reception shall be a feature of a Class or Interface derived from a Signal: its name equals the Signal name, its parameters are the Signal's attributes, and changes to the Signal propagate to the Reception. | Create a Reception from a Signal, rename the Signal and add an attribute; verify both reflect on the Reception. | P1 |
| FR-UML-263 | A Reception shall be creatable by dropping a Signal onto a Class or Interface or from the Receptions page of the features editor, and shall store Scope, Stereotype, Alias, Concurrency (Sequential default, Guarded, Synchronous), Abstract, Static, a Behavior and redefinitions. | Create one by drop, set every property and verify. | P1 |
| FR-UML-264 | A Component shall be a modular classifier with provided and required interfaces, may own Ports, Parts, attributes and operations, and may be manifested by Artifacts. | Create a Component with two Ports and a provided Expose Interface; verify. | P1 |
| FR-UML-265 | A Component shall not contain child Packages or Packaging Components, while a Packaging Component shall behave as a Package (may contain Packages and elements and be version controlled). | Try to add a Package under a Component and verify refusal; add one under a Packaging Component and verify success. | P1 |
| FR-UML-266 | A Node shall represent a physical deployment target and may own nested Nodes, Devices, Execution Environments and deployed Artifacts. | Nest and verify. | P1 |
| FR-UML-267 | A Device shall be a Node with processing capability that may be composed of other Devices through ownership or Device-typed attributes. | Nest Devices and verify. | P1 |
| FR-UML-268 | An Execution Environment shall be a Node offering an environment for deployed components; Execution Environments may be nested. | Nest two and verify. | P1 |
| FR-UML-269 | A Deployment Specification shall own attributes that list deployment properties, and may be instantiated with values for deployment of a specific Artifact. | Create a Deployment Specification with attributes concurrencyMode and transactionMode and an instance with values; verify. | P1 |
| FR-UML-270 | An Object shall be an instance specification with an optional classifier (Ctrl+L) and shall own run states: a list of variable, operator (blank, !=, <, <=, <>, =, =>, >), value and note entries, where inherited variables from the classifier are listed inactive until activated and can be hidden. | Set a classifier, activate an inherited variable with operator ">=" and value "5" and verify. | P1 |
| FR-UML-271 | An Object shall store an object state chosen from States of its classifier, its superclasses, and StateMachines they own, with an option to merge the state into the displayed name. | Set the state with and without merge and verify. | P1 |
| FR-UML-272 | An Object whose classifier changes shall keep run state entries for variables not present on the new classifier. [unverified] | Change the classifier and verify old entries remain. | P2 |
| FR-UML-273 | A Part shall be a property of its owning classifier with a type, multiplicity in the form "x" or "x..y", initial value, IsReference flag, redefined and subsetted properties, and qualifiers. | Set every property and verify. | P1 |
| FR-UML-274 | A Part shall store property values (variable, operator, value, note) editable from "Set Property Values" (Ctrl+Shift+R). | Add a property value and verify. | P1 |
| FR-UML-275 | A Port shall be a typed property on the boundary of a Class, Component, Part or composite element, with type, multiplicity, initial value, redefined and subsetted properties, qualifiers and provided and required interfaces. | Create a typed Port and verify all properties. | P1 |
| FR-UML-276 | A Port shall be creatable by Toolbox drop on a host, by Browser "Add Port", by dropping a classifier onto a Class or Part (prompting for a typed Port or Part), and by "New Child Element" on the diagram. | Create a Port by each method and verify. | P1 |
| FR-UML-277 | Ports owned by a parent classifier, a realized Interface or a classifying Component shall be listable as inherited Ports and exposable as read-only copies, or redefined as editable copies. | Expose and redefine an inherited Port and verify. | P2 |
| FR-UML-278 | A Port typed by a Class with Parts shall be resizable and shall show those Parts as owned, so that connectors can attach to them. | Enable port size customisation and show the parts; connect to one. | P2 |
| FR-UML-279 | An Expose Interface element shall be a child of a Class, Component, Part or Port, cannot exist independently, and shall be either Provided or Required, chosen on creation. | Create one of each kind and verify ownership and kind. | P1 |
| FR-UML-280 | A Collaboration shall own roles (Parts or Objects) and connectors, may have attached Interactions, and may be stereotyped as a Business Use Case Realization. | Create a Collaboration with three roles and connectors and verify. | P1 |
| FR-UML-281 | A Collaboration Use shall reference a Collaboration (its type) and bind its roles to Parts through Role Binding connectors. | Create a Collaboration Use, set its type and add a Role Binding; verify. | P1 |
| FR-UML-282 | An Information Item shall represent an abstraction of data that can be conveyed by Information Flows, and may be related to other Information Items by Representation. | Create two Information Items with a Representation and verify. | P1 |
| FR-UML-283 | A Package shall be a namespace that owns elements, diagrams and Packages, and can be placed on most diagram types including Extended ones. | Drop a Package on an Analysis diagram and verify. | P1 |
| FR-UML-284 | An Actor shall represent a role played by a user or external system, may be stereotyped for business modeling, and may own attributes and operations. | Create an Actor with an attribute and verify. | P1 |
| FR-UML-285 | A Use Case shall own extension points, attributes, operations, and child diagrams such as Sequence diagrams. | Verify each can be added. | P1 |

Sources: [UML] "Class", "Active Classes", "Parameterized Classes (Templates)", "Collaboration", "Collaboration Use", "Component", "Data Type", "Deployment Specification", "Device", "Enumeration", "Execution Environment", "Expose Interface", "Information Item", "Interface", "Node", "Object", "Run-time State", "Object State", "Package", "Packaging Component", "Part", "Add Property Value", "Port" and sub-topics, "Primitive", "Signal", "Reception", "Actor", "Use Case"; [UI] "Connector Display Options"; [OMG] clauses 9-11, 13, 18-19.

## 20. Element features

Features are the attributes, operations, parameters and qualifiers owned by classifiers. This section fixes the properties that the UML catalogue depends on.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-286 | An attribute shall store Name, Type (code language data type, none, or a classifier reference), Scope (Public, Protected, Private, Package), one or more Stereotypes, Alias and Initial Value. | Create an attribute with each field set and verify. | P1 |
| FR-UML-287 | An attribute shall store the advanced properties Containment (Not Specified, Reference, Value), Static, Property (getter and setter implementation), Const, Is Literal, Transient, Derived, Derived Union, Is ID, Multiplicity (lower, upper, ordered, allow duplicates), Is Collection and Container Type. | Set every advanced property and verify. | P1 |
| FR-UML-288 | An attribute shall allow redefined properties, subsetted properties, qualifiers, constraints and Tagged Values. | Add one of each and verify. | P1 |
| FR-UML-289 | An attribute name shall default its type to "int" on creation. [unverified] | Create an attribute and verify the default type. | P1 |
| FR-UML-290 | An operation shall store Name, Parameters, Return Type (default "void"), Scope (Public, Protected, Private, Package), Stereotypes, Alias, Concurrency (Sequential, Guarded, Synchronous), Abstract, Static, Leaf, the modifiers Pure, Const, Is Query, Return Array and Synchronized, Raised Exceptions, Redefined Operation and Native. | Create an operation and set every property; verify. | P1 |
| FR-UML-291 | An operation shall store a Behavior: free text, behaviour code, or a reference to a behaviour element (Activity, Interaction, StateMachine) or another operation, with a "Show Behavior in Diagram" flag. | Reference an Activity, enable the flag and verify. | P1 |
| FR-UML-292 | An operation shall store pre-conditions, post-conditions and body conditions as constraints. | Add each constraint type and verify. | P1 |
| FR-UML-293 | A parameter shall store Name, Type, Kind (in, out, inout, return), Default, Const, Stereotype, Alias, multiplicity and notes. | Add a parameter of each kind and verify. | P1 |
| FR-UML-294 | Parameters shall also be typeable as simple text "name:type, name:type" in the operation's Parameters field. | Type "age:int, max:int" and verify two parameters are created. | P1 |
| FR-UML-295 | Features shall be reorderable (Move Up, Move Down) when alphabetical sorting is off, and copyable as new. | Reorder two attributes and copy one; verify. | P1 |
| FR-UML-296 | A qualifier shall store Name, Alias, Type, Scope, Stereotype, Derived, Static, Const, Initial, Notes, lower and upper bound, Allow Duplicates, Multiplicity is Ordered, redefined properties and subsetted properties, and qualifiers shall be ordered. | Create two qualifiers on an Association end, reorder them and verify all fields. | P1 |
| FR-UML-297 | Qualifiers typed as "a:A;b:B" in a role's Qualifier field shall create one qualifier per semicolon-separated entry. | Type the string and verify two qualifiers. | P1 |
| FR-UML-298 | Attributes and operations inherited from generalized classifiers and realized interfaces shall be displayable on a classifier. | Enable inherited features and verify the inherited operation is listed. | P1 |
| FR-UML-299 | An Object shall be creatable from an attribute typed by a classifier ("Create Object From Attribute"). [unverified] | Use the command and verify a new Object with the classifier. | P2 |

Sources: [FUND] "Attributes", "Operations", "Behavior Parameters", "Operation Behavior"; [UI] "Properties Window for Attributes", "Properties Window for Operations"; [UML] "Qualifiers", "Qualifiers Dialog".

## 21. Connector catalogue and connector properties

Each connector type has general properties, optional source and target role properties, and type-specific properties. The rules on which element types each connector may join are given in section 22.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-300 | Every connector shall store Name, Type, Stereotypes (one or more), Alias, Notes, Source element, Target element and Direction with the values Unspecified, Source -> Destination, Destination -> Source and Bi-Directional. | Create a connector and set each field; verify. | P1 |
| FR-UML-301 | Connectors with role ends (Association, Aggregation, Composition and related) shall store, for each of source and target: role name (typed or chosen from attributes of the opposite element), role notes, Multiplicity, Ordered, Allow Duplicates, Stereotype, Alias, Access, Navigability (Navigable, Non-Navigable, Unspecified), Aggregation (none, shared, composite), Scope (instance or classifier), Constraints, Qualifiers, Member Type, Changeable, Containment (Reference or Value), Derived, Derived Union and Owned. | Set every role property on both ends and verify. | P1 |
| FR-UML-302 | Role multiplicity shall be chosen from a configurable cardinality list and accept free values of the forms "*", "0..*", "0..n", "n" and "n..*". | Enter each form and verify. | P1 |
| FR-UML-303 | Setting Owned=True on an Association end shall mark the end as owned by the opposite classifier (ownership dot). | Set Owned and verify the stored flag. | P1 |
| FR-UML-304 | A connector shall store constraints (name, type and notes) including OCL constraints, and Tagged Values on the connector and on each role end. | Add a constraint and tags on connector and roles; verify. | P1 |
| FR-UML-305 | Connectors shall be reversible ("Reverse Direction") swapping source and target with their role data. | Reverse an Association and verify roles moved. | P1 |
| FR-UML-306 | Generalization, Realization, Association and Template Binding connectors shall carry a Binding tab holding template parameter substitutions (Formal parameter chosen from the target's template parameters, Actual as text or classifier, constrained to the parameter's constraint); an unset Actual falls back to the parameter default. | Bind a Template Binding with one substitution, leave another to default; verify. | P1 |
| FR-UML-307 | A Generalization shall additionally store Virtual Inheritance (True, False) and, for C++, an inheritance Scope. | Set both and verify. | P1 |
| FR-UML-308 | Abstraction shall be a Dependency specialisation between elements representing the same concept at different abstraction levels or viewpoints. | Create one and verify type. | P1 |
| FR-UML-309 | Aggregation shall default to shared (weak) and be switchable to composite ("Set Aggregation to Composite") and back ("Set Aggregation to Shared"). | Toggle and verify. | P1 |
| FR-UML-310 | With the preference "Draw Aggregations Reversed" on, Aggregate and Compose connectors shall be drawn by dragging from whole to part while still storing the part as source and the whole as target. | Enable it, draw from whole to part and verify stored source is the part. | P1 |
| FR-UML-311 | Composition shall be a composite Aggregation in which a part belongs to at most one composite at a time. [unverified] | Validate a part composed into two composites and verify a violation. | P2 |
| FR-UML-312 | Assembly shall connect a required interface to a provided interface. | Create and verify. | P1 |
| FR-UML-313 | Association shall join two classifiers or instances, support named roles, multiplicity, direction, constraints, a name direction indicator and template binding; with the preference "Association default = source -> target" new Associations default to Source -> Destination. | Toggle the preference and create Associations; verify default direction. | P1 |
| FR-UML-314 | An Association Class shall consist of an Association and a Class with the same name, permanently linked; hiding or deleting the Association shall hide or delete the Class. | Create one, delete the Association and verify the Class is deleted. | P1 |
| FR-UML-315 | An existing Association shall be convertible to an Association Class by linking a Class to it ("Advanced, Association Class"), and the Class part shall be locatable from the connector. | Link a Class to an Association and verify. | P1 |
| FR-UML-316 | Communication Path shall be an Association specialisation between deployment targets (Node, Property, InstanceSpecification). | Create and verify. | P1 |
| FR-UML-317 | Connector (assembly connector of composite structures) shall join Parts and Ports, may have multiplicity and end constraints. | Create between two Parts and verify. | P1 |
| FR-UML-318 | Control Flow shall join activity nodes and store guard and weight. | Create and verify. | P1 |
| FR-UML-319 | Delegate shall join an external Port or Interface of a component to an internal part or Port. | Create and verify. | P1 |
| FR-UML-320 | Dependency shall be creatable between any two elements and refined by applying a stereotype from a full list or from a short standard list ("Dependency Stereotypes"). | Apply «import» from the short list and verify. | P1 |
| FR-UML-321 | Deployment shall be a Dependency from an Artifact to a Node, Node instance or Part. | Create and verify. | P1 |
| FR-UML-322 | Extend shall join an extending Use Case to an extended Use Case and reference extension points. | Create and verify. | P1 |
| FR-UML-323 | Extension shall join a Stereotype to a Metaclass and is distinct from Extend. | Create both and verify their types differ. | P2 |
| FR-UML-324 | Generalization shall join a specific classifier to a general classifier. | Create and verify. | P1 |
| FR-UML-325 | The system shall support Generalization Sets grouping Generalizations with a common general classifier. [unverified] | Create a Generalization Set over two Generalizations and verify. | P2 |
| FR-UML-326 | Include shall join an including Use Case to an included Use Case. | Create and verify. | P1 |
| FR-UML-327 | Information Flow shall join any two elements and convey a list of Information Items or classifiers; creating one shall prompt for the conveyed items. | Create one, add two items, verify. | P1 |
| FR-UML-328 | Multiple Information Flows may exist between the same two elements in either direction, and the conveyed items shall be locatable in the Browser ("Find Items Conveyed"). | Create two opposite flows and locate items; verify. | P1 |
| FR-UML-329 | Dropping a classifier onto an Information Flow shall add it as a conveyed item. | Drop a Class onto a flow and verify. | P2 |
| FR-UML-330 | An Information Flow between classifiers or between Ports or Parts shall be realizable in one step with "Add Realizing Relationship", creating an Association (classifiers) or Connector (Ports or Parts) that realizes it. | Use the option and verify the realizing connector. | P2 |
| FR-UML-331 | Any UML connector, including a Sequence Message, shall be able to realize existing Information Flows between the same ends and to create a new realized flow directly ("Information Flows Realized"); once realized, conveyed items are edited only by unrealizing. | Realize two flows on an Association, unrealize one, verify. | P2 |
| FR-UML-332 | Interrupt Flow shall be an activity edge for Interruptible Activity Regions and Exception Handlers. | Create and verify. | P1 |
| FR-UML-333 | Manifest shall join an Artifact to the model element it embodies and accept classifying stereotypes. | Create and verify. | P1 |
| FR-UML-334 | Message shall be usable on Sequence, Communication and Timing diagrams but not Interaction Overview diagrams, and Alt-dragging a Message shall move only that Message. | Alt-drag a Message and verify others do not move. | P1 |
| FR-UML-335 | Nesting shall join a contained element to its container as an alternative containment notation; Model Validation shall warn when the Browser nesting does not match. | Create a Nesting that contradicts the Browser hierarchy and validate. | P1 |
| FR-UML-336 | Notelink shall join a Note, Text, Constraint or Hyperlink to one or more elements, connectors or element features. | Link a Note to an attribute of a Class and verify. | P1 |
| FR-UML-337 | Object Flow shall join activity nodes on Activity diagrams and States or Objects on StateMachine diagrams, store guard and weight, and allow attached selection or transformation notes. | Create and verify. | P1 |
| FR-UML-338 | Occurrence shall join a Collaboration to a classifier it represents. | Create and verify. | P1 |
| FR-UML-339 | Package Import shall join a Package to an imported Package; private members of the target are not imported. | Create and verify. | P1 |
| FR-UML-340 | Package Merge shall join a receiving Package to a merged Package and be stored as an ordered package relationship visible from the Package's links. | Create and verify the link listing. | P1 |
| FR-UML-341 | Profile Application shall join a Package to an applied «profile» Package. | Create and verify. | P2 |
| FR-UML-342 | Realization shall join a realizing element to a realized element (for example Class to Interface, Use Case to Requirement, Component to Use Case). | Create and verify. | P1 |
| FR-UML-343 | Recursion shall be a Sequence Message from a Lifeline to itself representing recursion. | Create and verify. | P1 |
| FR-UML-344 | Represents shall join a Collaboration (or Collaboration Use) to its owning classifier. | Create and verify. | P1 |
| FR-UML-345 | Representation shall be a Dependency specialisation between Information Items representing the same idea. | Create and verify. | P1 |
| FR-UML-346 | Role Binding shall join a Collaboration Use to the Parts fulfilling its roles, with the role name on the classifier end. | Create and verify. | P1 |
| FR-UML-347 | Substitution shall be a Dependency specialisation from a substituting classifier to a contract classifier. | Create and verify. | P1 |
| FR-UML-348 | Template Binding shall join a binding classifier to a parameterized classifier, creatable from the Toolbox, the Quick Linker or the binding classifier's Templates dialog. | Create it from the Templates dialog and verify. | P1 |
| FR-UML-349 | Trace shall be an Abstraction specialisation («trace») between elements representing the same concept across models. | Create and verify. | P1 |
| FR-UML-350 | Transition shall join StateMachine vertices and store guard, effect, triggers and kind. | Create and verify. | P1 |
| FR-UML-351 | Usage shall be a Dependency specialisation in which the client requires the supplier for its implementation. | Create and verify. | P1 |
| FR-UML-352 | Use shall be a Dependency specialisation used between Actors and Use Cases; with "Show Uses arrowheads" on, its target end shows an arrowhead flag. | Toggle the preference and verify the stored flag. | P1 |
| FR-UML-353 | Invokes and Precedes shall be stereotyped Dependencies between Use Cases. | Create and verify. | P1 |
| FR-UML-354 | Associate on Requirements and Custom pages shall create Association connectors; Inheritance shall create Generalization; Implements shall create Realization; InformationFlow shall create Information Flow. [unverified] | Create each from the Requirements page and verify types. | P2 |
| FR-UML-355 | The connector preferences shall include Edit Connector on New, Association default direction, Generalization link style tree, Shade Qualifier boxes, Draw Aggregations Reversed, Prompt on connector deletes, Suppress Link Constraints, Suppress Qualifier boxes, Show Uses arrowheads, Show Override Operation dialog, Suppress "+" Role Scope and Strict Connector Syntax. | Toggle each preference and verify its stored value and effect. | P1 |

Sources: [UML] "UML Connectors" and all connector topics ("Abstraction" through "Use"); [UI] "Connector Display Options", "Connector Properties", "Source and Target Role", "Connector Tagged Values"; [FUND] "Profile Toolbox"; [OMG] clauses 7, 9, 11, 12, 15, 17, 18, 19.

## 22. Connector legality and strict UML syntax

Enterprise Architect can enforce UML legal source and target element types for each connector type as connectors are created, and the same rules are applied by Model Validation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-356 | The system shall provide a "Strict Connector Syntax" preference that, when on, checks every new connector against UML legality rules and refuses connectors whose source and target element types are not legal for that connector type. | Turn on the preference and try to draw a Transition between two Classes; verify refusal. Turn it off and verify acceptance. | P1 |
| FR-UML-357 | The connector legality table shall allow: Generalization only between classifiers of compatible kinds (Class-Class, Interface-Interface, Use Case-Use Case, Actor-Actor, Component-Component, Node-Node, Signal-Signal, DataType-DataType, Stereotype-Stereotype); Include and Extend only between Use Cases; Transition only between StateMachine vertices; Control Flow, Object Flow and Interrupt Flow only between activity nodes; Message only between Lifelines, Actors, sequence elements, Gates and Endpoints; Assembly only between interfaces or Ports; Delegate only between Ports, Parts or interfaces; Role Binding only from a Collaboration Use; Represents and Occurrence only from a Collaboration or Collaboration Use; Deployment only from an Artifact; Manifest only from an Artifact; Package Import, Package Merge and Profile Application only between Packages; Extension only from a Stereotype; Communication Path only between deployment targets. [unverified] | For each rule, attempt a legal and an illegal connection with strict syntax on and verify acceptance and refusal. | P1 |
| FR-UML-358 | Dependency, Abstraction, Trace, Realization, Usage, Substitution, Information Flow, Notelink, Nesting and Association shall be allowed between any pair of model elements that are not annotation-only elements, subject to UML element kind (for example Association only between classifiers or instances). [unverified] | Draw each between two Requirements with strict syntax on and verify acceptance. | P1 |
| FR-UML-359 | The Quick Linker shall offer only connector types legal for the chosen source and target pair. | Drag the Quick Linker from a State to a State and verify the offered types include Transition and exclude Include. | P1 |
| FR-UML-360 | A Generalization shall be refused (or reported) when the general element is flagged Is Leaf, when the specific element is flagged Is Root, or when an element would generalize itself. | Attempt each case and validate; verify the three violations. | P1 |

Sources: [UI] "Connector Display Options" ("Strict Connector Syntax"); [FUND] "Model Validation", "Well-Formedness", "The Quick Linker"; [OMG] clauses 7-19 (abstract syntax constraints).

## 23. Common and extended element types

This section covers the annotation elements and the Enterprise Architect extension elements that are not specific to one UML diagram type.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-361 | A Note (UML Comment) shall hold formatted text, may be linked by Notelinks to any number of elements, connectors and element features, and shall have no element properties dialog beyond its text and an optional name not shown on the diagram. | Create a Note linked to two elements and an attribute; verify. | P1 |
| FR-UML-362 | A Note shall be linkable to an element's internal documentation (notes) so that it displays and follows that text. [unverified] | Link a Note to a Class's notes, change the Class notes and verify the Note shows the change. | P1 |
| FR-UML-363 | A Note linked to a connector or Decision shall be linkable to a named feature of it (for example Decision Input, a Message's constraint). | Link a Note to a Decision's Decision Input and verify. | P1 |
| FR-UML-364 | A Text element shall hold free text without border or background and shall not be a semantic model element. | Create one and verify it carries text only. | P1 |
| FR-UML-365 | A Constraint element shall be a named, reusable element listed in the Browser and connectable to elements of any type; a constraint attached to an element shall carry a Constraint Type from the project's constraint types (for example Invariant, Precondition, Postcondition, OCL, Process). | Create a Constraint element and an attached Precondition; verify. | P1 |
| FR-UML-366 | A Diagram Legend element shall store a list of entries, each with a label, fill colour, line colour and line width, and may be applied to diagram contents (legend key). | Create a Legend with three entries and verify. | P2 |
| FR-UML-367 | A Diagram Notes element (Diagram Properties Note) shall automatically display the properties of the diagram it is on and update when they change. | Add one, rename the diagram and verify the note text updates. | P1 |
| FR-UML-368 | A Hyperlink element shall store Type (link target kind), Action (Open or Edit, for File links), Alias (link text), Hide Icon flag, Notes and Address, and executing it (double-click) shall open the target. | Create a File hyperlink and a Diagram hyperlink and execute both. | P1 |
| FR-UML-369 | Hyperlink target types shall include at least File, Web Address, Diagram, Element, Element Image, Matrix Profile, Search, Model View and Help Topic. [unverified] | Create one Hyperlink of each type and verify persistence. | P2 |
| FR-UML-370 | The system shall allow a Hyperlink to be left empty and completed later by double-click. | Create an empty Hyperlink and complete it. | P1 |
| FR-UML-371 | Dropping a file from the operating system onto a diagram shall offer Hyperlink (open or edit), Artifact External (file path in Files), Artifact Internal (file stored in the model and opened in its external application, with a save or discard prompt when changed) and Insert (graphic files only, as an image Boundary). | Drop a PDF and an image and exercise each option. | P2 |
| FR-UML-372 | A System Boundary shall be a non-UML grouping element storing name, border style, number of horizontal or vertical swimlanes, overall shape, and fill opacity, and may be marked not selectable. | Set each property and verify. | P1 |
| FR-UML-373 | A System Boundary shall have an optional classifier (Class, Component, Use Case or other) linking enclosed elements to that classifier as users, not owners. | Set the classifier and verify. | P1 |
| FR-UML-374 | Diagram-specific options of a System Boundary (shape, border style, swimlane count) shall be locked when the diagram is locked, while its name remains editable. | Lock the diagram and verify. | P5 |
| FR-UML-375 | An Image element shall be a System Boundary created with an alternate image chosen from the Image Manager. | Create an Image and verify it is a Boundary with an alternate image. | P2 |
| FR-UML-376 | A Diagram Frame shall be created by dropping a diagram from the Browser and choosing Diagram Frame, show an image of the referenced diagram, act as a hyperlink to it, not be resizable below the referenced diagram size, and offer appearances Normal, Boundary, Boundary With Name, Name Only and Hidden. | Drop a diagram as a frame and exercise each appearance. | P1 |
| FR-UML-377 | A Diagram Reference shall be created by dropping a diagram and choosing Diagram Reference, showing an empty frame labelled with the diagram name, and act as a hyperlink. | Create one and double-click to open the target. | P1 |
| FR-UML-378 | Dragging an element onto a Diagram Frame shall offer to move it to the referenced diagram, link it to that diagram, move it to the referenced diagram's Package, or both move to diagram and Package, carrying its connectors. | Perform each option and verify. | P2 |
| FR-UML-379 | Boundary, Control and Entity shall each be creatable as a stereotyped Object (from Analysis, Object, Communication and Interaction pages) or as a stereotyped Class. | Create each in both forms and verify. | P1 |
| FR-UML-380 | A Requirement element shall store, in addition to generic properties, Difficulty (Low, Medium, High), Priority (Low, Medium, High), Status, Phase, Version, Complexity (Easy, Medium, Difficult, optionally Extreme and Unknown), Key Words and Author. | Set each property and verify. | P1 |
| FR-UML-381 | Requirement elements shall be specialised into the stereotyped types Functional, Business, User, Non-Functional, Architectural, Implementation, Regulatory and Security. | Create one of each and verify the stereotype. | P2 |
| FR-UML-382 | Requirement properties shall be extensible with Tagged Values that can be configured to be added automatically to new Requirements and shown on diagrams. | Configure a tag "cost" for all Requirements and create one; verify it has the tag. | P2 |
| FR-UML-383 | Internal requirements (element responsibilities) shall be convertible to external Requirement elements. [unverified] | Convert one and verify a new Requirement realized by the owner. | P4 |
| FR-UML-384 | A Feature element shall be a non-UML requirement-like element (FDD feature), distinct from UML behavioral and structural features, related to Requirements by Realization and to Use Cases. | Create a Feature realizing two Requirements and verify. | P2 |
| FR-UML-385 | Issue, Change and Defect elements shall be structured comment elements connected to affected elements by Trace connectors. | Create each and Trace them to a Class; verify. | P2 |
| FR-UML-386 | A Task element shall represent work on an element, allow resources to be assigned to it, and form hierarchies of sub-tasks. | Create a Task hierarchy and verify. | P4 |
| FR-UML-387 | A Test Case element shall be a stereotyped Use Case whose tests apply to several elements. | Create one and verify type and stereotype. | P2 |
| FR-UML-388 | A Test element shall represent one step of a Basic, Alternate or Exception path of a scenario and be generated inside a Test Case. | Create one and verify ownership. | P4 |
| FR-UML-389 | A Risk element shall be a stand-alone element that can be associated with many elements, distinct from element-internal risks. | Create a Risk and trace it from two Components; verify. | P2 |
| FR-UML-390 | Requirement, Feature, Risk and Test elements shall carry an optional identifying letter mark controlled by the "Show stereotype icon for requirements" preference. | Toggle the preference and verify the stored flag. | P2 |
| FR-UML-391 | A Screen element shall be a stereotyped Class representing a GUI screen and the parent of the UI Control elements it contains. | Create a Screen with controls and verify Browser nesting. | P2 |
| FR-UML-392 | Entity on the Custom page (the deprecated pre-Table entity) shall remain creatable and readable. | Create one and verify. | P2 |

Sources: [UML] "Note", "Constraint", "Diagram Frame", "System Boundary", "Boundary", "Control", "Entity", "Hyperlink", "Image", "Process", "Risk", "Task", "Test Element", "Test Case"; [FUND] "Common Pages", "Create Notes and Text", "Diagram Legends", "Insert Diagram Properties Note", "Add Diagram Links to Diagrams", "Hyperlinks", "Custom Toolbox", "Maintenance Toolbox"; [BIZ] "Feature", "Requirement Properties", "Extend Requirement Properties", "Internal Requirements".

## 24. Artifact catalogue

An Artifact represents a physical piece of information used or produced by a system. Enterprise Architect specialises the Artifact into many stereotyped types offered on the Common page and on the Documents, Governance, Charts, Dynamic Viewpoints and Simulation Artifact pages. The behaviour behind these types (report generation, charts, simulation) is owned by other chapters; this chapter requires the element types.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-393 | A base Artifact shall own a list of files on a Files tab, and opening the Artifact (Ctrl+E) shall open each file in an internal viewer or the operating system's default application. | Add two files to an Artifact and open them. | P1 |
| FR-UML-394 | Artifacts shall be able to own attributes and operations and be instantiated, associated and deployed. | Add an attribute to an Artifact and deploy it to a Node; verify. | P1 |
| FR-UML-395 | A Document Artifact (Artifact «document») shall own a Linked Document edited by double-click, and indicate when the Linked Document exists. | Create one, add a Linked Document and verify the existence flag. | P2 |
| FR-UML-396 | The "Documents" page shall contain, in this order: Document, Custom Document, Encrypted Document, Report Specification, Reading List, User Story, Model Document. | Compare items. | P2 |
| FR-UML-397 | An Encrypted Document Artifact shall require a password on creation, encrypt its Linked Document, require the same password to open it, forbid password change and Linked Document removal, and be ignored by document viewers and report generation. | Create one, close it, open with a wrong and a right password; verify. | P5 |
| FR-UML-398 | A Reading List Artifact shall hold an ordered list of referenced elements (as attributes) built by dropping elements onto it and reorderable with Move Up and Move Down. | Build a list of three elements and reorder; verify. | P3 |
| FR-UML-399 | Custom Document, Report Specification, User Story and Model Document Artifacts shall exist as stereotyped Artifacts whose behaviour is defined by the document generation chapter. | Create each and verify the stereotype. | P3 |
| FR-UML-400 | The "Governance" page shall provide Requirement, Change, Issue, Review, Discussion, Checklist, Audited Checklist, Matrix Specification and Feature Mapping. | Compare items. | P4 |
| FR-UML-401 | A Checklist Artifact shall own an ordered list of items each with a checked flag, a Display style (None, checkboxes, bullets, numbers), a Check Style (None, Strikeout, Grayed), a Spacing setting, a Priority (High, Medium, Low), and shall indicate completion when all items are checked. | Create a checklist with three items, set each style and check all items; verify the completion indicator. | P4 |
| FR-UML-402 | A Dependency from Checklist A to Checklist B shall make B a prerequisite of A: A's items cannot be checked until all of B's are checked, B cannot be unchecked while A has checked items, and clearing B clears A. | Set up the dependency and verify each rule. | P4 |
| FR-UML-403 | An Audited Checklist shall additionally record an audit log of item additions, deletions, state changes, completion, and prerequisite changes, exportable to CSV. | Make changes and export the log. | P4 |
| FR-UML-404 | A Requirements Checklist shall be a Checklist pre-populated with the ten items Atomic, Attainable, Cohesive, Complete, Current, Independent, Modifiable, Traceable, Unambiguous and Verifiable. | Drop one and verify the items. | P2 |
| FR-UML-405 | Matrix Specification and Feature Mapping Artifacts shall store a Relationship Matrix profile and a Feature Matrix profile respectively. | Create each and verify stored profiles. | P3 |
| FR-UML-406 | The "Charts" page shall provide Standard Chart, Time Series Chart, Dynamic Chart and, when the BPSim engine is installed, BPSim Result Chart and BPSim Custom Result Chart. | Compare items. | P3 |
| FR-UML-407 | The "Dynamic Viewpoints" page shall provide Scriptlet, Model View, Custom Table and Working Set Artifacts. | Compare items. | P3 |
| FR-UML-408 | A Custom Table Artifact shall store a grid of rows and columns with merged cells, per-cell text, alignment, colours, bold, borders, grid colour and column widths and row heights, stored as XML in its "data" and "dataformat" properties, editable in an edit mode entered with Enter or F2 and left with Esc. | Build a 3 by 3 table with a merged cell and verify the stored XML. | P3 |
| FR-UML-409 | The "Simulation" page shall provide Business Process Simulation, SysMLSim Configuration, Executable StateMachine and DMN Simulation Configuration Artifacts. | Compare items. | P4 |
| FR-UML-410 | An Image Asset Artifact shall store an owned image, be creatable by dropping an image file, toggle between image and element display ("Show Owned Image"), and be referencable from documentation as an Element Image hyperlink. | Drop a PNG, toggle display and verify. | P2 |
| FR-UML-411 | The Common page Artifact item shall offer the choice of Artifact types listed in this section on drop. | Drop it and verify the choice list. | P2 |

Sources: [UML] "Artifact", "Create File Artifacts", "Using the Checklist and Audited Checklist Artifacts", "Using the Reading List Artifact", "Document Artifact", "Custom Table Artifact"; [FUND] "Artifact Toolbox Pages", "Documents Toolbox", "Governance Toolbox", "Charts Toolbox", "Dynamic Viewpoints Toolbox", "Simulation Toolbox" (page images).

## 25. Analysis diagram

The Analysis diagram is a simplified Activity diagram for early business process and domain modeling, including robustness analysis.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-412 | The Toolbox page "Analysis" shall contain, in this order: Actor, Object, Process, Collaboration, Collaboration Use, Send, Receive, Information, Information Item, Decision, Merge, Boundary, Control, Entity. | Open an Analysis diagram and compare items. | P2 |
| FR-UML-413 | The Toolbox page "Analysis Relationships" shall contain, in this order: Information Flow, Object Flow, Associate, Realize, Representation. | Compare items. | P2 |
| FR-UML-414 | The "Information" item shall create an Object stereotyped «information». [unverified] | Drop it and verify. | P2 |
| FR-UML-415 | Business Modeling page elements (section 32) shall be usable on Analysis diagrams. | Place a business worker on an Analysis diagram. | P2 |

Sources: [FUND] "Analysis Toolbox" (page image); [OTHER] "Domain Based Diagrams".

## 26. Custom diagram

The Custom diagram is an extended Class diagram for requirements, user interface and custom design models.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-416 | The Toolbox page "Custom" shall contain, in this order: Package, Requirement, Issue, Change, Screen, UI Control, Test Case, Entity. | Open a Custom diagram and compare items. | P2 |
| FR-UML-417 | The Toolbox page "Custom Relationships" shall contain, in this order: Associate, Aggregate, Generalize, Realize, Nesting. | Compare items. | P2 |

Sources: [FUND] "Custom Toolbox" (page image); [OTHER] "Domain Based Diagrams".

## 27. Requirements diagram

The Requirements diagram is a Custom diagram for Requirements, Features and their relationships to other model elements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-418 | The Toolbox page "Requirements" shall contain, in this order: Package, Requirement, Feature, Risk, Object. | Open a Requirements diagram and compare items. | P2 |
| FR-UML-419 | The Toolbox page "Extended Requirements" shall contain, in this order: Functional, Business, User, Non-Functional, Architectural, Implementation, Regulatory, Security, Requirements Checklist. | Compare items. | P2 |
| FR-UML-420 | The Toolbox page "Requirements Relationships" shall contain, in this order: Aggregate, Inheritance, Associate, Implements, Dependency, InformationFlow, Trace. | Compare items. | P2 |
| FR-UML-421 | The Toolbox page "Patterns" of the Requirements Toolbox shall contain Functional Requirements and Non-Functional Requirements patterns, each adding a requirement structure with a Checklist. | Drop each and verify the created structure. | P2 |
| FR-UML-422 | A Requirement shall be realizable by Use Cases, Classes, Components, Features and other elements. | Realize a Requirement from a Use Case and a Component; verify. | P2 |

Sources: [FUND] "Requirements Toolbox" (page image); [BIZ] "Requirements Diagram", "Example Requirements Diagram".

## 28. Maintenance diagram

The Maintenance diagram is a Custom diagram for change requests, issues, defects, tasks and tests.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-423 | The Toolbox page "Maintenance" shall contain, in this order: Package, Issue, Change, Task, Test Case, Entity, Test, Defect. | Open a Maintenance diagram and compare items. | P2 |
| FR-UML-424 | The Toolbox page "Maintenance Relationships" shall contain Aggregate. | Compare items. | P2 |
| FR-UML-425 | Maintenance features (defects, changes, issues, tasks) shall also be insertable directly as items in an element's maintenance compartment from the diagram. [unverified] | Insert a defect item on a Class and verify. | P4 |

Sources: [FUND] "Maintenance Toolbox" (page image), "Insert Maintenance Feature".

## 29. User Interface diagram

User Interface diagrams mock up screens with Screen and UI Control elements. Enterprise Architect also ships a Win32 UI notation and wireframing pages for devices and web pages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-426 | The Toolbox page "User Interface" shall contain, in this order: Package, Screen, List, Table, Text, Label, Form, Panel, Button, Combobox, Checkbox, "Checkbox, Left", Radio, "Radio, Left", Vertical Line, Horizontal Line, Object. | Open a User Interface diagram and compare items. | P2 |
| FR-UML-427 | The Toolbox page "User Interface Relationships" shall contain, in this order: Associate, Aggregate, Generalize, Realize. | Compare items. | P2 |
| FR-UML-428 | A UI Control shall be an element whose stereotype selects its control kind; the system shall accept the stereotypes list, treelist, report, listview, table, textbox, editbox, text, edit, input, date, time, form, panel, dialog, dialogue, tab, button, push button, action, combobox, combo, dropdown, drop list, check, checkbox, check box, tick, radio, group, option, lcheck, lcheckbox, lcheck box, ltick, lradio, lgroup, loption, vline and hline. | Create a UI Control with each stereotype and verify the control kind. | P2 |
| FR-UML-429 | Shift-dragging a UI Control into a Screen, Form or Panel shall make it a child of that container. | Shift-drop a Button into a Panel inside a Screen and verify the Browser nesting. | P2 |
| FR-UML-430 | A UI Control inside a container shall not be movable outside the container's boundary on the diagram; it shall be movable between containers in the Browser, which updates the diagram. | Try to drag a child out on the diagram and verify refusal; move it in the Browser and verify. | P2 |
| FR-UML-431 | Deleting a Screen or container from a diagram shall also remove its contained UI Controls from the diagram. | Delete a Screen and verify. | P2 |
| FR-UML-432 | The system shall provide a Win32 user interface notation whose Toolbox offers Dialog and the Win32 common controls (including Push Button, Check Box, Radio Button, Group Box, Edit Control, Combo Box, List Box, Static Text, Picture Control, Horizontal and Vertical Scroll Bars, Slider, Spin, Progress, Hot Key, List Control, Tree Control, Tab Control, Animation, Rich Edit, Date Time Picker, Month Calendar, IP Address, Extended Combo Box, Custom Control, SysLink, Split Button, Network Address and Command Button), with control-specific Tagged Values. [unverified] | Open a Win32 dialog diagram and verify each control is creatable. | P2 |
| FR-UML-433 | The system shall provide wireframing Toolbox pages for Android phone and tablet, Apple phone and tablet, dialogs and web pages, including device frames and common controls. [unverified] | Create a wireframe for each device family. | P2 |

Sources: [OTHER] "User Interface Diagrams", "Screen", "Example User Interface Diagram", "UI Control Elements" (stereotype image); [FUND] "User Interface Toolbox" (page image), "Types of Perspective" (UX Design).

## 30. Data Modeling diagram (basics)

The Data Modeling diagram is a Class diagram for database schemas using the UML Data Modeling Profile. Database engineering (DDL, comparison, reverse engineering) is owned by another chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-434 | The Toolbox page "Data Modeling" shall contain, in this order: Table, View, Procedure, Sequence, Function, Association, Database Connection, SQL Query. | Open a Data Modeling diagram and compare items. | P2 |
| FR-UML-435 | A Table shall be a Class stereotyped «table» with a database type, owning columns (attributes stereotyped «column») and constraints and indexes in place of operations. [unverified] | Create a Table with two columns and a primary key; verify. | P2 |
| FR-UML-436 | View, Procedure, Sequence and Function items shall create elements stereotyped «view», «procedure», «sequence» and «function» respectively. [unverified] | Create each and verify. | P2 |
| FR-UML-437 | The Association item on the Data Modeling page shall create a foreign key relationship between Tables. [unverified] | Create one and verify its stereotype. | P3 |
| FR-UML-438 | Dropping a Database Connection shall prompt for Access, Firebird or ODBC connection kind and store the connection; SQL Query shall create an Artifact storing an SQL statement. | Create both and verify stored data. | P3 |

Sources: [FUND] "Data Modeling Toolbox" (page image), "Class Toolbox"; [OTHER] "Domain Based Diagrams".

## 31. Documentation diagram

The Documentation diagram type supports virtual documents that structure generated reports independently of the Browser organisation; report generation itself is owned by another chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-439 | The Documentation diagram shall offer the Documents Artifact page (section 24) and virtual document elements (Master Document and Model Document) used to structure generated documents. [unverified] | Create a Documentation diagram and drop a Master Document and Model Document. | P3 |
| FR-UML-440 | A Model Document shall reference an ordered set of Packages and a document template. [unverified] | Add two Packages to a Model Document and verify order. | P3 |

Sources: [OTHER] "Domain Based Diagrams"; [FUND] "Documents Toolbox".

## 32. Business Modeling, Business Interaction and Eriksson-Penker

Business Modeling diagrams (based on Class diagrams) and Business Interaction diagrams (based on Sequence diagrams) share one Toolbox of UML business modeling extension stereotypes. Eriksson-Penker Business Extensions model processes with goals, inputs, outputs and resources.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-441 | The Business Modeling Toolbox page shall provide business use case, business use-case realization, business actor, internal worker, business boundary, business entity, business control, worker, case worker and business worker. | Open a Business Modeling diagram and create each element. | P2 |
| FR-UML-442 | Business use case shall be a stereotyped Use Case, business use-case realization a stereotyped Collaboration, business actor a stereotyped Actor, and the workers, boundary, entity and control stereotyped Objects. | Create each and verify base type and stereotype. | P2 |
| FR-UML-443 | A Business Interaction diagram shall behave as a Sequence diagram with the business modeling elements usable as lifelines. | Create one with a business worker lifeline and a Message. | P2 |
| FR-UML-444 | The Eriksson-Penker notation shall provide the Process element (Activity «process») with goal, input, output and supply links to Goal, Information, Resource and output Objects. [unverified] | Model a process with a goal, an input, an output and a resource; verify each link stereotype. | P2 |

Sources: [BIZ] "Business Modeling/Interaction", "Example Business Modeling Diagram" (image), "The Business Model" (Eriksson-Penker entry); [FUND] "Types of Perspective".

## 33. Web modeling stereotypes

Class elements can carry web-page stereotypes that give them a dedicated graphical icon; dedicated Web Modeling Toolbox pages offer a similar set.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-445 | The system shall support the Class stereotypes ASPPage, ClientPage, ClientScript, Form, Frameset, JSP, MainPage, ScriptLibrary, ServerPage, Servlet and Target, each identified by its own icon; these stereotypes apply only to Class elements. | Apply each stereotype to a Class and verify; try on an Object and verify it has no web icon. | P2 |
| FR-UML-446 | The system shall provide Web Modeling Toolbox pages offering the web page stereotyped elements and their relationships (for example link, submit, build, redirect, forward, include). [unverified] | Open the pages and create each item. | P2 |

Sources: [OTHER] "Web Stereotypes" (stereotype image).

## 34. Other built-in Toolbox pages

These built-in pages are catalogued here so that every built-in UML-based Toolbox exists; their engineering behaviour belongs to the code and schema engineering and testing chapters.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-447 | The "WSDL" page shall contain, in this order: Namespace, WSDL, Service, Port Type, Message, Binding, PortType Operation, Message Part. | Compare items. | P3 |
| FR-UML-448 | The "XML Schema" page shall contain, in this order: Schema, Element, Attribute, Attribute Group, Complex Type, Simple Type, Group, Any, Any Attribute, Union, Model Group, Enum; and "XML Schema Relationships" shall contain Generalize and Associate. | Compare items. | P3 |
| FR-UML-449 | The "Test Domain" page shall contain Test Cut, Test Set and Test Suite. | Compare items. | P4 |
| FR-UML-450 | The "XML Transformation" page shall contain XML File, XSLT, XSD, XML Transform (stereotyped Activity) and Output Artifact, connectable by Trace. | Compare items. | P3 |

Sources: [FUND] "WSDL Toolbox", "XML Schema Toolbox", "Test Domain Toolbox", "XML Transformation Toolbox" (page images).

## 35. Standard stereotypes

Enterprise Architect provides a base set of standard stereotypes with fixed base classes, in addition to profile-defined and user-defined stereotypes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-451 | The system shall provide these standard stereotypes with their base classes: access (Dependency), become (Flow), call (Usage), copy (Flow), create (Message), derive (Abstraction), destroy (Message), document (Abstraction), executable (Abstraction), facade (Package), file (Abstraction), framework (Package), friend (Dependency), global (AssociationEnd), implementation (Class), implementation (Generalization), import (Dependency), instantiate (Usage), invariant (Constraint), library (Abstraction), local (AssociationEnd), metaclass (Class), parameter (AssociationEnd), postcondition (Constraint), powertype (Class), precondition (Constraint), process (Classifier), refine (Abstraction), requirement (Comment), responsibility (Comment), self (AssociationEnd), send (Usage), stub (Package), table (Abstraction), thread (Classifier), trace (Abstraction), type (Class), utility (Classifier). | Open the stereotype list for each base class and verify the entries. | P1 |
| FR-UML-452 | The stereotype selector for an element or connector shall list only stereotypes whose base class matches the item. | Open the selector on a Dependency and verify «access» is offered and «utility» is not. | P1 |
| FR-UML-453 | Custom stereotypes shall be definable in the model's UML Types reference data with a base class and optional alternative image, and also usable as plain labels typed into the Stereotype field. | Define a custom stereotype with an image, apply it and verify; type a free label and verify. | P2 |
| FR-UML-454 | Elements that include Lifelines (sequence elements) shall not have their representation replaced by an alternative image stereotype. | Apply an image stereotype to a Lifeline and verify the lifeline representation is kept. | P2 |
| FR-UML-455 | An element or connector shall carry multiple stereotypes. | Apply two stereotypes to one Class and verify. | P1 |

Sources: [UML] "UML Stereotypes", "Apply Stereotypes", "Stereotype Selector", "Standard Stereotypes", "Stereotypes with Alternative Images", "Custom Stereotypes".

## 36. Model Validation

Model Validation checks elements, connectors, features and diagrams against UML rules arranged in rule groups, reporting coded violations.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-UML-456 | The system shall validate a selected element (with its children, features and connectors), a diagram (itself and its contents) or a Package (recursively), with keyboard shortcut Ctrl+Alt+V. | Validate each scope and verify the set of checked objects. | P2 |
| FR-UML-457 | A validation run shall show progress, be cancellable, and write results to a Model Validation output list where double-clicking a result selects the offending item on its diagram. | Run, cancel, rerun and double-click a result. | P2 |
| FR-UML-458 | A configuration dialog shall enable or disable each rule group: Element Well-Formedness, Element Composition, Element Property Validity, Element OCL Conformance, Relationship Well-Formedness, Relationship Property Validity, Relationship OCL Conformance, Feature Well-Formedness, Feature Property Validity, Feature OCL Conformance and Diagram Well-Formedness, plus rule groups contributed by add-ins and MDG Technologies. | Disable one group and verify its violations no longer appear. | P2 |
| FR-UML-459 | Each violation shall be reported with an ID of the form MVRxxnnnn where xx is the hexadecimal position of the rule group in the configuration list and nnnn the message number. | Trigger an OCL attribute violation and verify an ID starting MVR0A. | P2 |
| FR-UML-460 | Well-formedness rules shall report: element not a valid UML element; relationship not a valid UML relationship; relationship not legal between the given start and end element types; generalization of a leaf parent; generalization by a root child; self-generalization; Nesting connector not matching Browser nesting (warning); StateMachine violations; Sequence violations (Message operation not belonging to the target Lifeline); and Requirement not realized (a Requirement must be the target of a Realization, Association, Aggregation, Composition or Generalization). | Construct each case and verify the corresponding message. | P2 |
| FR-UML-461 | Element Composition rules shall report a missing required child (for example an Expansion Region without an input Expansion Node, an Exception Handler without an input Object Node), an element that cannot be a direct child of a Package (for example a Port), and an invalid child type for the parent. | Construct each case and verify the message. | P2 |
| FR-UML-462 | Property Validity rules shall report undefined required properties, invalid property values, an element that is both leaf and abstract, undefined or invalid relationship properties, and mismatches between an attribute and an association end of the same name. | Construct each case and verify the message. | P2 |
| FR-UML-463 | OCL Conformance rules shall evaluate constraints of type OCL on elements, relationships and attributes and report syntax errors and violated constraints. | Add a malformed OCL constraint and a violated one and verify both reports. | P2 |
| FR-UML-464 | The system shall offer a programmatic interface through which add-ins and MDG Technologies contribute additional validation rules. | Register a test rule and verify it appears in the configuration dialog and runs. | P4 |

Sources: [FUND] "Model Validation", "Configure Model Validation", "Run Validation", "Rules Reference", "Well-Formedness", "Element Composition", "Property Validity", "OCL Conformance".
