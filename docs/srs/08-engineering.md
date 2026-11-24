# 8. Software, database, schema and systems engineering

Area code: `ENG`

Baseline: Sparx Systems Enterprise Architect User Guide version 17.2 (guide PDFs dated 28 May 2026), Ultimate edition. Version 17.2 is the newest user guide published on sparxsystems.com at the time of writing; requests for 17.3 and 18.0 guide documents returned "not found".

This chapter covers every baseline function that turns a model into an engineering artefact (source code, DDL, schema files, transformed models, executable simulations) or turns an engineering artefact back into a model, plus the Visual Execution Analyzer that builds, runs, debugs, records, profiles and tests the code produced. Notation catalogues, diagram appearance and editing, document reporting, the model simulation engine and the scripting and automation API are specified in other chapters; this chapter references them only where an engineering function depends on them.

Scope notes:

- The 17.2 guide lists these code generation targets: ActionScript, Ada, ArcGIS, C, C# (.NET 1.1, 2.0 and 4.0), C++ (standard and .NET managed extensions, C++/CLI), Delphi, Java (including Java 1.5, AspectJ and generics), JavaScript, mFQL, MySQL, PHP, Python, Teradata SQL, Visual Basic, Visual Basic .NET, WorkFlowScript, and the hardware description languages VHDL, Verilog and SystemC. Reverse engineering is listed for ActionScript, Ada 2012, C, C#, C++, CORBA IDL (through an MDG Technology), Delphi, Java, PHP, Python, SystemC, Verilog, VHDL, Visual Basic and Visual Basic .NET.
- The 17.2 guide does not list Go, Rust, TypeScript or Swift as built-in code engineering languages. No requirements are derived for them; they can be added through the Code Template Framework and Grammar Framework requirements in this chapter (custom languages).
- Where the requirement text names a menu path it describes the baseline function only; Open Architect may place the command anywhere in its own shell (see CONVENTIONS.md, Baseline).
- Requirement IDs in this chapter are `FR-ENG-001` onward.

Common source documents used throughout this chapter (all public, Sparx Systems user guide series 17.2):

- Software Engineering: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf
- Information Engineering (database): https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf
- Schema models: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf
- Model Transformation: https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-transformation.pdf
- Visual Execution Analysis: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf
- Simulation and Behavior: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf
- Geospatial models: https://sparxsystems.com/resources/user-guides/17.2/model-domains/geospatial-models.pdf
- BPMN models: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf
- SysML models: https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

## 8.1 Code engineering languages and general model settings

Code engineering maps Classes, Interfaces, attributes, operations and connectors to source code in a set of target languages. Every Class carries a target language and generation file path. A model-wide default language is used for new Classes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-001 | The system shall support forward code generation for ActionScript (AS2.0 and AS3.0), Ada 2012, ArcGIS, C, C#, C++, Delphi, Java, JavaScript, mFQL, MySQL, PHP, Python, Teradata SQL, Visual Basic, Visual Basic .NET, WorkFlowScript, VHDL, Verilog and SystemC. | For each listed language, set a Class's language, generate code, and confirm a syntactically valid source file is produced. | P3 |
| FR-ENG-002 | The system shall support reverse engineering of source files for ActionScript, Ada 2012, C, C#, C++, Delphi, Java, PHP, Python, SystemC, Verilog, VHDL, Visual Basic and Visual Basic .NET. | Import one sample file per language and confirm Classes, attributes and operations are created. | P3 |
| FR-ENG-003 | The system shall support reverse engineering of CORBA IDL source files when the IDL MDG Technology is enabled. | Enable the IDL technology, import an .idl file, confirm interfaces and operations appear. | P3 |
| FR-ENG-004 | The system shall store a target language on every Class and Interface element and use it to select code templates and options during generation. | Set a Class to Java, generate; change to C#, generate; confirm each output uses the matching language syntax. | P3 |
| FR-ENG-005 | The system shall store a model-level "Default Language for Code Generation" applied to newly created Classes. | Set default to Python, create a Class, confirm its language is Python. | P3 |
| FR-ENG-006 | The system shall allow each built-in language to be disabled per user ("Disable Language"), hiding it from language selection lists. | Disable PHP, confirm PHP is absent from the Class language list and import menus; re-enable and confirm it returns. | P3 |
| FR-ENG-007 | The system shall provide a model option "Generate methods for implemented interfaces" that, when enabled, generates method stubs in a Class for every operation of each Interface it realizes. | Class realizing an Interface with 2 operations; enable option, generate; confirm 2 stubs in the Class. | P3 |
| FR-ENG-008 | The system shall provide a model option "Code page for source editing" selecting the character encoding (for example UTF-8, UTF-16, Windows-1252) used to read and write generated and imported source files. | Set UTF-8, generate a Class with non-ASCII notes, confirm file bytes are valid UTF-8; switch to Windows-1252 and confirm encoding changes. | P3 |
| FR-ENG-009 | The system shall provide a model option "Default name for associated attrib" used as the attribute name when an Association role has no name during code generation. | Create unnamed Association end, set default name "m_assoc", generate, confirm attribute is named from that default. | P3 |
| FR-ENG-010 | The system shall provide, on import, the choice "Always synchronize with existing file" (default, recommended) or "Replace (overwrite) existing source file". | Generate, edit file manually, regenerate under each setting; confirm edits preserved under synchronize and lost under overwrite. | P3 |
| FR-ENG-011 | The system shall allow most model-level code generation settings to be overridden per Class through an "Advanced" (Object Options) dialog reachable from the Generate Code dialog. | Override the Get prefix on one Class; generate two Classes; confirm only the overridden Class uses the custom prefix. | P3 |
| FR-ENG-012 | The system shall provide a "Reset Options" function that clears stored per-Class generation file names, resets per-Class default options, and optionally processes child Packages. | Run Reset Options with "Process Child Packages" on a Package; confirm file names cleared on all nested Classes. | P3 |
| FR-ENG-013 | The system shall allow an MDG Technology to define a code module whose language appears in the Source Code Engineering options with fields Default Extension, Import File Extensions, Generate Namespaces, Default Source Directory, Editor and Att Type, defined in the technology's CodeOptions. | Load an MDG Technology with a custom code module, confirm its language page shows the six fields with the technology values. | P3 |
| FR-ENG-014 | The system shall support Constraints and Receptions on Classes as code generation inputs, emitting them where the target language template uses them. | Add a Reception to a Class, generate with a template that lists Receptions, confirm output. | P3 |
| FR-ENG-015 | The system shall restrict code generation and reverse engineering to users holding the "Generate Source Code and DDL" and "Reverse Engineer From DDL And Source Code" permissions when repository security is enabled. | With security on, a user lacking the permission attempts generation and is refused; granting the permission allows it. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.2 Source code generation

Code is generated from Class and Interface elements to files. Generation can target one Class, a selection, or a whole Package tree with automatic directory creation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-016 | The system shall generate code for a single selected Class or Interface through a Generate Code dialog with the shortcut F11. | Select a Class, press F11, confirm the dialog opens with the Class preselected. | P3 |
| FR-ENG-017 | The Generate Code dialog shall provide a Path field with a file browser for the output file. | Set path to a new folder, generate, confirm the file is created there. | P3 |
| FR-ENG-018 | The Generate Code dialog shall provide a Target Language selector whose choice becomes the Class's stored language. | Change language to C# in the dialog, generate, reopen Class properties, confirm language is C#. | P3 |
| FR-ENG-019 | The Generate Code dialog shall provide two Import(s)/Header(s) text areas: for C++ the first is written to the header file and the second to the implementation (.cpp) file; for Java both are merged; for Visual Basic both are ignored. | Enter distinct text in both areas for a C++, a Java and a VB Class; confirm placement per language. | P3 |
| FR-ENG-020 | The Generate Code dialog shall provide a View button that opens the generated file in the configured editor for that language. | Generate, click View, confirm the file opens. | P3 |
| FR-ENG-021 | The system shall generate code for a multi-selection of Classes and Interfaces in batch with the shortcut Shift+F11, prompting for a file name for each element that has none. | Select 3 new Classes, press Shift+F11, confirm 3 save prompts and 3 files. | P3 |
| FR-ENG-022 | The system shall not offer code generation when the selection contains elements that are not Classes or Interfaces. | Select a Class and a Use Case, confirm the generate command is disabled. | P3 |
| FR-ENG-023 | The system shall generate code for a whole Package through a Generate Package Source Code dialog opened with Ctrl+Alt+K. | Select Package, press Ctrl+Alt+K, confirm dialog lists the Package's Classes with target files. | P3 |
| FR-ENG-024 | The Generate Package Source Code dialog shall provide a Synchronize option with values "Synchronize model and code", "Overwrite code" and "Do not generate" (generate only Classes without an existing file). | Run each mode on a Package with one existing file and one new Class; confirm the documented behaviour of each mode. | P3 |
| FR-ENG-025 | The Generate Package Source Code dialog shall provide "Auto Generate Files" which derives directories and file names from the Package hierarchy under a chosen Root Directory. | Enable, set root, generate nested Packages, confirm directory tree mirrors Package tree. | P3 |
| FR-ENG-026 | The Generate Package Source Code dialog shall provide "Retain Existing File Paths", which when combined with Auto Generate Files keeps paths already stored on Classes. | Class with a stored path; enable both options; confirm that Class is written to its stored path. | P3 |
| FR-ENG-027 | The Generate Package Source Code dialog shall provide "Include all Child Packages" to generate recursively. | Enable, confirm Classes from sub-Packages are listed and generated. | P3 |
| FR-ENG-028 | The Generate Package Source Code dialog shall list all candidate Classes with their target file, with Select All and Select None buttons, and generate only highlighted Classes. | Deselect one Class, generate, confirm no file for it. | P3 |
| FR-ENG-029 | The system shall prompt for an output file name for the second and later partial Classes generated from the same Class. | Generate a C# partial Class pair, confirm a prompt for the second file. | P3 |
| FR-ENG-030 | The system shall show generation progress messages and a Batch Generation status display during multi-element generation. | Generate 50 Classes, observe progress output listing each Class. | P3 |
| FR-ENG-031 | The system shall provide Live Code Generation: when enabled, changes to Classes, attributes and operations in the model are written to their associated source files immediately without a manual generate command. | Enable live generation, rename an attribute, confirm the source file changes within 2 seconds. | P3 |
| FR-ENG-032 | The system shall allow a Package to be marked as a namespace root, below which sub-Packages form the namespace (or Java package) hierarchy of generated code. | Mark Package "src" as root; generate Class in src/com/acme; confirm "package com.acme;" in Java output. | P3 |
| FR-ENG-033 | The system shall display a namespace-root Package with a distinct marker (coloured corner) on its Browser icon. | Set root, confirm the icon marker appears; clear root, confirm it disappears. | P3 |
| FR-ENG-034 | The system shall provide a Namespaces list showing all namespace roots, with actions "Locate Package in Browser" and "Clear Namespace Attribute". | Open list, double-click an entry, confirm Package is selected in the Browser; clear it and confirm the marker is removed. | P3 |
| FR-ENG-035 | The system shall provide "Suppress Namespace" on a Package below a namespace root, omitting that Package from generated namespace paths. | Suppress "internal" Package, generate, confirm "internal" is absent from the package declaration. | P3 |
| FR-ENG-036 | The system shall treat any Package whose name contains whitespace as a namespace root during code generation. | Package "My Code" containing Class; generate Java; confirm no package segment for "My Code" or its parents. | P3 |
| FR-ENG-037 | The system shall support generating code from behavioural models nested under a Class (StateMachines, Activities, Interactions) as part of the Class's code; see section 8.11. | Generate a Class owning a StateMachine and confirm behaviour methods are present. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.3 Synchronisation (round trip engineering)

Synchronisation keeps model and code aligned in both directions without overwriting method bodies or model-only information.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-038 | The system shall provide Synchronize Package with Update Type "Forward Engineer" (model to code) or "Reverse Engineer" (code to model) and an option to include child Packages. | Run each direction on a Package with one difference each way; confirm the target side is updated. | P3 |
| FR-ENG-039 | Forward synchronisation shall add new attributes and operations from the model into existing source files while leaving existing code, including method bodies, intact. | Hand-write a method body, add a new attribute in the model, synchronise, confirm body unchanged and attribute added. | P3 |
| FR-ENG-040 | Forward synchronisation shall update existing sections (declarations, notes) of features that exist in both model and code. | Change an operation's parameter type in the model, synchronise, confirm the signature in code changes. | P3 |
| FR-ENG-041 | The system shall provide synchronisation format hints for new sections (synchNewClassNotesSpace, synchNewAttributeNotesSpace, synchNewOperationNotesSpace, synchNewOperationBodySpace, synchNamespaceBodyIndent) set in File templates; see section 8.16. | Set synchNewOperationBodySpace to "\n\n", add operation, synchronise, confirm two newlines. | P3 |
| FR-ENG-042 | When the option "On forward synch, prompt to delete code features not in model" is set and differences exist, the system shall show a Synchronize Element dialog listing code features absent from the model. | Delete an operation from the model, synchronise, confirm the dialog lists it. | P3 |
| FR-ENG-043 | The Synchronize Element dialog shall offer per-feature actions Delete (remove from code), Reassign (map to a model feature chosen in a "Select the Corresponding Class Feature" dialog), Ignore (default, action "<none>") and Reset to Default, plus Select All and Clear All. | Apply each action to one feature, press OK, confirm code reflects each action. | P3 |
| FR-ENG-044 | Reassign shall only be available when the model has a feature not already defined in code. | With no unmatched model features, confirm Reassign is disabled. | P3 |
| FR-ENG-045 | The system shall provide the option "On reverse synch, delete model attributes not in code". | Remove a field from code, reverse synchronise with option on and off; confirm deletion only when on. | P3 |
| FR-ENG-046 | The system shall provide the option "On reverse synch, delete model methods not in code". | Same test for a method. | P3 |
| FR-ENG-047 | The system shall provide the option "On reverse synch, delete model associations not in code", removing Associations and Aggregations whose corresponding attribute is missing in code. | Remove a reference field, reverse synchronise, confirm Association removed only when option on. | P3 |
| FR-ENG-048 | The system shall provide the option "Include method bodies in model when reverse engineering", storing method bodies in the operation's code/behaviour field. | Reverse a Class with option on; confirm operation body text stored in the model. | P3 |
| FR-ENG-049 | The system shall provide the option "After save, re-select edited item" controlling whether the attribute/operation editor keeps the saved feature selected or clears for rapid entry. | Toggle option, save a feature, observe editor state. | P3 |
| FR-ENG-050 | The system shall not synchronise behavioural (generated behaviour) code; behavioural code shall only be generated as part of whole-file generation. | Generate StateMachine code, edit generated behaviour, synchronise; confirm model unchanged and the user is informed. | P3 |
| FR-ENG-051 | The system shall provide a "Prompt when synchronizing (reversing)" option that asks for confirmation before reverse synchronisation. | Enable, open a changed source file, confirm prompt appears. | P3 |
| FR-ENG-052 | The system shall provide "Use timestamps" during directory import so that whichever of model or code has the later timestamp takes precedence. | Change code later than model, import with timestamps; confirm code wins; reverse the order and confirm model wins. | P3 |
| FR-ENG-053 | The system shall provide an F7 "synchronize element with code" command for a selected element. | Select Class, press F7, confirm synchronisation runs. | P3 |
| FR-ENG-054 | The system shall provide a code editor option "Automatically Reverse Engineer on File Save" so that Ctrl+S in the built-in editor re-synchronises the Class from the saved file. | Enable, add a field in the editor, press Ctrl+S, confirm attribute appears in model. | P3 |
| FR-ENG-055 | The system shall provide a "Save Source and Re-Synchronize Class" command in the code editor. | Edit file, use command, confirm model updated. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.4 Reverse engineering source code and projects

Source files, whole directory trees and IDE project files can be imported into Packages and diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-056 | The system shall import one or more selected source files of a chosen language into the current diagram's Package, creating Classes, attributes, operations and connectors. | Select 3 Java files, import, confirm 3 Classes on the diagram. | P3 |
| FR-ENG-057 | The language list for file import shall include any custom languages defined through the Code Template and Grammar Frameworks. | Define a custom language with a grammar, confirm it appears in the import list. | P3 |
| FR-ENG-058 | After importing all files the system shall run a second pass that resolves Associations and Generalizations between the imported Classes. | Import two files where A extends B in a single batch; confirm the Generalization connector exists. | P3 |
| FR-ENG-059 | The system shall display import progress during file and directory import. | Import 200 files, observe progress updates. | P3 |
| FR-ENG-060 | When importing a C header (.h), the system shall search for the matching .c implementation file using the extension and search path in the C options. | Import foo.h with foo.c in configured path; confirm parameter names from foo.c are used. | P3 |
| FR-ENG-061 | When importing a C++ header, the system shall search for the matching .cpp file using the C++ options extension and search path, and use it to resolve parameter names and method notes. | Same test for C++. | P3 |
| FR-ENG-062 | The C++ importer shall ignore raw function pointer declarations and shall import function pointers declared through a typedef as attributes of that typedef type. | Import header with both forms; confirm only typedef-based pointers become attributes. | P3 |
| FR-ENG-063 | The Java importer shall support AspectJ: aspects as Classes stereotyped "aspect", pointcuts as operations stereotyped "pointcut", advice as operations stereotyped "advice" with the pointcut stored in the behaviour field, intertype members tagged "className", and afterAdvice tags "returning" or "throwing". | Import an AspectJ file with each construct, confirm the stated mapping. | P3 |
| FR-ENG-064 | The importer shall accept these file types per language: ActionScript .as; C .h and .c; C++ .h (with .cpp); C# .cs; Delphi .pas; Java .java; PHP .php, .php4, .inc; Python .py; Visual Basic .cls; VB.NET .vb. | Import one file of each extension through the matching language. | P3 |
| FR-ENG-065 | The PHP importer shall support nested "if" condition syntax. | Import PHP with nested conditional class definitions, confirm successful parse. | P3 |
| FR-ENG-066 | When reverse engineering templated attributes, the importer shall create an Association with parameter substitutions when a Class with matching template parameters exists, or when the type matches a defined Collection Class or Additional Collection Class (C#, C++, Java). | Import List<Order> field with Order in model, confirm Association to Order. | P3 |
| FR-ENG-067 | The system shall provide Import Source Directory (shortcut Ctrl+Shift+U) with fields Root directory, Source Type and File extensions (semicolon separated). | Import a directory with ".java;.jav", confirm only matching files processed. | P3 |
| FR-ENG-068 | Import Source Directory shall provide "Recursively Process Subdirectories". | Toggle and confirm sub-folders included or excluded. | P3 |
| FR-ENG-069 | Import Source Directory shall provide "Perform a Dry Run" with a View Log button showing the predicted outcome without changing the model. | Dry run, confirm model unchanged and log lists actions. | P3 |
| FR-ENG-070 | Import Source Directory shall provide "Import components from" to create component elements for additional file types defined in Import Component Types. | Define ".xml" as Component stereotype "config", import, confirm Components created. | P3 |
| FR-ENG-071 | Import Source Directory shall provide "Do not import private members". | Import with option, confirm private fields absent. | P3 |
| FR-ENG-072 | Import Source Directory shall provide "Prompt for Missing Macro Definitions", prompting the user to define unrecognised macros encountered by the parser. | Import C++ with unknown macro, confirm prompt, define it, confirm parse continues. | P3 |
| FR-ENG-073 | Import Source Directory shall provide Package Structure choices: Package per directory, Package per namespace, Package per file, limited according to the source type. | Run each choice, confirm resulting Package tree. | P3 |
| FR-ENG-074 | Import Source Directory shall provide "Create Diagram for each Package" with an Options button selecting which element features appear on created diagrams. | Enable, confirm one diagram per created Package. | P3 |
| FR-ENG-075 | Import Source Directory shall provide Synchronization choices "Synchronize" (update existing Classes preserving model-only information such as diagram positions) and "Overwrite" (delete and recreate). | Run both, confirm diagram positions kept only under Synchronize. | P3 |
| FR-ENG-076 | Import Source Directory shall provide "Remove Classes not found in code" with choices "Never delete", "Prompt for action" and "Always delete". | Remove a file then re-import under each choice; confirm behaviour. | P3 |
| FR-ENG-077 | With "Prompt for action", the system shall list missing Classes, all marked for deletion by default, with an Ignore button to keep selected Classes. | Re-import with 2 missing Classes, ignore one, confirm only the other is deleted. | P3 |
| FR-ENG-078 | The system shall import Visual Studio solutions (.sln) or a running Visual Studio instance, generating a Class model per selected project. | Import a 2-project solution, confirm 2 project Packages. | P3 |
| FR-ENG-079 | The Visual Studio and Mono solution import shall provide options: project list with All/None, Perform a Dry Run with View Log, Create Package per File, Prompt for Missing Macro Definitions (not for Mono), Create Diagram for Each Package, Generate Analyzer Scripts, and Startup Project. | Exercise each option and confirm effect. | P3 |
| FR-ENG-080 | For Visual Studio, "Generate Analyzer Scripts" shall create an Analyzer Script for each project configuration and each solution configuration. | Solution with Debug/Release, confirm scripts created per configuration. | P3 |
| FR-ENG-081 | The system shall import Mono solutions targeting Linux or Windows, generating Analyzer Scripts that build with msbuild. | Import Mono solution with Linux target, confirm script build command uses msbuild. | P3 |
| FR-ENG-082 | The system shall import Eclipse Java projects from the .project file and ANT build, creating a Class model and Analyzer Scripts for selected ANT targets and for each selected debug protocol (JDWP or JVMTI). | Import Eclipse project selecting 2 ANT targets and JDWP, confirm 2 build scripts and a JDWP debug script. | P3 |
| FR-ENG-083 | The system shall import NetBeans Java projects from the NetBeans XML project file and ANT build with the same outputs as the Eclipse import. | Import NetBeans project, confirm model and scripts. | P3 |
| FR-ENG-084 | Startup Project shall make the selected project's script the model default target of debug and execute commands. | Select startup project, press the run command, confirm that project runs. | P3 |
| FR-ENG-085 | The system shall provide Import Component Types, a list of file extension to element type and stereotype mappings used when importing a directory, editable with Save, New and Delete. | Add, save, delete entries; confirm persistence. | P3 |
| FR-ENG-086 | Import Component Types and Language Macros shall be transferable between models as reference data. | Export reference data with component types, import into new model, confirm entries. | P3 |
| FR-ENG-087 | The system shall create Classes for import from Execution Analyzer recordings and profiles: the code files touched in a recording or profile session can be reverse engineered in one operation. | After a recording, run "Import Code from Analysis", confirm the touched Classes are imported. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.5 Binary module import, resource scripts and Win32 dialogs

Compiled .NET assemblies and Java archives can be reverse engineered, and Win32 dialog resources can be round-tripped through .rc files.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-088 | The system shall reverse engineer Java Archive (.jar) files into Packages and Classes. | Import a JAR with 10 classes, confirm Packages and Classes created. | P3 |
| FR-ENG-089 | The system shall reverse engineer .NET PE files (.exe, .dll) that contain .NET assembly metadata, and shall reject native Windows binaries without assembly data with a clear message. | Import a .NET DLL successfully; import a native DLL and confirm rejection message. | P3 |
| FR-ENG-090 | The system shall reverse engineer .NET Intermediate Language (.il) files. | Import an .il file, confirm types created. | P3 |
| FR-ENG-091 | For .NET binaries the system shall offer import methods "reflection", "disassembly" and "let the system decide", where the automatic choice may combine both. | Import mscorlib-like assembly not loadable by reflection under automatic mode, confirm success. | P3 |
| FR-ENG-092 | Open Architect shall read .NET metadata and Java class files directly without requiring the .NET runtime or Microsoft Ildasm, while producing the same model result as the baseline reflection and disassembly methods. [unverified] | Import the same assembly on a machine without .NET SDK; compare model to a reference import. | P3 |
| FR-ENG-093 | Binary import shall provide "Do not import private members", "Synchronize" or "Overwrite" handling of existing Classes, "create a diagram for each Package", and options for what is shown on created diagrams. | Exercise each option. | P3 |
| FR-ENG-094 | The system shall import Microsoft Windows Resource Script (.rc) files containing dialog definitions, creating elements stereotyped "win32Dialog" with their controls. | Import an .rc with 3 dialogs, confirm 3 dialog elements with controls. | P3 |
| FR-ENG-095 | Resource script import shall provide fields Resource File, Resource ID ("All" or a specific dialog ID) and Language (defaulting to the computer locale). | Import a single dialog by ID with a non-default language, confirm only that dialog imported. | P3 |
| FR-ENG-096 | The system shall export a modelled win32Dialog to an .rc file and forward synchronise dialog changes using the synchronise code command (F7). | Change a control's position, press F7, confirm .rc updated. | P3 |
| FR-ENG-097 | The system shall provide a Win32 User Interface toolbox and diagram for designing new dialogs from scratch with Win32 controls (for example Button, Edit Control, Combo Box, List Box, Check Box, Radio Button, Group Box, Static Text, Picture) that render as their Win32 counterparts. [unverified] | Create a dialog with each control type, export to .rc, compile with rc.exe without errors. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf

## 8.6 Source code engineering options

User-level preferences and model-level options govern formatting, comments, property generation, object lifetime members and editors.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-098 | The system shall provide a source code option "Wrap long comment lines at" (number of characters) used by comment generation macros. | Set 40, generate a Class with long notes, confirm comment lines are at most 40 characters plus prefix. | P3 |
| FR-ENG-099 | The system shall provide "Auto Layout Diagram on Import" choosing whether and when a diagram is laid out automatically after code import. | Set to auto layout, import, confirm the diagram is laid out. | P3 |
| FR-ENG-100 | The system shall provide "Default Layout Diagram type" choosing the layout algorithm for diagrams generated from code. | Choose a layout, import, confirm the layout applied. | P3 |
| FR-ENG-101 | The system shall provide "Output files use both CR & LF" selecting CRLF (on) or LF (off) line endings in generated files. | Generate with each setting, inspect line endings in bytes. | P3 |
| FR-ENG-102 | The system shall provide "Remove hard breaks from comments on import". | Import a multi-line comment with option on, confirm notes are reflowed into a paragraph. | P3 |
| FR-ENG-103 | The system shall provide "Auto generate role names when creating code" for unnamed Association roles. | Enable, generate an Association with unnamed role, confirm generated role name. | P3 |
| FR-ENG-104 | The system shall provide "Do not generate members where association direction is 'Unspecified'". | Enable, generate Class with unspecified Association, confirm no member generated. | P3 |
| FR-ENG-105 | The system shall provide "Create dependencies for operation returns and parameter types" on import. | Import a Class whose method returns a model Class, confirm a Dependency is created. | P3 |
| FR-ENG-106 | The system shall provide "Comments: Generate" and "Comments: Reverse" options controlling comment output and comment import. | Disable Generate, confirm no comments; disable Reverse, confirm notes not filled on import. | P3 |
| FR-ENG-107 | The system shall provide "Remove prefixes when generating Get/Set properties" with a semicolon separated prefix list (for example "m_;_") and a "Treat as suffixes" option. | Prefix "m_", attribute m_count, create property, confirm GetCount/SetCount; enable suffix mode with "_x" and verify. | P3 |
| FR-ENG-108 | The system shall provide "Capitalized Attribute Name for Properties". | Enable, create property for "count", confirm property name "Count". | P3 |
| FR-ENG-109 | The system shall provide "Use 'Is' for Boolean property Get()". | Enable, Boolean attribute "active", confirm getter "IsActive". | P3 |
| FR-ENG-110 | The system shall provide Object Lifetime options: generate Constructor (with C++ inline option and visibility Private/Protected/Public), Copy Constructor (with inline and visibility) and Destructor (with inline, virtual and visibility). | Enable each with various visibilities, generate C++ and Java, confirm members and modifiers. | P3 |
| FR-ENG-111 | The system shall provide Code Editor options: DDL Editor (blank means built-in), Default Database, MySQL Storage Engine, "Use inbuilt editor if no external editor set", Show Line Numbers, Show Structure Tree, Automatically Reverse Engineer on File Save, "Don't parse files larger than" (size limit), Font/Style/Syntax Highlighting, and Configure File Associations. | Change each option and observe the effect in the editor or DDL generation. | P3 |
| FR-ENG-112 | The system shall allow an external editor executable to be configured per language, used to open generated files when set. | Configure an external editor for Java, open Java source, confirm external program launched. | P3 |
| FR-ENG-113 | The system shall provide the "Prompt for action" and other per-user options persistently per user per machine, and model options persistently in the model shared by all users. | Change a user option and a model option, open model on another machine, confirm only the model option carries over. | P3 |
| FR-ENG-114 | The system shall allow configuring the operating system file associations so that chosen source file types open in Open Architect. | Associate .java, double-click a .java file in the OS file manager, confirm it opens in the Open Architect editor. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.7 Per-language options

Each built-in language has user-level options (apply to the current user in all models) and model-level options (apply to all users of the current model). The common user-level fields for most languages are Disable Language, default source directory, editor for the language and import file extensions.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-115 | The system shall store per-language user options separately from per-language model options and present both for every built-in language. | For C++, change a user and a model option, reopen on another user account, confirm only the model option persists. | P3 |
| FR-ENG-116 | Every built-in language shall have a user option for its default source directory, used as the starting directory for generation and import. | Set Java default directory, open Generate Code, confirm path defaults there. | P3 |
| FR-ENG-117 | Every built-in language shall have a user option naming the editor used to edit its source code. | Set editor for Python, open Python source, confirm editor used. | P3 |
| FR-ENG-118 | Every built-in language shall have a model option for the default file extension of generated files. | Change C# extension to ".cs.txt", generate, confirm extension. | P3 |
| FR-ENG-119 | Every language that generates Associations shall have a Collection Classes button opening the Collection Classes for Association Roles dialog (section 8.9). | Open dialog from each language page. | P3 |
| FR-ENG-120 | ActionScript model options shall include the default version to generate with values AS2.0 and AS3.0. | Generate the same Class in each version, confirm syntax differences (for example package block in AS3.0). | P3 |
| FR-ENG-121 | Ada 2012 user options shall include: whether the Tagged Record name equals the Package name; an alternative Tagged Record name to locate; whether to create a reference type for the Tagged Record if missing; the reference type name (default "Ref"); the reference parameter style of a Reference/Access type; whether to ignore the reference parameter name; and the reference parameter name to locate. | Reverse engineer Ada sources under each option combination and confirm mapping. | P3 |
| FR-ENG-122 | ArcGIS code options shall be available only when the ArcGIS MDG Technology is enabled. | Disable ArcGIS technology, confirm its options page is hidden. | P3 |
| FR-ENG-123 | C user options shall include: default attribute type (fixed as int); whether a #define constant is imported as an attribute; whether method comments are generated to and reversed from the declaration; whether to the implementation; whether comments are updated on regeneration; whether the implementation file is updated on regeneration; and the implementation file search path relative to the header. | Toggle each and confirm effect on generation and import. | P3 |
| FR-ENG-124 | C model options shall include header and source extensions and "Object Oriented Support"; when True they shall enable Namespace delimiter, whether the first operation parameter is a Class reference, parameter reference style, reference parameter name, default Constructor name and default Destructor name. | Set OO support True with "self" as reference name, generate, confirm each operation takes "self" first. | P3 |
| FR-ENG-125 | C, C++, C# and Java model options shall include StateMachine Engineering settings "Use the new StateMachine Template" (True uses the Release 11 and later templates, False uses the legacy templates) and "Generate Trace Code". | Toggle each, generate StateMachine code, confirm template set and trace statements change. | P3 |
| FR-ENG-126 | C# user options shall include: default attribute type; generate Namespaces; remove hard carriage returns from summary tags; generate a Finalizer method; generate a Dispose method. | Toggle Finalizer and Dispose, confirm presence in generated Class. | P3 |
| FR-ENG-127 | C# model options shall include default extension and additional Collection Classes with defaults "List<#TYPE#>;Stack<#TYPE#>;Queue<#TYPE#>;". | Open options in a new model, confirm defaults. | P3 |
| FR-ENG-128 | C++ user options shall include: default attribute type; generate Namespaces; comment style for generating and processing comments (including XML.NET and C style); generate/reverse method comments to the declaration; to the implementation; update comments on regeneration; update the implementation file on regeneration; and the implementation file search path relative to the header. | Toggle each, confirm effect. | P3 |
| FR-ENG-129 | C++ model options shall include: C++ version (including ANSI and .NET managed variants, selecting the template set and property style); default reference type for by-reference attributes; header and source extensions; default Get prefix; default Set prefix; and additional Collection Classes with defaults "CArray<#TYPE#>;CMap<CString,LPCTSTR,#TYPE#*,#TYPE#*>;". | Switch C++ version and confirm a different template set is used. | P3 |
| FR-ENG-130 | Delphi user options shall include default attribute type, default source directory and default editor; model options shall include header and source extensions. | Confirm fields present and effective. | P3 |
| FR-ENG-131 | The system shall provide a Delphi Properties editor, opened from a Delphi Class's context menu, listing Delphi properties stored as Tagged Values with fields name, scope (Public or Published only), type (any Class in the model), Read and Write accessors (attributes or operations of the Class), Stored (True/False), Implements and default value. | Create a property with each field set, generate Delphi, confirm "property" declaration with read/write/stored/default clauses. | P3 |
| FR-ENG-132 | The system shall display public Delphi properties with a "+" prefix and published Delphi properties with a "^" prefix in the Class compartment. | Create one of each, confirm displayed prefixes. | P3 |
| FR-ENG-133 | Renaming a Delphi property and forward generating shall add a new property in code and leave the old one for the user to remove. | Rename and regenerate, confirm both exist in code. | P3 |
| FR-ENG-134 | Java user options shall include the default attribute type selected from a list. | Choose "String", add attribute, confirm default type. | P3 |
| FR-ENG-135 | Java model options shall include default extension, Get prefix, Set prefix, StateMachine Engineering options and additional Collection Classes with defaults "HashSet<#TYPE#>;Map<String,#TYPE#>;". | Confirm defaults in a new model. | P3 |
| FR-ENG-136 | MySQL language user options shall include default attribute type, default source directory, import extensions, editor and default owner; model options shall include default extension. | Confirm fields present and effective. | P3 |
| FR-ENG-137 | PHP user options shall include a semicolon separated list of import extensions, default directory and default editor; model options shall include default PHP version to generate (PHP 4 and PHP 5), default extension, Get prefix and Set prefix. | Generate PHP 4 and PHP 5 for the same Class and confirm visibility keywords only in PHP 5. | P3 |
| FR-ENG-138 | Python user options shall include default source directory and default editor; model options shall include default extension. | Confirm fields present. | P3 |
| FR-ENG-139 | SystemC, Teradata, VB.NET, Verilog and VHDL shall each provide user options for default source directory and editor (Teradata and VB.NET also default attribute type; VB.NET also generate namespaces) and model options for default extension and Collection Classes. | Confirm fields present for each language. | P3 |
| FR-ENG-140 | Visual Basic user options shall include default attribute type, default source directory, import extensions and default editor. | Confirm fields present. | P3 |
| FR-ENG-141 | Visual Basic model options shall include: Visual Basic version; default extension; MTS transaction mode for MTS objects; Multi Use (True/False); Persistable; data binding behaviour; data source behaviour; Global namespace; Exposed; and Creatable (True/False). | Change each option and confirm the corresponding attribute lines in the generated .cls header. | P3 |
| FR-ENG-142 | The system shall provide a code generation option field substitution macro for each language option so templates can read the option value (for example genOptCPPGetPrefix, genOptCSGenDispose, genOptJavaGetPrefix, genOptPHPVersion, genOptVBVersion, genOptActionScriptVersion, genOptWrapComment, genOptDefaultDatabase). | Write a template that prints each listed macro, generate, confirm values match the options. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.8 Modeling conventions per language

Modeling conventions are the stereotypes, Tagged Values and element properties that map UML constructs to language syntax. They must round trip: a construct imported from code regenerates to equivalent code.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-143 | The system shall implement the ActionScript modeling conventions (stereotypes and Tagged Values for packages, dynamic classes, getters and setters, intrinsic members) for import and generation. [unverified] | Round trip a sample covering each ActionScript construct; diff original and regenerated code for structural equality. | P3 |
| FR-ENG-144 | The system shall implement the Ada 2012 conventions mapping Packages, tagged records, access types, subprograms, generics and Tagged Values for Ada-specific properties. [unverified] | Round trip an Ada 2012 sample; confirm structural equality. | P3 |
| FR-ENG-145 | The system shall implement the C conventions, including mapping a .h/.c pair to a Class, functions to operations, global variables to attributes, structs, enums, typedefs and unions to stereotyped Classes, and #define constants to attributes when enabled. | Round trip a C sample. | P3 |
| FR-ENG-146 | The system shall implement Object Oriented C: when OO support is on, a Class maps to a struct plus functions whose names are prefixed with the Class name and the namespace delimiter, with the first parameter a reference to the struct. | Generate an OO-C Class with 2 operations, confirm naming and first-parameter convention. | P3 |
| FR-ENG-147 | The system shall implement the C# conventions, including partial classes, properties (stereotype "property"), indexers, events, delegates, structs, enums, generics, attributes (annotations), extension methods, namespaces, "sealed", "static", "readonly", "const", "override", "virtual", "abstract", "extern", "unsafe" and "params". [unverified] | Round trip a C# sample using each construct. | P3 |
| FR-ENG-148 | The system shall implement the C++ conventions, including header/implementation pairs, templates and template parameters, inline methods, const and volatile, friend declarations, typedefs, enums, unions, structs, namespaces, pure virtual operations, operator overloads, initialiser lists and macros captured as DeclMacro Tagged Values. | Round trip a C++ sample using each construct. | P3 |
| FR-ENG-149 | The system shall implement the Managed C++ (.NET extensions) conventions for __gc, __value, __interface, properties and delegates. [unverified] | Round trip a Managed C++ sample. | P3 |
| FR-ENG-150 | The system shall implement the C++/CLI conventions for ref class, value class, interface class, properties, events, delegates and handle (^) types. [unverified] | Round trip a C++/CLI sample. | P3 |
| FR-ENG-151 | The system shall implement the Delphi conventions, including units, Classes, records, properties via Delphi Properties, published scope and overloaded methods. | Round trip a Delphi sample. | P3 |
| FR-ENG-152 | The system shall implement the Java conventions, including packages, generics, annotations, enums, static nested and inner Classes, interfaces with default methods, "final", "synchronized", "transient", "volatile", "native", "strictfp" and throws clauses. [unverified] | Round trip a Java sample. | P3 |
| FR-ENG-153 | The system shall implement the AspectJ conventions (aspect Classes, pointcut and advice operations, intertype members) as given in section 8.4. | Round trip an AspectJ sample. | P3 |
| FR-ENG-154 | The system shall implement the PHP conventions, including PHP 4 and PHP 5 Class syntax, interfaces, abstract and final Classes, static members, constants and type hinting. [unverified] | Round trip a PHP sample. | P3 |
| FR-ENG-155 | The system shall implement the Python conventions, including modules, Classes, base Classes, instance attributes from __init__, class attributes, decorators and private naming. [unverified] | Round trip a Python sample. | P3 |
| FR-ENG-156 | The system shall implement the SystemC conventions mapping modules (SC_MODULE), ports, signals, processes and constructors to stereotyped Classes, attributes and operations. [unverified] | Round trip a SystemC sample. | P3 |
| FR-ENG-157 | The system shall implement the VB.NET conventions, including namespaces, modules, structures, properties, events, delegates, Partial, Shared, Overridable, MustOverride, NotInheritable and generics. [unverified] | Round trip a VB.NET sample. | P3 |
| FR-ENG-158 | The system shall implement the Verilog conventions mapping modules, ports (input, output, inout), parameters, wires, registers and always blocks to stereotyped elements. [unverified] | Round trip a Verilog sample. | P3 |
| FR-ENG-159 | The system shall implement the VHDL conventions mapping entities, architectures, ports, generics, signals, processes and configurations to stereotyped elements. [unverified] | Round trip a VHDL sample. | P3 |
| FR-ENG-160 | The system shall implement the Visual Basic 6 conventions for .cls Class modules, properties (Get, Let, Set), events and the VB-specific attributes from the VB model options. | Round trip a VB6 .cls sample. | P3 |
| FR-ENG-161 | The system shall document each language's modeling conventions in its own help, describing which stereotype, Tagged Value or property maps to which language construct. | Open help for each language, confirm a convention table exists. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.9 Collection classes, local paths, language macros and language data types

Supporting reference data that controls how Associations, paths, preprocessor macros and primitive types are handled.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-162 | The Collection Classes for Association Roles dialog shall define, per language, a default Collection Class, an ordered Collection Class and a qualified Collection Class used for roles with multiplicity greater than 1. | Set three different classes, generate three Associations (plain, ordered, qualified), confirm each type. | P3 |
| FR-ENG-163 | The system shall allow Class-specific Collection Classes set from the Class properties that override language defaults. | Set Class-level default to "Vector<#TYPE#>", confirm it overrides the language default. | P3 |
| FR-ENG-164 | Collection class selection precedence shall be: qualifier set uses qualified collection (Class then language); else ordered set uses ordered collection (Class then language); else default collection (Class then language). | Test all six combinations, confirm chosen collection matches precedence. | P3 |
| FR-ENG-165 | The marker #TYPE# in a collection name shall be replaced by the target Class name during generation and matched in reverse during import. | Collection "Vector<#TYPE#>" to Class Foo generates "Vector<Foo>"; import "Vector<Foo>" creates Association to Foo. | P3 |
| FR-ENG-166 | The system shall provide a Local Paths dialog defining per-user, per-machine path variables with fields Path, ID, Type (language), and a list ordered most recent first with up/down reorder, New, Save, Delete and Close. | Define JAVA_SRC, reorder, delete, confirm persistence. | P3 |
| FR-ENG-167 | The system shall store generated and imported file paths using the matching local path ID (for example %JAVA_SRC%\Foo.java) and expand them to each user's own directory. | Two users with different JAVA_SRC both generate the same Class to their own directory. | P3 |
| FR-ENG-168 | The Local Paths dialog shall provide "Apply Path" (convert matching absolute paths in the model to the ID form) and "Expand Path" (convert ID form back to absolute paths). | Apply, inspect stored path; expand, inspect again. | P3 |
| FR-ENG-169 | Local paths shall also be used by version control, XML schema generation, Analyzer Scripts and document and web report generation. | Use %ID% in an Analyzer Script build command and confirm expansion at run time. | P3 |
| FR-ENG-170 | The system shall provide a Language Macros (Preprocessor Macros) list whose entries are ignored by the C and C++ parsers during reverse engineering. | Define "EXPORT_API", import "class EXPORT_API Foo", confirm Class Foo imported. | P3 |
| FR-ENG-171 | A macro used in a Class or operation declaration and defined in the list shall be stored as Tagged Values DeclMacro1, DeclMacro2 and so on, and regenerated in place on forward engineering. | Round trip "class __declspec Foo", confirm tag DeclMacro1="__declspec" and regenerated declaration. | P3 |
| FR-ENG-172 | The Language Macros list shall support block macros written "BEGIN ^ END" where the parser skips everything from the first token to the second, with spaces around "^" required. | Define "BEGIN_INTERFACE_PART ^ END_INTERFACE_PART", import code with that block, confirm skipped. | P3 |
| FR-ENG-173 | The Language Macros list shall support function macros written "NAME()" (skip token and parenthesised arguments) and "NAME() {}" (also skip a following brace body); a function macro with body shall not combine with a block macro. | Define both forms, import, confirm skipping. | P3 |
| FR-ENG-174 | Language Macros shall be exportable and importable as reference data ("Macro List"). | Export, import into new model, confirm entries. | P3 |
| FR-ENG-175 | The system shall maintain a Programming Languages Datatypes list per language (product) with type name, common (generic) type and default values, used for attribute type drop-downs and for transformation type conversion. | Add type "money" to Java mapped to common type "decimal", confirm it appears in the type list. | P3 |
| FR-ENG-176 | The system shall allow adding a new programming language product with its datatypes, after which the language becomes available in the Code Template Editor once at least one datatype exists. | Add product "Kotlin" with one type, confirm it appears in the template editor language list. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.10 Code editors

The integrated source code editor views and edits generated, imported and external files with language-aware features.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-177 | The system shall provide four code editor variants: Source Code View in the main view area (F12 or Ctrl+E on an element), a docked Source Code window, a file editor for arbitrary files, and the behaviour/operation code editor. | Open each variant, confirm display. | P3 |
| FR-ENG-178 | For C++ Classes the editor shall show header and implementation files on separate tabs. | Press F12 on a C++ Class, confirm two tabs. | P3 |
| FR-ENG-179 | When an element without a source file is selected, the editor shall open the source of a linked operation's or attribute's owning element if such a link exists. | Link a Use Case to an operation with code, press F12 on the Use Case, confirm the operation's code opens. | P3 |
| FR-ENG-180 | The system shall open the directory of an element's source file in the operating system file manager with Ctrl+Alt+Y. | Press Ctrl+Alt+Y on a Class, confirm folder opens. | P3 |
| FR-ENG-181 | The editor shall open external files (Ctrl+Alt+O) and create new source files. | Open an arbitrary .py file, create a new file, save both. | P3 |
| FR-ENG-182 | The editor shall provide syntax highlighting for: Ada (.ada, .ads, .adb), ActionScript (.as), BPEL (.bpel), C++ (.h, .hh, .hpp, .c, .cpp, .cxx), C# (.cs), SQL DDL (.sql), Delphi/Pascal (.pas), Diff/Patch (.diff, .patch), DTD (.dtd), DOS batch (.bat), DOS command (.cmd), HTML (.html), IDL (.idl, .odl), Java (.java), JavaScript (.javascript), JScript (.js), modified BNF grammar (.mbnf), PHP (.php, .php4, .inc), Python (.py), SGML (.sgml), SystemC (.sc), Visual Basic 6 (.bas), VB.NET (.vb), VBScript (.vbs), Verilog (.v), VHDL (.vhdl), Resource scripts (.rc), XML (.xml), XSD and XSL. | Open one sample of each type, confirm keyword colouring. | P3 |
| FR-ENG-183 | The editor shall show a structure tree (outline) of parsed files for supported languages and XML, mirroring XML document order, and selecting a node shall move the cursor to it. | Open a C# file, click a method in the tree, confirm cursor moves. | P3 |
| FR-ENG-184 | When editing behaviours of elements in a StateMachine or Activity diagram, the editor structure tree shall list all elements of that diagram with their behaviours for editing in one window. | Open behaviour editor for a StateMachine, confirm all States with entry/do/exit listed. | P4 |
| FR-ENG-185 | The editor shall provide line numbers, bookmarks (Ctrl+F2 toggle, F2 next, Shift+F2 previous, Ctrl+Shift+F2 clear all), cursor history (Ctrl+- back, Ctrl+Shift+- forward), brace matching (Ctrl+E, Ctrl+Shift+E extend), automatic indentation, indentation scope guides, zoom (Ctrl+keypad +, -, / restore) and go to line (Ctrl+G). | Exercise each shortcut. | P3 |
| FR-ENG-186 | The editor shall provide commenting commands Toggle Line Comment (Ctrl+Shift+C) and Toggle Stream Comment (Ctrl+Shift+X), and display toggles Whitespace (Ctrl+Shift+W) and EOL (Ctrl+Shift+L). | Exercise each. | P3 |
| FR-ENG-187 | The editor shall provide Intelli-sense: an autocompletion list (automatic and Ctrl+Space), call tips for parameters, and mouse-over information for symbols, drawing on model Classes and Code Miner libraries. | Type "obj." on a model Class instance, confirm member list; hover a method, confirm tip. | P3 |
| FR-ENG-188 | The editor toolbar shall provide: Open Corresponding File (Ctrl+Shift+O, header/implementation), Go to Matching Brace, Go to Line, cursor history, Find (Ctrl+F), Replace (Ctrl+R), Highlight Matching Words (Ctrl+3), comment toggles, whitespace and EOL toggles, Code Templates, Find in Project Browser, Search in Files, Search in Model, Go to Definition, Autocomplete List, Find Current Class and Find Member. | Exercise each toolbar function. | P3 |
| FR-ENG-189 | The editor context menu shall provide: Open in Grammar Editor, Auto Synchronize Tree, Search in Files (F12), Search Intelli-sense (Shift+F12), Set Debugger to Line, Display Variable, Create Use Case for Method, Breakpoint and recording marker submenus, Testpoints submenu, Copy Position Hyperlink and Copy Text Hyperlink. | Exercise each item. | P3 |
| FR-ENG-190 | Copy Position Hyperlink shall copy a link that, pasted into rich notes, opens the source file at that cursor position when clicked. | Copy, paste into element notes, click, confirm file opens at line. | P3 |
| FR-ENG-191 | Create Use Case for Method shall create a Use Case element linked to the selected method through a dialog that sets the Use Case name and target Package. | Create, confirm Use Case and link exist. | P4 |
| FR-ENG-192 | Find and Replace shall support Find Next, Replace, Replace All, Match Case, Match Whole Word, Search Up and regular expressions. | Run a regex replace of "m_(\w+)" to "\1". | P3 |
| FR-ENG-193 | Search in Files (F12, Ctrl+Shift+Alt+F) shall search text across files in a chosen directory with file type filters and subdirectory option, listing results that open at the matching line, and optionally run through the Code Miner service instead of a file scan. | Search for a symbol across a source tree, double-click result, confirm navigation. | P3 |
| FR-ENG-194 | Find File shall locate files by name pattern within configured paths and open the selected file. | Find "*.java", open one result. | P3 |
| FR-ENG-195 | The editor shall implement these key bindings: Ctrl+arrows word and paragraph moves; Alt+Shift+arrows rectangular selection; Ctrl+Home/End document start/end; Alt+Home/End absolute line start/end; Ctrl+Delete and Ctrl+Backspace word delete; Ctrl+Shift+Delete delete to line end; Ctrl+Shift+Backspace delete to line start; Alt+Backspace undo delete; Ctrl+Shift+I indent; Ctrl+Z/Y undo/redo; Ctrl+X/C/V clipboard; Ctrl+Insert copy; Ctrl+L cut line; Ctrl+T transpose line; Ctrl+Shift+T copy line; Ctrl+A select all; Ctrl+D duplicate; Ctrl+U lowercase; Ctrl+Shift+U uppercase; Ctrl+/ and Ctrl+\ word part moves. | Exercise each binding. | P3 |
| FR-ENG-196 | The editor shall support recording keystroke macros and assigning them to Ctrl+Alt+<n> key combinations in the Editor Language Properties "Macros" category. | Record a macro, assign Ctrl+Alt+1, replay it. | P3 |
| FR-ENG-197 | The Editor Language Properties dialog shall list (Dark Theme), (Light Theme), (Global) and each built-in language; language properties shall override global properties, shown in bold where defined at that level, with Save, Reset All and Reset Current Style. | Change global font, override for Java, confirm only Java differs; reset. | P3 |
| FR-ENG-198 | Editor Language Properties shall not offer property pages for MDG Technology defined languages. | Load MDG language, confirm it is absent from the dialog. | P3 |
| FR-ENG-199 | The editor shall show a compare view of two editor variants or file versions side by side. [unverified] | Compare a generated file with a modified copy, confirm differences highlighted. | P3 |
| FR-ENG-200 | While the debugger is paused, the editor shall show variable values on mouse-over in the code. | Pause at breakpoint, hover a local, confirm value tip. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.11 Behavioural code generation

Software code is generated from Activity, Interaction (Sequence) and StateMachine diagrams owned by a Class; hardware description code is generated from StateMachines. A graph optimiser analyses the behaviour and renders it through EASL code generation macros.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-201 | The system shall generate behavioural software code for C (with OO support), C++, C#, Java and VB.NET from Activities, Interactions and StateMachines owned by a Class. | Generate each behaviour type for each language using a reference model; compile the output. | P3 |
| FR-ENG-202 | The system shall generate VHDL, Verilog and SystemC code from StateMachines owned by a Class using the legacy StateMachine templates. | Generate a clocked StateMachine to each HDL, compile or analyse output with a standard HDL tool. | P3 |
| FR-ENG-203 | The system shall require behavioural constructs to be owned by a Class and shall report an error for behaviour not contained in a Class. | Generate a Package-level Activity, confirm error. | P3 |
| FR-ENG-204 | The system shall resolve references from behaviour to elements outside the current Package only through an Import connector from the current Package to the external Package, reporting unresolved references otherwise. | Remove the Import, generate, confirm unresolved reference error; restore, confirm success. | P3 |
| FR-ENG-205 | Activity code generation shall run a validation phase that analyses the diagram with a graph optimiser and renders it into code constructs. | Generate an invalid Activity (unmatched Decision), confirm validation message. | P3 |
| FR-ENG-206 | Activity code generation shall support CallOperation Actions (to operations of the same Class or of other Classes in the Package through a target) and CallBehavior Actions (to Activities in the same Class), with arguments matched to parameters. | Generate an Activity using both, confirm method calls with arguments. | P3 |
| FR-ENG-207 | The Arguments dialog of a Call Action shall provide a Synchronize button that creates arguments for each parameter of the called behaviour or operation. | Press Synchronize, confirm one argument per parameter. | P3 |
| FR-ENG-208 | Activity code generation shall support CreateObjectAction (result Pin as created object, Classifier as type) and DestroyObjectAction (target Pin as destroyed object). | Generate, confirm "new" and delete/dispose statements. | P3 |
| FR-ENG-209 | Activity code generation shall detect loops, including nested and multi-level nested loops, and emit loop statements. | Generate a nested loop Activity, confirm nested loop statements. | P3 |
| FR-ENG-210 | Activity code generation shall render Decision/Merge pairs (explicit or implied) as conditional statements, expecting a Merge for every Decision. | Generate an if/else Activity, confirm branches. | P3 |
| FR-ENG-211 | Interaction code generation shall map: a Message invoking an operation to a call; a Message with Lifecycle New to object creation; a Message with Lifecycle Delete to destruction; a loop Combined Fragment to a loop; an alt Combined Fragment to a conditional; and a call Message with "Assign To" set to an assignment of the return value to the target attribute. | Generate an Interaction using each construct, confirm code. | P3 |
| FR-ENG-212 | Interaction code generation shall require the Sequence diagram and its Messages and Fragments to be encapsulated in an Interaction element. | Generate without an Interaction, confirm error message. | P3 |
| FR-ENG-213 | Legacy StateMachine code generation shall produce: enumeration StateType (one literal per State), TransitionType (one per transition with an effect, named Source_to_Target), CommandType (Do, Entry, Exit); attributes currState and nextState and related bookkeeping; and operations for each State's behaviours and a StateMachine dispatch. | Generate a 3-State machine in Java with the legacy templates, confirm the listed enums, attributes and operations. | P3 |
| FR-ENG-214 | HDL StateMachine generation shall treat a Change Trigger as asynchronous when it triggers a transition from the active SubMachine State to a State that has a self transition triggered by the same Trigger. | Model a reset pattern, generate VHDL, confirm asynchronous reset in process sensitivity list. | P3 |
| FR-ENG-215 | HDL StateMachine generation shall treat a Time Trigger that triggers transitions into the active SubMachine State as the clock, with specification rising_edge or falling_edge for VHDL, posedge or negedge for Verilog, and positive or negative for SystemC. | Generate each HDL with each edge, confirm clock edge syntax. | P3 |
| FR-ENG-216 | HDL StateMachine generation shall map Triggers to component Ports through Dependency connectors from Port to Trigger. | Generate, confirm Port signal used in condition. | P3 |
| FR-ENG-217 | HDL StateMachine generation shall support exactly one clock Trigger per component and report an error when more than one is modelled. | Model two clock triggers, confirm error. | P3 |
| FR-ENG-218 | The legacy StateMachine templates shall remain available and selectable through "Use the new StateMachine Template" = False. | Set False, generate, confirm legacy output shape. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.12 Executable StateMachine code generation

An Executable StateMachine Artifact combines one or more Classes with StateMachines as Parts and is the unit of code generation, build and simulated execution. The simulation run-time and its windows are specified in the simulation chapter; this section covers code generation and build.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-219 | The system shall provide an Executable StateMachine Artifact element on the Simulation toolbox page into which Classes owning StateMachines are dropped as Parts (Properties). | Drag Artifact, drop two Classes as Property, confirm two Parts. | P3 |
| FR-ENG-220 | The Artifact shall carry a code Language property (Java, C, C++ ANSI, C# or JavaScript) that must match the Parts' Classes. | Set mismatched language, generate, confirm validation error. | P3 |
| FR-ENG-221 | The system shall allow the same Class to be dropped several times as separate Parts to model parallel instances. | Drop Class twice, generate, confirm two instances in code. | P3 |
| FR-ENG-222 | The Executable StateMachine Code Generation dialog shall provide a Project output directory; all existing files in that directory shall be deleted before generation after the user is warned. | Generate into a folder with an extra file, confirm warning and deletion. | P3 |
| FR-ENG-223 | The dialog shall provide Target System "Local" (Windows) or "Remote" (Linux), changing the generated support scripts. | Generate for each, confirm differing build scripts. | P3 |
| FR-ENG-224 | The dialog shall provide a compiler installation directory per language mapped to a local path variable (JAVA_HOME for Java, VC_HOME for C/C++, CS_HOME for C#). | Set JAVA_HOME, build, confirm javac from that path used. | P3 |
| FR-ENG-225 | Generation shall validate the StateMachines against UML constraints and list errors on an "Executable StateMachine Output" tab where double-clicking an error selects the faulty model element. | Introduce a transition without target, generate, double-click error, confirm selection. | P3 |
| FR-ENG-226 | The system shall provide separate Generate, Build and Run commands for the Artifact and a combined "Generate, build and run" command. | Run combined command, confirm all three phases execute in order. | P3 |
| FR-ENG-227 | Build output shall be shown on a "Build" tab of the system output window, with compiler errors navigable to source lines. | Introduce compile error in an effect, build, double-click error, confirm navigation. | P3 |
| FR-ENG-228 | The code templates for executable StateMachines shall be available in the Code Template Editor under language "STM_C++_Structured" (and corresponding entries for the other languages), including StmContextStateMachineEnum, StmStateMachineEnum, StmContextStateEnum, StmAllStateEnum, StmContextTransitionEnum, StmTransitionEnum, StmContextEntryEnum, StmAllEntryEnum, the StringToEnum, EnumToString and NameToGuid templates. | Open the template editor, select the language, confirm templates listed and editable. | P3 |
| FR-ENG-229 | The system shall provide the code generation macros %SEND_EVENT("event", "Part")% (send an event to one Part) and %BROADCAST_EVENT("event")% (send to all Parts) for use in behaviour code. | Use both in effects, run, confirm the receiving Parts transition. | P3 |
| FR-ENG-230 | The system shall provide the event macro EVENT_PARAMETER to read parameters of the current triggering event in generated behaviour code. [unverified] | Use EVENT_PARAMETER in an effect, fire an event with a parameter, confirm the value is used. | P3 |
| FR-ENG-231 | Generated executable StateMachine code shall support entering States, fork and join, deferred events, entry and exit points (connection point references) and history pseudostates. | Generate and run the reference examples for each construct, compare trace with expected. | P3 |
| FR-ENG-232 | The system shall support generating executable StateMachine code in JavaScript for simulation in an HTML page. | Generate JavaScript, open the produced HTML in a browser, confirm state changes are shown. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf

## 8.13 Code Template Framework: templates and editor

The Code Template Framework (CTF) is the template language and template set that drives forward code generation, behavioural code generation and (as transformation templates) model transformation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-233 | The system shall provide a Code Template Editor (Ctrl+Shift+P) with a Language selector, a Templates list showing a Modified indicator, a template text editor, a Stereotype Overrides list, and buttons Add New Custom Template, Add New Stereotyped Override, Get Default Template, Save, Delete and New Language. | Open editor, exercise each button. | P3 |
| FR-ENG-234 | The system shall ship base templates for every built-in language: Attribute, Attribute Declaration, Attribute Notes, Class, Class Base, Class Body, Class Declaration, Class Interface, Class Notes, File, Import Section, Linked Attribute, Linked Attribute Notes, Linked Attribute Declaration, Linked Class Base, Linked Class Interface, Namespace, Namespace Body, Namespace Declaration, Operation, Operation Body, Operation Declaration, Operation Notes and Parameter. | For each language, confirm every listed template exists. | P3 |
| FR-ENG-235 | For languages with separate interface and implementation sections (for example C++ and Delphi) the system shall also ship Class Impl, Class Body Impl, File Impl, File Notes Impl, Import Section Impl, Operation Impl, Operation Body Impl, Operation Declaration Impl and Operation Notes Impl. | Confirm for C++ and Delphi. | P3 |
| FR-ENG-236 | The system shall select a template specialised for the element's stereotype (Class stereotype, feature stereotype, or both) when one exists, and otherwise the language base template. | Add Operation Body override for stereotype "property", generate a property operation and a normal operation; confirm different bodies. | P3 |
| FR-ENG-237 | Get Default Template shall restore the built-in content of the current template, and Delete shall remove a custom template or stereotype override or revert a modified base template; built-in templates shall not be deletable. | Modify, delete, confirm reverted; attempt delete of built-in, confirm refusal. | P3 |
| FR-ENG-238 | The template editor shall use the common code editor features (syntax highlighting of macros, find/replace, Intelli-sense of macro names). | Type "%class", confirm autocompletion of class macros. | P3 |
| FR-ENG-239 | The system shall export modified code generation and transformation templates as reference data to an .xml file, listing only templates that differ from built-ins or are custom, with multi-select. | Modify two templates, export, confirm both in file and no unmodified ones. | P3 |
| FR-ENG-240 | The system shall import code generation and transformation templates from such an .xml file into another model. | Import into fresh model, confirm Modified flags and content. | P3 |
| FR-ENG-241 | The system shall store templates in the model so that all users of a shared model generate with the same templates. | User A edits template, user B generates, confirm B's output reflects edit. | P3 |
| FR-ENG-242 | The system shall allow templates to be supplied by an MDG Technology, with model templates taking precedence over technology templates of the same name. [unverified] | Load a technology with a custom ClassBody, then override in model, confirm model version used. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.14 Code Template Framework: syntax, variables and substitution macros

Templates combine literal text, variables and macros delimited by percent signs.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-243 | Template text outside macros and variable definitions shall be emitted literally. | Template "// header" emits "// header". | P3 |
| FR-ENG-244 | The template language shall support variables defined at line start as $name = value or $name += value, where value is a macro result, a double-quoted literal, another variable, or several terms joined with "+". | Evaluate test template with each form, compare output. | P3 |
| FR-ENG-245 | Variables shall have template-wide scope, shall not be visible to other templates, need no declaration, and shall evaluate to an empty string when referenced before definition. | Reference undefined $x, confirm empty output; confirm called template cannot see caller variable. | P3 |
| FR-ENG-246 | Variable references shall be usable as function macro arguments, as terms of other variable definitions, in conditions and as direct output. | Test each usage. | P3 |
| FR-ENG-247 | The template language shall support template substitution macros %TemplateName% (Pascal case) that execute the named template in the current scope: Attribute, AttributeDeclaration, AttributeDeclarationImpl, AttributeNotes, Class, ClassBase, ClassBody, ClassBodyImpl, ClassDeclaration, ClassDeclarationImpl, ClassImpl, ClassInherits, ClassInterface, ClassNotes, ClassParameter, File, FileImpl, ImportSection, ImportSectionImpl, InnerClass, InnerClassImpl, LinkedAttribute, LinkedAttributeDeclaration, LinkedAttributeNotes, LinkedClassBase, LinkedClassInterface, Namespace, NamespaceBody, NamespaceDeclaration, NamespaceImpl, Operation, OperationBody, OperationBodyImpl, OperationDeclaration, OperationDeclarationImpl, OperationImpl, OperationNotes and Parameter. | Call each macro from a test template, confirm the named template ran. | P3 |
| FR-ENG-248 | The template language shall provide attribute field substitution macros (for example attName, attAlias, attType, attQualType, attScope, attStatic, attConst, attCollection, attContainerType, attContainment, attDerived, attGUID, attInitial, attIsEnumLiteral, attIsID, attLength, attLowerBound, attUpperBound, attNotes, attOrderedMultiplicity, attProperty, attStereotype, attVolatile, attAllowDuplicates, attClassifierGUID). | Print each macro for a reference attribute, compare with model values. | P3 |
| FR-ENG-249 | The template language shall provide Class field substitution macros (for example className, classAlias, classAbstract, classArguments, classAuthor, classBaseName, classBaseScope, classBaseVirtual, classComplexity, classCreated, classModified, classGUID, classHasConstructor, classHasCopyConstructor, classHasDestructor, classHasParent, classImports, classIsActive, classIsLeaf, classIsRoot, classIsSpecification, classKeywords, classLanguage, classMacros, classMultiplicity, className, classNotes, classPackagePath, classPhase, classScope, classStatus, classStereotype, classVersion). | Print each for a reference Class. | P3 |
| FR-ENG-250 | The template language shall provide code generation option field substitution macros (genOpt...) exposing every model and user option of section 8.6 and 8.7. | Print each genOpt macro, compare with options. | P3 |
| FR-ENG-251 | The template language shall provide connector field substitution macros for the connector and for each end (connectorName, connectorType, connectorAlias, connectorDirection, connectorEffect, connectorGuard, connectorTrigger, connectorWeight, connectorGUID, connectorNotes, connectorStereotype, connectorIsAssociationClass, connectorAssociationClass, and connectorSource... and connectorDest... variants for Access, Aggregation, Alias, AllowDuplicates, Changeable, Constraint, Containment, Derived, DerivedUnion, Elem, ElemType, Feature, FeatureType, MemberType, Multiplicity, Navigability, Notes, Ordered, Owned, Qualifier, Role, Scope and Stereotype). | Print each for a reference connector. | P3 |
| FR-ENG-252 | The template language shall provide constraint (constraintName, constraintNotes, constraintStatus, constraintType, constraintWeight), effort (effortName, effortNotes, effortTime, effortType), metric (metricName, metricNotes, metricType, metricWeight), problem (problemName, problemNotes, problemPriority, problemStatus, problemRaisedBy, problemRaisedDate, problemCompletedBy, problemCompletedDate, problemHistory, problemVersion), requirement (requirementName, requirementNotes, requirementPriority, requirementStatus, requirementType, requirementDifficulty, requirementLastUpdated), resource (resourceName, resourceRole, resourceNotes, resourceStartDate, resourceEndDate, resourceAllocatedTime, resourceExpectedTime, resourceExpendedTime, resourcePercentCompleted, resourceHistory), risk (riskName, riskNotes, riskType, riskWeight), scenario (scenarioName, scenarioNotes, scenarioType, scenarioGUID) and test (testName, testNotes, testType, testClass, testStatus, testInput, testAcceptanceCriteria, testResults, testRunBy, testCheckedBy, testDateRun) field substitution macros. | Print each group for a reference Class with one item of each kind. | P3 |
| FR-ENG-253 | The template language shall provide file field substitution macros (fileName, fileNameImpl, filePath, filePathImpl, fileExtension, fileHeaders, fileImports, fileNotes, fileDate) and file import field substitution macros (importClassName, importFileName, importFilePath, importInFile, importPackagePath, importFromAggregation, importFromAssociation, importFromAtt, importFromDependency, importFromGeneralization, importFromMeth, importFromParam, importFromPropertyType, importFromRealization, importFromTemplateBinding). | Print each in a File template. | P3 |
| FR-ENG-254 | The template language shall provide link (linked attribute) field substitution macros (linkAttName, linkAttAccess, linkAttAggregation, linkAttCollectionClass, linkAttContainment, linkAttNotes, linkAttOwnedByAssociation, linkAttOwnedByClass, linkAttQualName, linkAttRole, linkAttRoleAlias, linkAttStereotype, linkAttTargetScope, linkCard, linkGUID, linkIsAssociationClass, linkIsBound, linkParamSubs, linkParentName, linkStereotype, linkVirtualInheritance) and linked file macros (linkedFileLastWrite, linkedFileNotes, linkedFilePath, linkedFileSize, linkedFileType). | Print each for a reference Association. | P3 |
| FR-ENG-255 | The template language shall provide operation field substitution macros (opName, opAlias, opAbstract, opBehavior, opCode, opConcurrency, opConst, opGUID, opHasSelfRefParam, opImplMacros, opIsQuery, opMacros, opNotes, opPure, opReturnArray, opReturnClassifierGUID, opReturnQualType, opReturnType, opScope, opStatic, opStereotype, opSynchronized, opTag) and parameter macros (paramName, paramType, paramQualType, paramKind, paramDefault, paramFixed, paramGUID, paramIsEnum, paramNotes, paramClassifierGUID, paramTag). | Print each for a reference operation with parameters. | P3 |
| FR-ENG-256 | The template language shall provide Package field substitution macros (packageName, packageAlias, packageAbstract, packageAuthor, packageComplexity, packageGUID, packageKeywords, packageLanguage, packagePath, packagePhase, packageScope, packageStatus, packageStereotype, packageVersion). | Print each for a reference Package. | P3 |
| FR-ENG-257 | The template language shall provide Tagged Value substitution macros of the forms %classTag:"name"%, %attTag:"name"%, %opTag:"name"%, %paramTag:"name"%, %connectorTag:"name"%, %connectorSourceTag:"name"%, %connectorDestTag:"name"%, %linkAttTag:"name"%, %packageTag:"name"% and the Template Parameter substitution macros (for example parameterSubstitutionActual, parameterSubstitutionFormal). | Read tags of each owner kind, confirm values. | P3 |
| FR-ENG-258 | Boolean field macros shall return "T" when true and an empty string when false. | Print attStatic for static and non-static attributes. | P3 |
| FR-ENG-259 | Each field macro shall return the value of the element currently in scope of the executing template (for example attName inside an Attribute template). | Call Attribute template via list, confirm per-attribute values. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.15 Code Template Framework: function macros

Function macros manipulate strings and model data. All parameters are strings.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-260 | The template language shall provide CONVERT_SCOPE(umlScope) returning the language keyword for a UML scope (for example PHP Package maps to "public"). | Evaluate for each scope in Java, C++, PHP, VB. | P3 |
| FR-ENG-261 | The template language shall provide COLLECTION_CLASS(language) returning the applicable collection class for the current linked attribute. | Evaluate on ordered, qualified and plain Associations. | P3 |
| FR-ENG-262 | The template language shall provide comment formatting macros CSTYLE_COMMENT(wrap), DELPHI_COMMENT(wrap), JAVADOC_COMMENT(wrap), VB_COMMENT(wrap) and XML_COMMENT(wrap), each converting the notes in scope into that comment style wrapped at the given width. | Evaluate each on a 200-character note with wrap 40. | P3 |
| FR-ENG-263 | The template language shall provide DELPHI_PROPERTIES(scope, separator, indent) emitting Delphi property declarations of the Class. | Evaluate on a Class with Delphi properties. | P3 |
| FR-ENG-264 | The template language shall provide EXEC_ADD_IN(addinName, functionName, args...) calling a function of a registered add-in and inserting its return string. | Register a stub add-in, call it, confirm returned text inserted. | P4 |
| FR-ENG-265 | The template language shall provide FIND(src, sub) (zero-based index or -1), LEFT(src, count), RIGHT(src, count), MID(src, start) and MID(src, start, count), LENGTH(src), REPLACE(string, old, new), TO_LOWER, TO_UPPER, TRIM(string[, chars]), TRIM_LEFT and TRIM_RIGHT. | Unit test each macro against expected outputs including edge cases. | P3 |
| FR-ENG-266 | The template language shall provide MATH_ADD(x,y), MATH_SUB(x,y) and MATH_MULT(x,y) on decimal strings. | Evaluate MATH_ADD("2","3") = "5" and similar. | P3 |
| FR-ENG-267 | The template language shall provide GET_ALIGNMENT() returning the column position of the current output so following lines can align. | Evaluate after text of known width. | P3 |
| FR-ENG-268 | The template language shall provide PI(...) as a function macro that sets the processing instruction for following lines and optionally a different separator before the next line (for example PI("I", "\n", "N", " ")). | Evaluate example, confirm separators. | P3 |
| FR-ENG-269 | The template language shall provide PROCESS_END_OBJECT(templateName) to flush output of an object before continuing. [unverified] | Evaluate in a C++ Class template generating trailing constructs. | P3 |
| FR-ENG-270 | The template language shall provide REMOVE_DUPLICATES(source, separator) removing repeated items from a separated list. | Evaluate "a;b;a" with ";" gives "a;b". | P3 |
| FR-ENG-271 | The template language shall provide RESOLVE_OP_NAME() resolving operation name clashes from multiple inherited interfaces, and RESOLVE_QUALIFIED_TYPE() / RESOLVE_QUALIFIED_TYPE(separator) / RESOLVE_QUALIFIED_TYPE(separator, default) returning the namespace-qualified type in scope. | Evaluate on Classes in nested namespaces with "::" and "." separators. | P3 |
| FR-ENG-272 | The template language shall provide WRAP_COMMENT(comment, wrap, indent, startString) and WRAP_LINES(text, wrap, startString[, endString]). | Evaluate with known inputs. | P3 |
| FR-ENG-273 | Function macros shall be callable with variables and macro results as arguments, and their result assignable to variables. | $x = %TO_UPPER(className)%, output $x. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.16 Code Template Framework: control macros and EASL macros

Control macros iterate, branch, format and set synchronisation hints. EASL macros render behaviour models.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-274 | The template language shall provide the list macro %list="Template" @separator="..." @indent="..." (conditions)% which executes the named template for each object of that kind in scope, inserting the separator between items (not after the last) and indenting each output line. | Generate a Class with 3 attributes using "\n" separator and two-space indent, confirm output. | P3 |
| FR-ENG-275 | The list macro shall accept template names Attribute, AttributeImpl, Class, ClassBase, ClassImpl, ClassInitializer, ClassInterface, Constraint, Effort, InnerClass, InnerClassImpl, LinkedFile, Metric, Namespace, Operation, OperationImpl, Parameter, Problem, Requirement, Resource, Risk, Scenario, Test and custom template names. | Exercise each name. | P3 |
| FR-ENG-276 | The list macro shall accept an optional condition with the same syntax as if conditions, filtering iterated objects. | %list="Attribute" @separator="\n" attStatic=="T"% lists only static attributes. | P3 |
| FR-ENG-277 | Listing Attribute shall also execute LinkedAttribute for Association-derived attributes; listing ClassBase shall also execute LinkedClassBase; listing ClassInterface shall also execute LinkedClassInterface; listing InnerClass or InnerClassImpl shall run the Class or ClassImpl templates on inner Classes. | Confirm each special case in output. | P3 |
| FR-ENG-278 | The template language shall provide branching macros %if%, %elseIf%, %else%, %endIf% and %endTemplate% (immediately return from the template). | Test nested branches and endTemplate. | P3 |
| FR-ENG-279 | Conditions shall support operators ==, !=, <, >, <=, >= (numeric comparisons on decimal strings), terms that are double-quoted literals, substitution macros without percent signs or variable references, and "and"/"or" with equal precedence evaluated left to right. | Evaluate a truth table of combinations. | P3 |
| FR-ENG-280 | String comparisons in conditions shall be case sensitive. | "a" == "A" is false. | P3 |
| FR-ENG-281 | The template language shall provide the PI macro %PI="value"% with values "\n" (default), " ", "\t" and "", where blank lines have no effect, lines whose macros produce empty results produce no separator, and no separator follows the last item. | Generate VB attribute declaration with PI=" " and confirm single-line output. | P3 |
| FR-ENG-282 | The template language shall provide synchronisation macros synchNewClassNotesSpace, synchNewAttributeNotesSpace, synchNewOperationNotesSpace and synchNewOperationBodySpace (default "\n") and synchNamespaceBodyIndent (default "\t"), set in File templates with %name="value"%. | Set each, forward synchronise new items, confirm spacing. | P3 |
| FR-ENG-283 | Template calls shall be allowed from within templates (Call Templates From Templates), including custom templates by name, with the called template evaluated in the current scope. | Custom template "Header" called from File template, confirm output. | P3 |
| FR-ENG-284 | The template language shall provide the EASL (Enterprise Architect Simulation Library) code generation macros used by behavioural templates to read the behaviour model rendered by the graph optimiser, namely EASL_INIT (initialise the behaviour context), EASL_GET (read a property or collection of a behavioural object) and EASL_END (release the context). | Write a template using each macro on a reference Activity, confirm output. | P3 |
| FR-ENG-285 | The EASL macros shall expose collections and properties for the behavioural object kinds Action (including Arguments and SubActions), Behavior, Classifier, Construct, Node, State and StateMachine. | Read each collection on reference models through EASL_GET, compare with the model. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.17 Custom templates, stereotype overrides and new languages

Users extend code generation with their own templates and complete new languages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-286 | The system shall allow creating a custom template by choosing a base template type (for example Class, Attribute, Operation) and a name; the custom template shall be callable by name and usable in %list%. | Create "Operation__Logging" custom template, call via list. | P3 |
| FR-ENG-287 | The system shall allow customising base templates per language and per stereotype; the customised version shall be flagged Modified. | Modify Java ClassNotes, confirm Modified = Yes. | P3 |
| FR-ENG-288 | The system shall allow adding a stereotype override for a base template keyed by Class stereotype, feature stereotype, or both. | Add override for Class stereotype "entity" and feature stereotype "id", confirm selection logic. | P3 |
| FR-ENG-289 | The system shall allow overriding default templates of a built-in language completely, so that generation for that language uses only the user templates. | Replace all Java templates, confirm output has no built-in content. | P3 |
| FR-ENG-290 | The system shall support creating a new programming language: add datatypes, create templates in the Code Template Editor, optionally define source code options and a grammar, and package them in an MDG Technology. | Create language "Mini", generate a Class, import a file using its grammar, deploy via MDG Technology. | P3 |
| FR-ENG-291 | Code options for a custom language shall become available to models only through an MDG Technology. | Define options outside MDG, confirm unavailable; package in MDG, confirm available. | P3 |
| FR-ENG-292 | The Code Template Editor shall support authoring templates for MDG Technology development and exporting them into the technology file. | Export language templates into an MDG Technology and load in a new model. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.18 Grammar Framework

Grammars written in an nBNF dialect convert text to an Abstract Syntax Tree (AST) that the system maps to model elements, enabling import and synchronisation of custom languages.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-293 | The system shall parse grammars with line comments (//) and block comments (/* */). | Grammar with both comment types parses. | P3 |
| FR-ENG-294 | The grammar language shall support instructions at the top of the file: caseSensitive() or caseInsensitive() (token matching mode), delimiters(DelimiterRule), lex(TokenRule), parse(RootRule) and parse(RootRule, SkipRule) where the optional skip rule typically handles comments. | Grammar using each instruction parses a sample. | P3 |
| FR-ENG-295 | The grammar language shall support named rules of the form "<rule> ::= definition1 \| definition2 ;" (alternatives separated by the vertical bar character) where a rule succeeds if any complete definition succeeds. | Test rule with three alternatives. | P3 |
| FR-ENG-296 | The grammar language shall support inline rules (parentheses), optional rules [ ], repeating rules (+, one or more) and optional repeating rules (*, zero or more). | Test each construct. | P3 |
| FR-ENG-297 | The grammar language shall support terms: quoted strings, Unicode characters (U+0x hexadecimal, lexer only), ranges ("a".."z", lexer only), rule references <rule> and command calls. | Test each term type. | P3 |
| FR-ENG-298 | The grammar language shall support commands attribute(Name, Value), attributeEx(Name[, Value]), except(Target, Exception), fail(), keywords(), mapLeft(Target, Common), mapRight(Common, Target), node(Name, Target), preProcess(Target), skip(Target[, Escape]), skipBalanced(Origin, Target[, Escape]), skipEOF(), token(Target) and warning(). | Unit test each command on a sample input against an expected AST. | P3 |
| FR-ENG-299 | The code engineering mapper shall recognise the AST nodes FILE, PACKAGE, CLASS/INTERFACE (declaration and BODY), SCOPE, METHOD (DECLARATION and body), ATTRIBUTE, FIELD, PROPERTY, PARAMETER, TYPE, TAG, PARENT, NAME, DESCRIPTION, COMMENT, IMPORT, OPEN_POSITION, INSERT_POSITION and SUPPRESS, and node attributes such as NAME, SCOPE, ABSTRACT, VERSION, STEREOTYPE, ISLEAF, MULTIPLICITY, LANGUAGE, NOTE, ALIAS, MACRO, STATIC, CONST/CONSTANT, PURE, ISQUERY, ARRAY, SYNCHRONIZED, CSHARPIMPLEMENTS, BEHAVIOR and SHOWBEHAVIOR, ignoring all other nodes. | Import a custom-language file whose grammar emits each node, confirm model mapping. | P3 |
| FR-ENG-300 | INSERT_POSITION and OPEN_POSITION nodes shall determine where forward synchronisation inserts new Classes, Packages and members; when absent, new items shall be inserted after the last existing item of the same kind. | Synchronise new member with and without INSERT_POSITION, compare insert location. | P3 |
| FR-ENG-301 | When importing with "package per namespace", PACKAGE nodes shall create Packages directly under the import root. | Import with that option, confirm Packages. | P3 |
| FR-ENG-302 | The system shall provide a Grammar Editor to open, edit, validate and save grammar (.nbnf) files with syntax highlighting. | Open sample grammar, introduce an error, validate, confirm error message with line. | P3 |
| FR-ENG-303 | The Grammar Editor shall provide a Parser that runs the grammar on a chosen source file and displays the resulting AST as a tree with node attributes. | Parse sample, inspect AST tree. | P3 |
| FR-ENG-304 | The Grammar Editor shall provide a Profiler that parses a source file and reports the time and invocation count spent in each rule. | Profile sample, confirm per-rule statistics. | P3 |
| FR-ENG-305 | The system shall provide a Macro Editor for the macro list grammar used to skip preprocessor macros during parsing (for example "FUNC_INFO" "(" skipBalanced("(", ")") ")"). | Add a macro rule, re-parse failing C++ file, confirm error resolved. | P3 |
| FR-ENG-306 | The system shall install example grammars (at least one example language grammar with a sample source file, plus two grammars illustrating specific techniques) with the product. | Locate examples in the installation, parse them successfully. | P3 |
| FR-ENG-307 | A grammar packaged in an MDG Technology shall enable reverse engineering and synchronisation for its language through the standard import commands. | Load technology, import a file, synchronise a change. | P3 |
| FR-ENG-308 | The code editor context menu shall provide "Open in Grammar Editor" for the current file's language grammar. | Invoke on a source file, confirm Grammar Editor opens with grammar and file. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf

## 8.19 Code Miner, Code Analyzer and mFQL

The Code Miner parses source trees with grammars and stores the ASTs in read-optimised databases (.cdb). The Code Analyzer runs mFQL queries over them; Intelli-sense and code search also use them.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-309 | The system shall create a Code Miner database (.cdb) from a source code repository through a Create Code Miner Database dialog with fields Use Directory or Use Directory List, Process Subdirectories, Source, Database (output path), Language, File Extensions, Macro List, Grammar File, an output log window, Compile/Stop and Add. | Build a database from a 1000-file Java tree, confirm file count and error count in log. | P3 |
| FR-ENG-310 | The Language field shall offer C++, C#, Java, XML, MDGTechnology and Custom; Custom shall require a Grammar File in nBNF. | Build one database per language including a custom grammar. | P3 |
| FR-ENG-311 | For C++ the dialog shall show the Macro List field defaulting to the installed macro list file, which the user may extend. | Add macro rule, rebuild, confirm errors reduced. | P3 |
| FR-ENG-312 | A Directory List file (.ssdirlist) shall list one directory per line, with a leading "!" meaning process recursively and a leading "#" meaning a comment line. | Build from a list using all three line kinds, confirm included directories. | P3 |
| FR-ENG-313 | The system shall support incremental update of an existing Code Miner database, re-parsing only changed files, prefilled with the last build's inputs. | Change one file, update, confirm only one file reparsed and query reflects change. | P3 |
| FR-ENG-314 | The system shall manage Code Miner Libraries (collections of databases) on the Analyzer Script "Code Miner > Libraries" page with New/Create, Add existing, Update selected and Remove selected, displaying each database's grammar, code base path and recursion flag. | Add two databases, update one, remove one. | P3 |
| FR-ENG-315 | The system shall provide a Code Analyzer window with a menu offering Recent, Browse for Database, Connect to Service, Default to Analyzer, Create Database, Update Database, Close/Disconnect, Open Query File, Save Query File and Run Query (F6). | Exercise each command. | P3 |
| FR-ENG-316 | Connecting to a service shall list all databases hosted by the service; selecting none shall run queries across all of them. | Connect to a service hosting 3 databases, run query without selection, confirm combined results. | P3 |
| FR-ENG-317 | The Code Analyzer shall show query results as a list of AST nodes; selecting a node shall show its source on a Source tab and its details (attributes) in a details panel, and selecting a detail shall narrow the source highlight. | Run node("CLASS"), select a result, confirm source and details. | P3 |
| FR-ENG-318 | The system shall implement the mFQL set-based query language with set extraction functions (for example node, type, item, this, find, filter, with/has/having, like, contains, getByNode, match), set traversal functions (ancestor, prune, graph) and set joining functions (and, andat, union, except/exclude, differ, unique, omit). | Run a reference suite of queries, compare result sets with expected. | P3 |
| FR-ENG-319 | andat(rule, left, right) shall keep members of the left set whose ancestor matching rule is in the right set (for example classes having an operation named GetOption). | Run the example on a reference code base and confirm results. | P3 |
| FR-ENG-320 | The system shall support mFQL query files grouping named, parameterised queries as "namespace { query:name($p1, $p2) { expression } }", named in the Analyzer Script so the queries appear in the Code Miner search control. | Load a query file, run a parameterised query from the search control. | P3 |
| FR-ENG-321 | Query parameters shall be taken from selected editor text, the model context or the search field. | Select a symbol in the editor, run a query, confirm the parameter is the selection. | P3 |
| FR-ENG-322 | The system shall ship a default query file ("Sparx Queries" equivalent) with useful queries (for example find declaration, find references, find callers). [unverified] | Run each shipped query on a sample code base. | P3 |
| FR-ENG-323 | The system shall provide a Sparx Intel Service equivalent: a standalone Code Miner service program (runnable from a terminal or as a Windows service) hosting Code Miner databases for multiple clients, configured by a configuration file listing services with name, port, databases, logging, timeout, query result limit and status (ON/OFF). | Configure two services, start, connect two clients, run queries. | P5 |
| FR-ENG-324 | The Code Miner service shall support automatic database update jobs that rebuild databases when sources change on a schedule. [unverified] | Change source, wait for scheduled update, confirm query reflects change. | P5 |
| FR-ENG-325 | The Analyzer Script "Code Miner > Service" page shall choose between using a local library ("Use Library") and a remote service (host and port), and clients shall use it for Intelli-sense, search and the Code Analyzer. | Switch to service mode, confirm Intelli-sense still resolves symbols. | P3 |
| FR-ENG-326 | The system shall show the active Analyzer Script and query parameters on the Code Miner page of the search tool. | Run a search, confirm the footer shows script and parameters. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.20 Application patterns and code patterns

Application patterns create starter models with code and build scripts; design patterns insert reusable structures.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-327 | The system shall provide Application Patterns (Model + Code) that create a model Package, source code files and Analyzer Scripts for starter applications in at least Java, Microsoft .NET (C#), Microsoft C++ and PHP. [unverified] | Create each pattern into an empty folder, build with the generated script. | P3 |
| FR-ENG-328 | The system shall provide Visual Execution Analyzer sample patterns for Java, Microsoft .NET, Microsoft C++ and PHP on Apache, including model, code and build scripts. | Import each sample, build and debug it. | P3 |
| FR-ENG-329 | The system shall provide the 23 Gang of Four design patterns as insertable model patterns (Creational, Structural and Behavioral groups). | Insert each pattern, confirm Classes and connectors created. | P3 |
| FR-ENG-330 | The system shall provide ICONIX process patterns for robustness analysis to code. [unverified] | Insert ICONIX pattern, confirm structure. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.21 Model Driven Architecture transformations: execution

A transformation converts Platform Independent Model (PIM) elements into Platform Specific Model (PSM) elements according to transformation templates, recording transformation dependencies for repeatable forward synchronisation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-331 | The system shall transform selected diagram elements (Ctrl+H) or a selected Package (Ctrl+Shift+H) through a Model Transformation dialog. | Invoke both shortcuts, confirm dialog contents. | P3 |
| FR-ENG-332 | The Model Transformation dialog shall list Elements with click, Ctrl+click and Shift+click selection and All and None buttons, all selected initially. | Deselect one element, transform, confirm it is skipped. | P3 |
| FR-ENG-333 | The dialog shall offer "Include child packages" when a Package is transformed. | Toggle and confirm nested elements listed. | P3 |
| FR-ENG-334 | The dialog shall list available transformations with a checkbox and a target Package per transformation; checking one shall prompt for the target Package; transformations previously performed from the selected elements shall be pre-checked. | Transform to Java once, reopen dialog, confirm Java pre-checked with previous target. | P3 |
| FR-ENG-335 | The dialog shall offer "Generate Code on result", which generates code for transformed Classes in code languages, prompting once for a file name and reusing it afterwards. | Transform with option, confirm code files produced; repeat, confirm no prompt. | P3 |
| FR-ENG-336 | The dialog shall offer "Perform Transformations on result" which automatically executes transformations previously performed on the target Classes (chaining). | Chain PIM to Java to JUnit, rerun the first, confirm JUnit model updated. | P3 |
| FR-ENG-337 | The dialog shall offer Intermediary File path, "Write Always" and "Write Now" (write the intermediary file without transforming), plus Do Transform and Close. | Write Now, confirm file written and model unchanged. | P3 |
| FR-ENG-338 | Each transformation shall create Transformation Dependencies binding each PSM element to its PIM source. | Inspect traceability of a PSM Class, confirm link to PIM Class. | P3 |
| FR-ENG-339 | Re-running a transformation shall update existing PSM elements found through Transformation Dependencies or cross references, adding and removing generated features, and shall not delete or overwrite features that were not created by the transformation. | Add manual method to PSM, add PIM attribute, re-transform; confirm manual method kept and new attribute added. | P3 |
| FR-ENG-340 | The Traceability window shall show Transformation Dependencies so that the impact of a PIM change on each PSM can be inspected. | Select PIM Class, open traceability, confirm PSM elements listed. | P3 |
| FR-ENG-341 | The system shall require the "Transform Package" permission when security is enabled. | User without permission is refused. | P5 |
| FR-ENG-342 | The Sequence/Communication transformations shall require the source diagram to be open and selected and shall map every element and Message one to one. | Transform an open Sequence diagram, compare counts. | P3 |
| FR-ENG-343 | The system shall report transformation errors with the intermediary-file line number of the first offending line. | Introduce a misspelt object type in a template, transform, confirm message with line. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-transformation.pdf

## 8.22 Built-in transformations

The built-in transformations are delivered as editable template sets.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-344 | The system shall provide a C# transformation converting PIM elements into C# Classes with properties according to the C# property options. | Transform a reference PIM, compare with expected PSM. | P3 |
| FR-ENG-345 | The system shall provide a C++ transformation converting PIM elements into C++ Classes, making public attributes private with getters and setters per the C++ options, and converting Interface operations into pure virtual methods of an equivalent Class. | Transform reference PIM, check each rule. | P3 |
| FR-ENG-346 | The system shall provide a Java transformation converting PIM elements into Java Classes, making public attributes private with getters and setters per the Java options. | Transform, check. | P3 |
| FR-ENG-347 | The system shall provide a PHP transformation with the same encapsulation behaviour per the PHP options. | Transform, check. | P3 |
| FR-ENG-348 | The system shall provide a VB.Net transformation converting PIM elements into VB.Net Classes. | Transform, check. | P3 |
| FR-ENG-349 | The system shall provide a DDL transformation converting a logical model into a physical data model for the model's default DBMS: Classes to Tables, attributes to columns, identifying attributes to Primary Keys, Associations to Foreign Keys with matching columns, many-to-many Associations to join Tables, and Generalizations to a Foreign Key from child to parent (copy-down inheritance not supported). | Transform a reference logical model with each construct, compare. | P3 |
| FR-ENG-350 | The DDL transformation shall support user defined DBMSs through an MDG Technology file named "<DBMS> Types.xml" whose CodeOptions "DBTypeMapping-<commontype>" map common types to the DBMS types. | Install mapping for a fictitious DBMS, transform, confirm mapped types. | P3 |
| FR-ENG-351 | The system shall provide an ERD to Data Model transformation mapping Entities to Tables, attributes to columns, identifying attributes to Primary Keys and Relationships to Foreign Keys, supporting Generalization with copy-down inheritance to two levels. | Transform a reference ERD, compare. | P3 |
| FR-ENG-352 | The system shall provide a Data Model to ERD transformation mapping Tables to Entities, columns to attributes and Primary Key columns to identifying attributes. | Transform a reference data model, compare. | P3 |
| FR-ENG-353 | The system shall provide EJB Session Bean and EJB Entity Bean transformations converting one Class into an implementation Class, a home interface and a remote interface (Entity Bean also a Primary Key Class), plus a META-INF Package containing a deployment descriptor element. | Transform a Class with each, confirm generated elements. | P3 |
| FR-ENG-354 | The system shall provide a JUnit transformation producing, for each Java Class, a test Class with one test method per public method plus setup methods. | Transform a Class with 4 public methods, confirm 4 test methods. | P3 |
| FR-ENG-355 | The system shall provide an NUnit transformation producing the same for .NET Classes. | Same test for C#. | P3 |
| FR-ENG-356 | The system shall provide a WSDL transformation expanding a simple interface model into a full WSDL model (namespace, messages, port types, bindings, service) suitable for WSDL generation. | Transform a reference interface, generate WSDL, validate with a WSDL 1.1 validator. | P3 |
| FR-ENG-357 | The system shall provide an XSD transformation converting PIM Classes into UML Profile for XML elements (each Class to an XSDcomplexType) ready for XSD generation. | Transform reference PIM, generate XSD, compare with expected schema. | P3 |
| FR-ENG-358 | The system shall provide Sequence diagram to Communication diagram and Communication diagram to Sequence diagram transformations. | Transform both ways, compare elements and messages. | P3 |
| FR-ENG-359 | The system shall migrate BPMN 1.1 models to BPMN 2.0 (tags and stereotypes of elements, attributes, connectors and diagrams under a Package or element), exposed through the automation function Migrate(guid, "BPMN1.1", "BPMN2.0") and normalising the documented BPMN 1.1 tags. | Migrate a reference BPMN 1.1 Package, compare with expected BPMN 2.0 model. | P3 |
| FR-ENG-360 | The system shall migrate SysML models to a later SysML version through a migration command. | Migrate a SysML 1.3 sample to the latest supported version, confirm stereotypes updated. | P3 |
| FR-ENG-361 | The system shall allow new built-in transformations to be added as downloadable template sets imported as reference data. | Import a transformation template export, confirm it appears in the dialog. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-transformation.pdf ; https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

## 8.23 Transformation templates and intermediary language

Transformation templates are CTF templates whose output is an intermediary language describing the elements and connectors to create.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-362 | The system shall provide a Transformation Templates editor (Ctrl+Alt+H) with the same layout and buttons as the Code Template Editor, a Language selector listing transformations, and a New Transformation Type button. | Open, exercise each button. | P3 |
| FR-ENG-363 | A new transformation type shall start from the default template set that copies the source model to the target, and shall become available only after at least one template is modified. | Create type, confirm not listed in transform dialog until one template changed. | P3 |
| FR-ENG-364 | The default transformation template set shall contain latent (empty) templates for objects not normally transformed (for example Linked Class Base in C#) that can be filled in. | Fill a latent template, confirm effect. | P3 |
| FR-ENG-365 | The intermediary language shall have the form objectType { property = "value" ... nested objects }, with escapes \\ and \" in values, packageName dotted values and comma separated stereotype lists. | Parse a hand-written intermediary file containing each form. | P3 |
| FR-ENG-366 | The intermediary language shall accept object types including Action, ActionPin, Activity, ActivityParameter, ActivityPartition, ActivityRegion, Actor, Association, Change, Class, Collaboration, CollaborationUse, Component, DeploymentSpecification, DiagramFrame, Decision, EntryPoint, Event, ExceptionHandler, ExecutionEnvironment, ExitPoint, ExpansionNode, ExpansionRegion, ExposedInterface, GUIElement, InteractionFragment, InteractionOccurrence, InteractionState, Interface, InterruptibleActivityRegion, Issue, Iteration and every other UML and profile element type the model supports, plus Package, Tag, Attribute, Operation, Parameter, Classifier and XRef sub-objects. | Transform a template that emits each object type, confirm creation. | P3 |
| FR-ENG-367 | The intermediary language shall support connector objects (for example Association, Generalization, Dependency, Realization, Aggregation, NoteLink) with Source and Target sections that identify ends by XRef, by GUID or by name, plus end properties. | Emit each connector kind, confirm creation and ends. | P3 |
| FR-ENG-368 | The intermediary language shall support special database connectors (ForeignKey with Source and Target column lists, PrimaryKey method creation) as used by the DDL and ERD transformations. | Emit a ForeignKey object, confirm Foreign Key constraint and columns. | P3 |
| FR-ENG-369 | The template language for transformations shall provide TRANSFORM_CURRENT(...) to copy the current object's properties (with an optional list of properties to exclude), TRANSFORM_REFERENCE(name[, ...]) to create a cross reference to a target object, TRANSFORM_CLASSIFIER(...) to resolve a transformed classifier, TRANSFORM_TAGS(...) to copy Tagged Values, CONVERT_TYPE(language, type), CONVERT_DB_TYPE(...), CONVERT_NAME(name, fromStyle, toStyle) and REMOVE_PREFIX(name, prefixes). | Unit test each macro in a transformation, compare intermediary output. | P3 |
| FR-ENG-370 | CONVERT_NAME shall support the styles "Camel Case", "Pascal Case", "Spaced" and "Underscored", and custom two-character style codes where the first character sets the case of each word's first letter and the second the case of the remaining letters. | Convert "my variable table" between each pair of styles. | P3 |
| FR-ENG-371 | CONVERT_TYPE shall map a type through common types from the source language to the target language using the language datatype definitions. | Convert Java "int" to C# and to the default DBMS. | P3 |
| FR-ENG-372 | The transformation shall support template binding parameter substitution through Template Parameter substitution macros when transforming Template Binding connectors. | Transform a bound template Class, confirm substitutions copied. | P3 |
| FR-ENG-373 | The transformation shall maintain cross references (XRef) so that later runs can find previously created objects and connectors, and shall support cross verification of transformed elements. | Run transform twice, confirm no duplicate objects. | P3 |
| FR-ENG-374 | The system shall support debugging transformations by writing the intermediary file, editing the template, and re-running Do Transform until no error is returned. | Follow the procedure on a broken template. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-transformation.pdf

## 8.24 Data model levels and notations

Information engineering covers conceptual, logical (ERD) and physical data models. Physical models use the UML Data Modeling Profile.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-375 | The system shall support conceptual data models (technology independent), logical data models (Chen-style ERDs with Entities, Attributes, Relationships) and physical data models (Tables for a specific DBMS). | Create one of each from the toolboxes. | P3 |
| FR-ENG-376 | The system shall create a data model from a Model Pattern (Model Builder) for a selected DBMS, producing a Package structure with Tables, Views, Procedures, Functions, Sequences, Queries and Connections folders as applicable and a Data Modeling diagram. | Create a PostgreSQL model from pattern, confirm structure. | P3 |
| FR-ENG-377 | Data model diagrams shall support connector notations UML 2.1, Information Engineering and IDEF1X, selectable per diagram (default UML 2.1). | Switch notation, confirm Foreign Key connectors re-render; visual parity is specified in the diagram chapter. | P3 |
| FR-ENG-378 | Data model diagrams shall provide diagram options "Use Stereotype Icons" (default on), "Show Data Model Owner" (default on, shows Owner.ObjectName), "Show Column Details" ("Name Only" default or "Name and Type") and "Show Involved Column Details" ("None", "Type Only" default, "Name Only", "Full Details"). | Toggle each, confirm rendering. | P3 |
| FR-ENG-379 | The system shall provide a global option "Show <<column>> stereotype" (default on). | Toggle, confirm Table column compartment rendering. | P3 |
| FR-ENG-380 | The system shall provide a Data Modeling diagram option to show or hide constraint and index operations and to show Primary Key and Foreign Key markers on columns. [unverified] | Toggle, confirm display. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.25 Database objects

Physical database objects are stereotyped UML elements: Table (Class), column (attribute), constraints and indexes (operations), View, Procedure, Function, Sequence, Oracle Package, SQL Query and Database Connection (Artifacts).

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-381 | The system shall model a Table as a Class stereotyped "table" with properties Name, Alias, Database (DBMS), Owner/Schema, notes and DBMS-specific extended properties. | Create Table, set each property, generate DDL, confirm owner prefix and comments. | P3 |
| FR-ENG-382 | Changing a Table's Database property shall convert its column data types to the closest types of the new DBMS using the data type mappings. | Change Table from Oracle to SQL Server, confirm VARCHAR2 becomes varchar. | P3 |
| FR-ENG-383 | The system shall model columns as attributes stereotyped "column" with Name, Type (from the Table's DBMS datatypes), Length, Scale, PK, Not Null (disabled when PK), Alias, Initial Value (default) and Notes; Length and Scale fields shall be disabled for types without those components. | Add columns of types with and without length, confirm field enablement. | P3 |
| FR-ENG-384 | The system shall provide per-DBMS column properties: AutoNum with StartNum and Increment (Oracle, MySQL, SQL Server, DB2, PostgreSQL), Generated "By Default" or "Always" (DB2), NotForRep (SQL Server), Zerofill and Unsigned (MySQL), and LengthType "None", "Byte" or "Char" (Oracle). | Set each, generate DDL, confirm DBMS syntax. | P3 |
| FR-ENG-385 | Columns shall be creatable, deletable and reorderable (move up and down) from the Columns tab of the Database Builder or the Columns and Constraints screen (Ctrl+N new column), saving changes automatically. | Add, reorder, delete; confirm order in generated DDL. | P3 |
| FR-ENG-386 | The system shall model Primary Keys as operations stereotyped "PK" with assigned columns, created by ticking PK on columns or from the Constraints/Indexes tab, with an "Is Clustered" property defaulting to True for SQL Server and ASA. | Create PK, set non-clustered, generate DDL, confirm NONCLUSTERED. | P3 |
| FR-ENG-387 | The system shall model indexes as operations stereotyped "index" with ordered assigned columns (Ascending or Descending) and properties including Unique, Clustered, Function-based (with expression), Fill Factor and other DBMS-specific properties. | Create each index kind, generate DDL. | P3 |
| FR-ENG-388 | The system shall model Unique Constraints as operations stereotyped "unique" with assigned columns. | Create, generate DDL. | P3 |
| FR-ENG-389 | The system shall model Check Constraints as operations stereotyped "check" with a condition expression. | Create, generate DDL, confirm CHECK clause. | P3 |
| FR-ENG-390 | The system shall model Table Triggers as operations stereotyped "trigger" with the trigger body text. | Create, generate DDL, confirm CREATE TRIGGER. | P3 |
| FR-ENG-391 | The system shall model Foreign Keys as an Association between Tables with a Foreign Key constraint operation on the child, created through a Foreign Key Constraint dialog that pairs child columns with the parent's Primary Key or Unique constraint columns, sets the constraint name, and sets On Delete and On Update actions (for example No Action, Restrict, Cascade, Set Null, Set Default as supported by the DBMS). | Create FK via dialog, generate DDL, confirm REFERENCES and ON DELETE clauses. | P3 |
| FR-ENG-392 | The Foreign Key dialog shall offer to create missing child columns and show the "Involved Columns" list with Parent and Child columns. [unverified] | Create FK where child column is missing, confirm creation. | P3 |
| FR-ENG-393 | The system shall create Foreign Key indexes in bulk for all Foreign Keys lacking an index (Manage DBMS Options, "Create Indexes on Foreign Keys"). | Run on a Package, confirm indexes created. | P3 |
| FR-ENG-394 | The system shall model Views (Class stereotyped "view") with a full SQL definition and dependencies on Tables. | Create View, generate DDL. | P3 |
| FR-ENG-395 | The system shall model Procedures ("procedure"), Functions ("function") and Sequences ("sequence") as individual elements with full definition text. | Create each, generate DDL. | P3 |
| FR-ENG-396 | The system shall support operation containers: a Class stereotyped "functions", "procedures" or "sequences" whose operations each represent one database object, edited through a container dialog (F10). | Create container with 2 procedures, generate DDL, confirm both created. | P3 |
| FR-ENG-397 | The system shall model Oracle Packages (specification and body) as database objects. | Create, generate DDL, confirm CREATE PACKAGE and PACKAGE BODY. | P3 |
| FR-ENG-398 | The system shall model SQL Query elements (Artifacts stereotyped "sqlquery") storing SQL statements for repeated execution, editable in the SQL Scratch Pad. | Create query, run from Scratch Pad. | P3 |
| FR-ENG-399 | SQL Queries named "_PreStatements" and "_PostStatements" shall be emitted before and after the generated DDL when "Include pre/post queries" is selected. | Create both, generate, confirm placement. | P3 |
| FR-ENG-400 | The system shall support MySQL Table options through Tagged Values Type, ENGINE (for example InnoDB, required for Foreign Keys), CHARACTER SET, CHARSET and COLLATE, emitted in DDL. | Set each tag, generate, confirm table options. | P3 |
| FR-ENG-401 | The system shall support Oracle Table, index and constraint properties through Tagged Values CACHE, DBVERSION, FREELISTS, GRANT <owner>, INITIAL, INITRANS, LOGGING, MAXEXTENTS, MAXTRANS, MINEXTENTS, MONITORING, OWNER, PARALLEL, PCTFREE, PCTINCREASE, PCTUSED, SYNONYMS (owner:name list), TABLESPACE and TEMPORARY. | Set each, generate, confirm storage clauses, grants and synonyms. | P3 |
| FR-ENG-402 | The system shall support SQL Server, PostgreSQL, DB2 and other DBMS extended Table properties (for example Tablespace, DB Version, Fill Factor) through the Table properties panel. [unverified] | Set extended properties, generate DDL. | P3 |
| FR-ENG-403 | The system shall model Database Connections (Artifacts stereotyped "database connection") of types MS Access file, Firebird file, SQLite file, Direct Native connection and ODBC DSN, storing passwords encrypted with a "Save Password?" option for ODBC. | Create one connection of each type, connect. | P3 |
| FR-ENG-404 | Native connections shall connect directly to the database server without an ODBC driver, prompting for server connection details. [unverified] | Connect natively to PostgreSQL, MySQL, SQL Server and Oracle test servers. | P3 |
| FR-ENG-405 | The system shall provide Manage DBMS Options for a Package (optionally including child Packages) to bulk change DBMS (Current DBMS including "<All>" to New DBMS, converting column types) and Owner (blank New Owner removes owner) for checked objects, with All and None buttons. | Convert a Package from MySQL to PostgreSQL, confirm types converted and owner changed. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.26 Supported DBMSs and data types

Each repository carries datatype definitions per DBMS product, mappings between products, and the model's default DBMS.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-406 | The system shall support modeling, DDL generation and schema import for: DB2 (Windows and Linux hosted), Firebird, MS Access 97, 2000, 2003, 2007 and 2013, MS SQL Server 2005 and later including Express and Azure SQL Database, MariaDB, MySQL v4 and v5 (and later), Oracle 9i and later, PostgreSQL (including version 12 and later), SQLite, Informix, Ingres, InterBase, Sybase ASA and Sybase ASE. | For each DBMS, create a Table with PK, FK, index and generate DDL accepted by that DBMS (or its reference grammar). | P3 |
| FR-ENG-407 | The system shall support Teradata as a DBMS for datatypes and code options. [unverified] | Create a Teradata Table, generate DDL. | P3 |
| FR-ENG-408 | The system shall ship datatype definitions for every supported DBMS, each type with name, size type (none, length, or precision and scale), default length/precision/scale, maximum values and common (generic) type. | Inspect datatypes for each DBMS. | P3 |
| FR-ENG-409 | The system shall provide a Database Datatypes dialog to select a DBMS product, set it as model default, add, edit and remove datatypes, and add a new DBMS product with its datatypes. | Add product "MyDB" with 3 types, set as default. | P3 |
| FR-ENG-410 | The system shall provide a Datatype Map dialog mapping each datatype from a source product to a target product with size unit and default values, saved for use in conversions. | Map Oracle NUMBER(10) to SQL Server int, convert a Table, confirm mapping used. | P3 |
| FR-ENG-411 | The system shall convert a whole Package of Tables to another DBMS (DBMS Product Conversion) and convert an individual Table by changing its Database field. | Convert both ways, compare types. | P3 |
| FR-ENG-412 | Datatype definitions and mappings shall be exportable and importable as reference data, and updatable from published datatype definition files. | Export, import into a new model, confirm. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.27 Database Builder and SQL Scratch Pad

The Database Builder is the central window for data models, live connections and database engineering tasks.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-413 | The Database Builder shall list all data models in the repository; loading a model shall show logical folders per object type supported by its DBMS (Tables, Views, Procedures, Functions, Sequences, Queries, Connections, and Packages for Oracle), populated from the whole Package hierarchy. | Load a PostgreSQL model, confirm no Procedures folder; load Oracle, confirm Packages folder. | P3 |
| FR-ENG-414 | The Database Builder tree context menu shall provide: New data model, Refresh All, Load, Unload, Import DB Schema, Generate DDL, Show Differences, Show Differences with Options, Manage DBMS Options, View Record Count, View Top 100 Rows, View Top 1000 Rows, View All Rows, Properties, Find in Project Browser, and add/delete items per folder (for example Add New DB Connection, Add New SQL Query). | Exercise each item on the applicable node types. | P3 |
| FR-ENG-415 | View Record Count and View Top/All Rows shall build a SELECT formatted for the DBMS, run it on the active connection (prompting for one if none), and show results. | Run on a Table, compare count with direct SQL. | P3 |
| FR-ENG-416 | The Database Builder shall show for a selected Table tabs for Columns and Constraints/Indexes with property and notes panels, and for other objects their definition editor. | Select Table and View, confirm tabs. | P3 |
| FR-ENG-417 | The Database Builder shall maintain one active live connection shared by the SQL Scratch Pad, Database Compare and Execute DDL tabs. | Set active connection, confirm all three tabs use it. | P3 |
| FR-ENG-418 | The SQL Scratch Pad shall provide an SQL editor with syntax highlighting, a Results tab and a Messages tab, and toolbar commands Run SQL, New, Open (from .sql file), Save to SQL Query, Save to New SQL Query, Save to File, Save to New File, Clear, Toggle Comment (Ctrl+Shift+C, "--"), Statement Separator field, and Query Description. | Run a query, save to new SQL Query and new file; reopen. | P3 |
| FR-ENG-419 | The SQL Scratch Pad shall execute multiple statements split at the configured statement separator and report each statement's result or error. | Run 3 statements with ";" separator, confirm 3 results. | P3 |
| FR-ENG-420 | The Database Builder shall be available in the Corporate, Unified and Ultimate editions of the baseline; Open Architect shall make it available in all builds. | Confirm availability. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.28 Database reverse engineering

Database schemas can be imported from live databases and from DDL scripts.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-421 | The system shall import a database schema from the active connection through an Import DB Schema dialog showing the connection as dbms.server.database, the target Package, and the ability to choose another connection. | Import from PostgreSQL into a chosen Package. | P3 |
| FR-ENG-422 | For DBMSs supporting multiple schemas (SQL Server, Oracle, PostgreSQL, DB2) the dialog shall list schemas with checkboxes, All, None and Reload Schemas. | Select 2 of 4 schemas, confirm only their objects listed. | P3 |
| FR-ENG-423 | The dialog shall provide a single Name Filter using DBMS SQL wildcards (for example LIKE 'A%', NOT LIKE '%\_%' ESCAPE '\', IN (...), NOT IN (...)), not available for MS Access. | Apply each filter on Oracle, confirm objects. | P3 |
| FR-ENG-424 | The dialog shall provide filter options for Tables (Tables, Table Primary Keys, Table Foreign Keys, Table Indexes, Unique Constraints, Check Constraints, Table Triggers and table/column extended properties), Objects (Views, Procedures, Functions, Sequences, each with "As Operations", and Oracle Packages) and System Objects, remembered between sessions. | Toggle options, re-import, confirm included object kinds. | P3 |
| FR-ENG-425 | Changing the "As Operations" setting and importing again shall remove objects imported under the previous setting, after warning the user. | Import procedures as elements, switch to operations, re-import, confirm warning and replacement. | P3 |
| FR-ENG-426 | The dialog shall provide Synchronization "Synchronize existing classes" (with options to retain or overwrite model comments, column default values and Table constraints) or "Import as new objects". | Re-import under both modes, compare. | P3 |
| FR-ENG-427 | The dialog shall provide Import To "Package and diagrams" (update open data model diagrams) or "Package Only". | Import with open diagram under both modes. | P3 |
| FR-ENG-428 | Before importing, the system shall show a Select Database Objects to Import list grouped by schema and object type with checkboxes, All and None. | Deselect one Table, confirm not imported. | P3 |
| FR-ENG-429 | Schema import shall read definitions from the DBMS information schema or catalog for Tables, columns, constraints, indexes, triggers, Views, Procedures, Functions, Sequences and Oracle Packages. | Import a reference database containing each object, compare. | P3 |
| FR-ENG-430 | The system shall import DDL scripts from a directory (Import DDL Scripts dialog: Directory, Process Subdirectories, DBMS, File Extensions separated by ";", Import) into the selected Package, creating Tables, Views, columns, constraints, Procedures, Functions and Sequences. | Import a folder of .sql scripts for MySQL, confirm objects. | P3 |
| FR-ENG-431 | The system shall avoid architecture mismatches between 32-bit and 64-bit ODBC DSNs by listing only DSNs usable by the running process and recommending native connections. | On a 64-bit build, confirm 32-bit-only DSNs are flagged. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.29 Database Compare and Execute DDL

Database Compare pairs model objects with live objects, shows differences and synchronises in either direction. Execute DDL runs queued statements.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-432 | The system shall compare selected data model objects with the live database (Show Differences) on Table, View, Procedure, Function and Sequence object types. | Rename a column in the model, compare, confirm difference reported. | P3 |
| FR-ENG-433 | Comparison shall pair objects by name (and schema where relevant) and show a Differences list with columns EA, Action, Live DB and Count, where blank EA or Live DB values indicate missing objects. | Add a Table only in the database, confirm blank EA cell. | P3 |
| FR-ENG-434 | The Differences list Action for paired objects shall offer No Action, "===>" (update database from model), "<===" (update model from database), Customize and Unpair. | Set each action, confirm components update. | P3 |
| FR-ENG-435 | The Differences list Action for unpaired objects shall offer Create <object>, Delete <object> (from model), Drop <object> (from database) and Pair with <object>. | Pair a renamed Table manually, confirm components compared with default "===>". | P3 |
| FR-ENG-436 | The Components list shall group differences into Properties, Columns and Constraints with columns Item, EA, Action, Live DB and Count, and per-item actions No Action, "===>", "<===", Add <item>, Delete <item> and Drop <item>. | Customize per-column actions, confirm generated statements. | P3 |
| FR-ENG-437 | The Database Compare tab shall provide controls Case Sensitive, Use Alias if Available, Reset All, Set Import All, Set Synchronize All, Reset (current object), Import from Live DB and Generate DDL (send Alter DDL for "===>" actions to Execute DDL). | Exercise each control. | P3 |
| FR-ENG-438 | Compare with Options shall let the user enable or disable comparisons for: Owner; Tables (Extended Properties, Remarks); Columns (Type, Size, Default Value, Position, Not Null, Auto Numbering, Unmatched Columns, Extended Properties, Remarks); Constraints (Primary Keys, Foreign Keys, Indexes, Unique, Check, Table Triggers, Unmatched Constraints, Extended Properties, Remarks). | Disable Column Position, reorder a column, confirm no difference reported. | P3 |
| FR-ENG-439 | Alter DDL for a renamed column and constraint shall drop the old items, add the new ones and reapply comments, following the DDL Diff templates. | Reproduce the rename scenario, inspect queued tasks. | P3 |
| FR-ENG-440 | The Execute DDL tab shall show an Execution Queue (object, task, action), a Script viewer with SQL highlighting, and a Results List with each task's result. | Queue DDL, inspect. | P3 |
| FR-ENG-441 | Execute DDL shall provide Execute (next task), Execute All, Skip (move to results without running), Reset Failed Actions (requeue failed and skipped tasks) and Save (save all statements of queue and results to one file). | Exercise each button with a failing statement. | P3 |
| FR-ENG-442 | The DDL limitations per DBMS shall be respected: MS Access ignores comment differences, omits column defaults (but reports default differences) and replaces spaces with "_" in View names; MySQL supports comments only on indexes and unique constraints from 5.5.3 (drop and recreate to change), ignores Check Constraints and comments on Views, Procedures and Functions; Oracle ignores comments on Procedures, Sequences and Functions; PostgreSQL function references by name only; SQLite cannot add constraints to existing Tables (drop and recreate) and ignores remarks. | Run compare and alter for each DBMS case, confirm handling. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.30 DDL generation

DDL scripts are generated for an object, Package or whole data model to files or to the Execute DDL queue.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-443 | The Generate DDL dialog shall provide Package selection, Include All Child Packages, Delete Target Files, and a Select Objects to Generate list with All, None, Ctrl/Shift multi-select, up/down ordering, Save Generated Order and Refresh. | Reorder to satisfy dependencies, save order, regenerate, confirm order kept. | P3 |
| FR-ENG-444 | The Generate DDL dialog shall provide output modes Single File (with path), Individual file for each table (prompting for missing names) and Generate to DDL Execution Engine (default when the Database Builder is open). | Generate in each mode. | P3 |
| FR-ENG-445 | The Generate DDL dialog shall provide View (open generated single file in the DDL editor) and Close. | Click View, confirm editor opens. | P3 |
| FR-ENG-446 | The Options tab shall provide Table options: Tables, Primary Keys, Foreign Keys, Indexes, Unique Constraints, Check Constraints, Table Triggers, Table properties and Length Semantics (Oracle), with all but Tables disabled when Tables is off. | Toggle, confirm output. | P3 |
| FR-ENG-447 | The Options tab shall provide Object options: Views, Procedures, Functions, Sequences and Packages (Oracle), and an option set to True automatically when generating DDL for a single element of that type. | Generate a single View with Views off, confirm option switched on. | P3 |
| FR-ENG-448 | The Options tab shall provide Formatting options: Include pre/post queries, Include Owners, Include Comments (with Header, Object and Column comments sub-options), Generate DROP statements, Use Database, Use Alias, Separate Constraint from Table, and Include NULL in column definitions (for DBMSs supporting NULL). | Toggle each, confirm output. | P3 |
| FR-ENG-449 | For PostgreSQL the Sequences option shall be required for auto increment columns; for Oracle auto numbering, Table Triggers and Sequences options and the column AutoNum property shall together produce a sequence and pre-insert trigger. | Generate both cases, confirm sequence and trigger. | P3 |
| FR-ENG-450 | DDL generation shall require the "Generate Source Code and DDL" permission when security is enabled. | Refused without permission. | P5 |
| FR-ENG-451 | The system shall provide DDL Name Templates for Primary Key, Unique Constraint, Foreign Key and Foreign Key Index names using macros %tablename%, %columnname%, %primarytablename%, %foreigntablename% and %foreignkeyname%, applied when constraints are created. | Set FK template "FK_%foreigntablename%_%primarytablename%", create FK, confirm name. | P3 |
| FR-ENG-452 | The system shall allow a separate default DDL editor executable to be configured. | Configure an external editor, click View. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.31 DDL Template Framework

DDL generation and Alter DDL generation are driven by editable per-DBMS templates using the CTF syntax plus DDL-specific macros.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-453 | The system shall provide a DDL template editor with per-DBMS template lists, Modified flags, stereotype overrides, Get Default Template, Save and Delete, and export/import as reference data. | Modify a SQLite template, export, import elsewhere. | P3 |
| FR-ENG-454 | The system shall ship the DDL base templates for every supported DBMS: DDL Check Constraint, DDL Column Comment, DDL Column Definition, DDL Column Extras, DDL Constraint Column Name, DDL Constraint Comment, DDL Create Foreign Keys, DDL Create Function, DDL Create Package, DDL Create Procedure, DDL Create Schema, DDL Create Sequence, DDL Create Table, DDL Create Table Constraints, DDL Create Table Extras, DDL Create View, DDL Data Type, DDL Drop Column Extras, DDL Drop Foreign Keys, DDL Drop Function, DDL Drop Procedure, DDL Drop Sequence, DDL Drop Table, DDL Drop Table Extras, DDL Drop View, DDL Foreign Constraint, DDL Grant, DDL Index, DDL Left Surround, DDL Name, DDL Primary Constraint, DDL Reference Column Name, DDL Reference Definition, DDL Right Surround, DDL Script File (top level), DDL Script Header, DDL Script Separator, DDL Statement Term, DDL Statement Term Alt, DDL Synonym, DDL Table Constraint, DDL Table Level Comment, DDL Trigger, DDL Unique Constraint and DDL Use Database. | Confirm all present for each DBMS. | P3 |
| FR-ENG-455 | The system shall ship Alter DDL base templates DDL Diff Column, DDL Diff Constraint, DDL Diff Table, DDL Diff View, DDL Diff Procedure, DDL Diff Function and DDL Diff Sequence, invoked once per detected difference, with the internal macro ddlAction giving the requested action. | Generate Alter DDL for one difference of each kind. | P3 |
| FR-ENG-456 | The DDL Name template shall accept an Include Surround flag (INCLUDE_SURROUND or blank) controlling delimiting with the Left and Right Surround characters. | Name with space generates delimited only when flag set. | P3 |
| FR-ENG-457 | The DDL templates shall provide element field macros ddlTableName, ddlTableAlias, ddlTableDBMS, ddlTableLevelComment, ddlOwner, ddlViewName, ddlViewAlias, ddlProcedureName, ddlProcedureAlias, ddlFunctionName, ddlFunctionAlias, ddlSequenceName, ddlSequenceAlias, ddlPackageName, ddlPackageAlias, and live-database variants ddlSchemaTableName, ddlSchemaViewName, ddlSchemaProcedureName, ddlSchemaFunctionName, ddlSchemaSequenceName and ddlSchemaOwner. | Print each in a test template. | P3 |
| FR-ENG-458 | The DDL templates shall provide column macros ddlColumnName, ddlColumnAlias, ddlColumnComment, ddlSchemaColumnName (and the other column fields such as type, length, scale, default and not null). | Print each. | P3 |
| FR-ENG-459 | The DDL templates shall provide constraint macros ddlConstraintName, ddlConstraintAlias, ddlConstraintComment, ddlConstraintColumnName, ddlConstraintColumnAlias, ddlPKColumnCount, ddlReferenceColumnName, ddlReferenceColumnAlias, ddlReferenceTableName, ddlReferenceTableAlias, ddlReferenceTableOwner, ddlSchemaConstraintName, ddlSchemaConstraintType and ddlSchemaConstraintColumnName. | Print each for PK and FK. | P3 |
| FR-ENG-460 | The DDL templates shall provide function macros DDL_DATATYPE_SIZE(product, datatype), DDL_GET_DEFINITION_PARAS(definition), DDL_INCLUDE_SQLQUERY(objectName), DDL_INDEX_SORT(product, columns) (Firebird), DDL_RESOLVE_NAME(product, name, left, right) (delimit reserved words), DDL_TABLE_TAGVALUE(tag), ODBC_TABLE_TAGVALUE(tag), EXECUTE_CURRENT(object, action, priority), EXECUTE_STRING(object, action, priority, statement), EXIST_STRING(statement), REMOVE_STRING(statement), SUPPRESS_EXECUTE_CURRENT(boolean) (default False), GET_FIRST_SQL_KEYWORD(statement), PROCESS_DDL_SCRIPT(type, p2, p3, p4) and REMOVE_LAST_SEPARATOR(statement, separator). | Unit test each macro. | P3 |
| FR-ENG-461 | EXECUTE_CURRENT and EXECUTE_STRING shall queue statements in the Execution Engine only when generating to the execution engine and have no effect when generating to a file; EXECUTE_CURRENT shall run at the end of the template. | Generate to file and to engine, compare queue. | P3 |
| FR-ENG-462 | The DDL templates shall provide property macros with syntax macroName:"propertyName": internal properties elemProperty, tableProperty, tableBoolProperty, columnProperty, columnBoolProperty, constraintProperty, constraintBoolProperty, constraintColumnProperty, constraintColumnBoolProperty, viewProperty, procedureProperty, functionProperty, sequenceProperty, packageProperty, odbcTableProperty and odbcConstraintProperty; and user-defined properties tableUserProperty, columnUserProperty, constraintUserProperty, constraintColumnUserProperty, viewUserProperty, procedureUserProperty, functionUserProperty and sequenceUserProperty. | Read each in a test template. | P3 |
| FR-ENG-463 | The DDL templates shall provide option macros ddlOptionColumnComments, ddlOptionGenerateCheck, ddlOptionGenerateDrop, ddlOptionGenerateForeign, ddlOptionGenerateFunction, ddlOptionGenerateIndex, ddlOptionGenerateLengthSemantic, ddlOptionGenerateNullable, ddlOptionGeneratePackage, ddlOptionGeneratePrimary, ddlOptionGenerateProcedure, ddlOptionGenerateSeparateConstraint, ddlOptionGenerateSequence, ddlOptionGenerateTable, ddlOptionGenerateTableProperty, ddlOptionGenerateTrigger, ddlOptionGenerateUnique, ddlOptionGenerateView, ddlOptionHeaderComments, ddlOptionTableComments, ddlOptionUseAlias and ddlOptionUseDatabaseName. | Toggle options, print macros. | P3 |
| FR-ENG-464 | The DDL template framework shall allow defining templates for an additional, user-defined DBMS so that DDL can be generated for it. | Add "MyDB" templates, generate DDL for a Table of that DBMS. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/database-models.pdf

## 8.32 XML Schema (XSD) modeling, generation and import

XML Schemas are modelled either with the UML Profile for XML Schema (XSD toolbox) or as plain Class models using default mappings, then generated to and imported from W3C XSD files.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-465 | The system shall provide XSD modeling elements: Schema Package (stereotype XSDschema), Global Element, Local Element, Global Attribute, Local Attribute, Attribute Group, Complex Type, Simple Type, Group, Any, Any Attribute, Union, Model Group (sequence, choice, all) and Enumeration, each with its XSD-specific Tagged Values. | Model one of each, generate, validate against the W3C XML Schema for schemas. | P3 |
| FR-ENG-466 | The Schema Package properties dialog shall provide Target Namespace, Prefix, Default Namespace, Schema File (output path) and an XMLNS list of additional namespace-prefix pairs editable through a Namespace Details dialog. | Set values, generate, confirm schema root attributes. | P3 |
| FR-ENG-467 | Unstereotyped Class models shall be generated with default mappings: Package to schema (with include for referenced Packages sharing the targetNamespace and import for others); Class to a root element plus complexType with a sequence; attribute to an element with minOccurs/maxOccurs from multiplicity (default 1); Class-typed attribute to an element referencing the complexType; Association role to an element with role cardinality (owner is source when direction unspecified); single Generalization to an extension with an all group of child attributes; Enumeration to a simpleType restricting string with one enumeration facet per literal (literal types ignored). | Generate a reference abstract model, compare to expected XSD. | P3 |
| FR-ENG-468 | XSD profile stereotypes and Tagged Values shall override the default mappings when present. | Set an attribute stereotype to XSDattribute, confirm attribute instead of element. | P3 |
| FR-ENG-469 | The Generate XSD dialog shall provide Encoding (with Default = UTF-8), "Generate global element for all global ComplexTypes" ("Garden of Eden" style, default on), "Generate XSD for Referenced Packages", "Prompt when missing Filename", "Use relative-path to reference XSDs (if schemaLocation tag is empty)", "Generate XSD for Child packages" with "Include all packages" or "Include <XSDschema> packages", a Package list with editable file paths and checkboxes, Generate, View Schema and Progress. | Exercise each option. | P3 |
| FR-ENG-470 | The system shall generate a global element for a single selected complexType on demand (Generate Global Element). | Run command, confirm element added in output. | P3 |
| FR-ENG-471 | The system shall import XSD files through an Import XSD dialog with target Package, directory and file list (single, Ctrl, Shift selection), "Import global elements with 'Type' suffix" (treat a global element and its referenced complexType as separate entities), "Import referenced XML Schema(s)", "Create Diagram for XML Schema(s)", "Import XSD Elements/Attributes as" (UML attributes or UML Associations), Import, Close and Progress. [unverified] | Import a schema with imports, confirm referenced schemas and diagrams created. | P3 |
| FR-ENG-472 | XSD import followed by XSD generation shall produce a schema that is structurally equivalent to the original for constructs within the supported profile. | Round trip the W3C XSD test suite subset, compare normalized schemas. | P3 |
| FR-ENG-473 | XSD generation and import shall require the "Generate Source Code and DDL" or relevant export/import permission when security is enabled. [unverified] | Refused without permission. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf

## 8.33 WSDL modeling, generation and import

WSDL 1.1 documents are modelled as a stereotyped Package structure and Components.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-474 | The system shall provide WSDL 1.1 model structure elements: WSDL Namespace Package, WSDL Document (Component), Message, Message Part, Port Type, Port Type Operation (input, output, fault), Binding, Binding Operation, and Service with ports. | Model each element, generate WSDL, validate against WSDL 1.1 schema. | P3 |
| FR-ENG-475 | The system shall create a new WSDL model structure from a template with Types, Messages, PortTypes, Bindings and Services Packages. [unverified] | Create structure, confirm Packages. | P3 |
| FR-ENG-476 | WSDL Binding elements shall support SOAP 1.1, SOAP 1.2 and HTTP bindings with style (document or rpc) and use (literal or encoded) Tagged Values. [unverified] | Generate each binding variant, validate. | P3 |
| FR-ENG-477 | WSDL Message Parts shall reference XSD types or elements modelled in the same or referenced schema Packages. | Reference an XSD type, generate, confirm type QName. | P3 |
| FR-ENG-478 | The Generate WSDL dialog shall show the WSDL Namespace Package, Encoding (Default UTF-8), a list of WSDL Components to generate with file name and prefix editable in a Component File Name dialog, Generate and View WSDL. | Generate two components into separate files. | P3 |
| FR-ENG-479 | The system shall import a WSDL file into a root Package with a target Package name defaulting to the WSDL file name, creating the WSDL model structure and embedded schema types. | Import a reference WSDL, confirm structure. | P3 |
| FR-ENG-480 | The BPEL generator shall emit WSDL 1.1 files for a BPEL Process and its Pools where Web Service Operations are defined (section 8.38). | Generate BPEL, confirm WSDL files written. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf

## 8.34 XSL transformations and XML validation

XSLT stylesheets can be modelled, executed and debugged; XML documents can be validated.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-481 | The system shall provide an XSL Transform diagram and toolbox to model an XSL transformation with an XSL Stylesheet element, input XML document and output, linked to files. | Model a transformation with a stylesheet and input. | P3 |
| FR-ENG-482 | The system shall execute an XSL transformation from the diagram, writing the output document and showing it. | Execute a reference transform, compare output with a reference XSLT 1.0 processor. | P3 |
| FR-ENG-483 | The system shall debug an XSL transformation with breakpoints in the stylesheet, step execution, and inspection of the current node, variables and output. | Set breakpoint in a template rule, step, inspect variables. | P3 |
| FR-ENG-484 | The system shall validate XML documents from any editor showing XML content: well-formedness, and validity against an XSD referenced by the document or chosen by the user, listing errors that navigate to the offending line. | Validate valid and invalid documents, double-click error, confirm navigation. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf

## 8.35 Schema Composer

The Schema Composer builds message schemas and model subsets from Class models (generic or industry frameworks) without requiring XSD-profiled models, using profiles stored in the model or file system.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-485 | The system shall provide a Schema Composer window to create, open, save and generate schema profiles. | Create a profile, save, reopen. | P3 |
| FR-ENG-486 | A schema profile shall be of type Schema (generates XSD, RDFS, JSON and other schema formats) or Model Transform (generates a UML sub-model from a core model), chosen at creation. | Create one of each, confirm generate options differ. | P3 |
| FR-ENG-487 | A profile shall be associated with a technology namespace: CIM (IEC 61970/61968 Common Information Model), NIEM, UN/CEFACT NDR 2.1 (UPCC 2.1), UN/CEFACT NDR 3.0 (UPCC 3.0), UBL 2.1 or Generic. | Create a profile for each technology. | P3 |
| FR-ENG-488 | Profiles shall be storable as an Artifact in the model or as a file in the file system; the profile chooser shall list all profiles of the open model and their location. | Save one in each location, confirm both listed. | P3 |
| FR-ENG-489 | The system shall list existing profiles in a ribbon drop-down for quick opening. | Open a profile from the list. | P3 |
| FR-ENG-490 | Classes shall be added to a profile by dragging from the Browser or a Class diagram; each Class shall show its attributes and Association roles with checkboxes to include or exclude them. | Drag a Class, exclude one attribute, generate, confirm absent. | P3 |
| FR-ENG-491 | The system shall allow setting a root element for a schema profile. | Set root, generate, confirm global root element. | P3 |
| FR-ENG-492 | The system shall allow restricting a property: changing its multiplicity within the original bounds, choosing among specialisations of its type (multiple choices become a choice group), marking it Inline, or By Reference (emitting an inline complexType with a single "ref" string attribute). | Apply each restriction, generate, confirm schema. | P3 |
| FR-ENG-493 | The system shall allow redefining a type in the profile, creating a restricted clone with a new name that adds no new attributes and can be used as the restricted type of other properties. | Redefine Payment as CardPayment, use it, generate. | P3 |
| FR-ENG-494 | For the Generic profile, Tagged Values on properties named after XSD constraining facets (length, minLength, maxLength, pattern, enumeration, whiteSpace, maxInclusive, maxExclusive, minExclusive, minInclusive, totalDigits, fractionDigits) shall be emitted as XSD facets. | Tag a property with each facet, generate XSD, validate. | P3 |
| FR-ENG-495 | For the Generic profile, Tagged Values named after JSON Schema validation keywords (multipleOf, minimum, maximum, exclusiveMinimum, exclusiveMaximum for numbers; minLength, maxLength, pattern for strings; minItems, maxItems, uniqueItems for arrays) shall be emitted in JSON output. | Tag properties, generate JSON schema, validate with a JSON Schema validator. | P3 |
| FR-ENG-496 | The Schema Composer shall provide schema analysis showing, for a selected type, which elements reference it and other schema statistics. | Select a type, confirm referencing elements listed. | P3 |
| FR-ENG-497 | Schema generation shall offer per technology the formats: CIM - XSD, RDFS, RDFS Augmented, JSON, Execute Custom Script; UN/CEFACT NDR 3.0 - XSD, Execute Custom Script; UN/CEFACT NDR 2.1 - XSD, Execute Custom Script; Generic - XSD, RDFS, JSON, Execute Custom Script; UBL 2.1 - XSD, Execute Custom Script; several formats selectable at once. | Generate every format for each technology, validate outputs. | P3 |
| FR-ENG-498 | Model Transform generation shall offer per technology: NIEM - NIEM Model Subset (target Package, Namespace Packages tagged defaultPurpose = subset); Generic - Generic model Subset and Execute custom script; UN/CEFACT NDR 3.0 - BDT Library, BIE Library, Execute custom script; UN/CEFACT NDR 2.1 - UDT Library, QDT Library, BIE Library, Execute custom script. | Run each transform, inspect target Packages. | P3 |
| FR-ENG-499 | Model subset generation shall match existing target types by name and stereotype, overwrite their properties, add new ones, and not remove target types or properties no longer in the profile. | Re-run subset after removing a property from the profile, confirm target still has it. | P3 |
| FR-ENG-500 | The system shall import CIM-specific XML Schema and CIM-specific RDFS XML through a Schema Importer (Schema File, Schema Set, Reference Package, "View imported Schema in Schema Composer"), validating against the reference Package and creating a Schema profile, with errors reported in the output window navigable to the schema source. | Import a valid and an invalid CIM schema. | P3 |
| FR-ENG-501 | The Schema Composer shall expose its loaded profile to the automation interface (Repository SchemaComposer property) for scripts and add-ins; the API itself is specified in the automation chapter. | Script reads the profile's types. | P4 |
| FR-ENG-502 | Add-ins shall be able to register additional schema formats and model transforms that appear in the Schema Composer generate options. | Register a stub add-in format, confirm it appears and runs. | P4 |
| FR-ENG-503 | Scripts shall be able to provide custom schema generation, custom model transformation and custom profile type handling through "Execute Custom Script". | Run a JavaScript custom generator, confirm output file. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf

## 8.36 Industry schema frameworks: NIEM, CIM, UBL and CCTS

Frameworks are installed through the Model Builder or the Reusable Asset Service and used as Schema Composer inputs.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-504 | The system shall provide NIEM frameworks (NIEM core, domains, code lists and external schema adapters) for NIEM 3.0, 3.1, 4.0 and 5.0 modelled with NIEM-UML 1.1, installable through the Model Builder. | Install each version, confirm Packages. | P3 |
| FR-ENG-505 | The system shall support the UML Profile for NIEM, creating NIEM IEPDs (Information Exchange Package Documentation) from a ModelPackageDescription (NIEM 3.0 and later) or a ModelPackageDescription stereotyped Component (NIEM 2.1). | Create an IEPD model, generate. | P3 |
| FR-ENG-506 | The system shall generate complete NIEM IEPD schemas in NIEM 3, NIEM 4 or NIEM 5 formats ("Generate NIEM Schema") and NIEM 2.1 schemas ("Generate NIEM 2.1 Schema"). | Generate, validate with NIEM conformance tools. | P3 |
| FR-ENG-507 | The system shall create NIEM subsets with the Schema Composer and create NIEM data models referencing the reference model. | Subset a reference model, generate. | P3 |
| FR-ENG-508 | The system shall import NIEM XML schemas into a NIEM-UML model. | Import a NIEM schema set, confirm model. | P3 |
| FR-ENG-509 | The system shall support customising an IEPD model (extension schemas, augmentations, exchange schemas) before generation. [unverified] | Add an extension schema, generate IEPD. | P3 |
| FR-ENG-510 | The system shall provide CIM schema composition to XSD, RDFS, RDFS augmented and JSON with add-in and scripting integration. | Generate a CIM message schema in each format. | P3 |
| FR-ENG-511 | The system shall provide UBL 2.1 frameworks (Main Document Libraries and Common Component Libraries) and Schema Composer support for UBL component composition, document composition and schema generation. | Compose a UBL document schema, validate. | P3 |
| FR-ENG-512 | The system shall provide the UML Profile for Core Components (UPCC) 2.1 and 3.0 core component libraries and UMM 2.0 business requirements, choreography and information views. | Install each library. | P3 |
| FR-ENG-513 | The system shall support creation and management of business component libraries (ABIE, BBIE, ASBIE, BDT, QDT, UDT, ENUM libraries) from core component libraries per CCTS. [unverified] | Create a BIE library from CC library through the Schema Composer. | P3 |
| FR-ENG-514 | The system shall generate UPCC compliant XML schemas per the selected UN/CEFACT Naming and Design Rules (2.1 or 3.0) and JSON for business components. | Generate both NDR variants, validate naming rules. | P3 |
| FR-ENG-515 | The system shall install frameworks from a reusable asset repository (Reusable Asset Service) as well as from the built-in Model Builder. | Import a framework Package from a configured asset repository. | P5 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/schema-models.pdf

## 8.37 Geospatial schemas: ArcGIS and GML

Geodatabase schemas for Esri ArcGIS and GML 3.3 application schemas are modelled with dedicated profiles and exchanged as XML.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-516 | The system shall provide the UML Profile for ArcGIS (ArcGIS 10.0 geodatabase design) including Workspace Package, Feature Dataset, Feature Classes (Point, Polyline, Polygon, MultiPatch), Object Class (Table), subtypes, Coded Value Domain, Range Domain, Spatial Reference, Relationship Class, and system fields RequiredField, AttributeIndex and SpatialIndex. | Model each, export, open in ArcCatalog or validate against the ArcGIS workspace schema. | P3 |
| FR-ENG-517 | The system shall export an ArcGIS Workspace Package to an ArcGIS XML Workspace document with options Root Package, Filename, XML Type "ArcGIS", Format XML Output, Write Log File (saved beside the output), View XML, Export and progress. | Export a reference workspace, compare with expected XML. | P3 |
| FR-ENG-518 | ArcGIS export shall require at least one Spatial Reference element, honour the DefaultSpatialReference tag of the Workspace Package for all Feature Datasets and Feature Classes, and emit an Unknown spatial reference when none is referenced. | Export with and without references, compare outputs. | P3 |
| FR-ENG-519 | The system shall import an ArcGIS XML Workspace document with options Filename, Create Diagrams, Hide System-Level ArcGIS Fields on Diagrams (enabled only with Create Diagrams) and Strip GUIDs (mandatory), preserving field order from the source. | Import, confirm field order and hidden system fields. | P3 |
| FR-ENG-520 | The system shall provide ArcGIS code language options (default source directory, editor, file extensions, collection classes) as in section 8.7. | Confirm options. | P3 |
| FR-ENG-521 | The system shall provide the Geography Markup Language (GML) 3.3 profile for application schemas with Features, Properties, Types, DataTypes, CodeLists and Enumerations. | Model a GML application schema. | P3 |
| FR-ENG-522 | The system shall generate a GML application schema (XSD) from a GML model. [unverified] | Generate and validate against GML 3.3 base schemas. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/geospatial-models.pdf

## 8.38 Process and metamodel interchange generation: BPEL, XPDL, MOF, Ecore and ODM

Executable and interchange formats generated from process and metamodel models. Model interchange in general (XMI) is specified in the interchange chapter; the formats here are engineering outputs.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-523 | The system shall model BPEL 2.0 processes using the BPMN 2.0 profile as front end: a BPEL Package structure with a BPELProcess stereotyped element owning a BPEL diagram, modelled with BPMN 2.0 Business Process toolbox constructs. | Create BPEL structure from the model wizard. | P3 |
| FR-ENG-524 | The system shall create Web Service Operations for a BPEL Process and related Pools. | Create operations, confirm in WSDL output. | P3 |
| FR-ENG-525 | The system shall generate BPEL 2.0 from a BPEL Process through a Generate BPEL 2.0 dialog with File Name, Namespace Details (DefaultPool represents the process), Generate BPEL, View BPEL and Close. | Generate the reference BPEL example, validate against WS-BPEL 2.0 schema. | P3 |
| FR-ENG-526 | Before generating BPEL the system shall validate the model for syntax and semantic errors (for example unsupported Signal start event, Message Flow inside a Process, Cancel end event, outgoing Sequence Flow from an end event, activity without path to an End Event), showing results on a "BPEL Progress" output tab whose entries select the offending element. | Generate the documented violation model, confirm each error. | P3 |
| FR-ENG-527 | Sequence Flow conditions for BPEL shall be entered in a BPEL properties dialog on BPEL diagrams or through conditionExpression and conditionType Tagged Values elsewhere. | Set a condition both ways, confirm in output. | P3 |
| FR-ENG-528 | The system shall export BPMN process models to XPDL 2.2. [unverified] | Export a reference process, validate against the XPDL 2.2 schema. | P3 |
| FR-ENG-529 | The system shall export and import Packages in MOF-based formats (MOF XMI) for metamodels. [unverified] | Export a metamodel Package, reimport, compare. | P3 |
| FR-ENG-530 | The system shall export Packages to Eclipse Ecore (.ecore) and import Ecore files. [unverified] | Export a Class model to Ecore, open in Eclipse EMF; import back. | P3 |
| FR-ENG-531 | The system shall export and import OWL/RDF ontologies modelled with the OMG Ontology Definition Metamodel (ODM) profile. [unverified] | Export an ODM model to OWL, validate with an OWL parser; import back. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/bpmn-models.pdf

## 8.39 Analyzer Scripts

Analyzer Scripts are Package-level configurations that describe how to build, clean, test, run, debug, record, deploy, simulate, merge and manage source control for the code linked to the model. They are the configuration hub of the Visual Execution Analyzer.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-532 | The system shall store Analyzer Scripts in the model, each owned by a Package; a Package may own several scripts, one of which is the Package default. | Create 3 scripts on one Package, set default, confirm icon change. | P3 |
| FR-ENG-533 | The system shall provide an Execution Analyzer window (Shift+F12) listing Packages that own scripts, with each user having an independently selected active script (checkbox) used by all ribbon, toolbar and debugger commands. | User A activates script X, user B activates Y in the same model, confirm independent commands. | P3 |
| FR-ENG-534 | The Execution Analyzer window toolbar shall provide quick access to analyzer windows (Call Stack, Locals and others) and to Profiling, Recording, Testpoints and Simulation, plus New script (Windows or Linux), Export Scripts, Import Scripts, Build, Cancel Build, Run, Test and Deploy. | Exercise each button. | P3 |
| FR-ENG-535 | The script context menu shall provide Add New Script, Paste Script, Export Scripts, Import Scripts, Filter Packages (set filter path, show only selected Package, remove filter), Select In Project Browser, Build, Clean, Rebuild (Clean then Build), Debug, Run, Test, Deploy, Merge, Changes, History, Commit, Working Copy, Repository, Run JavaScript, Start Simulation, Run Executable Statemachine, Edit, Copy, Paste (copies suffixed "Copy", F2 rename), Delete (no confirmation) and Package Default. | Exercise each item. | P3 |
| FR-ENG-536 | Analyzer Scripts shall be exportable to and importable from XML files, selectable individually. | Export two scripts, import into another model and Package. | P3 |
| FR-ENG-537 | The Analyzer Script Editor shall show a tree of pages on the left and the page content on the right, with pages Build > Build, Build > Clean, Test > Test, Test > Testpoints, Run, Debug > Platform, Debug > Tracepoints, Debug > Workbench, Debug > Runtime Host, Recording, Simulation, Deploy, Source Control > Merge, Changes, History, Commit, Working Copy and Repository, Code Miner > Service, Code Miner > Libraries, Private Options > Services, Job Settings and Run JavaScript. | Open editor, visit each page. | P3 |
| FR-ENG-538 | The Build page shall accept a multi-line command script supporting Local Paths (%ID%), environment variables, quoted paths containing spaces and the recursive wildcard token %r that re-executes the command on matching files in all sub-folders. | Configure a Java build with %r, build a nested source tree. | P3 |
| FR-ENG-539 | Build, Clean, Test, Run and Deploy pages shall offer "Execute Command as" Batch File (run in a system command shell with environment variables) or Process (run a single program with arguments), and a Default Directory. | Run the same command in each mode. | P3 |
| FR-ENG-540 | The Build page shall offer "Parse Output" selecting a compiler output syntax (for example Microsoft .NET, Microsoft native, Java, GNU, PHP and custom regular expression) so that errors and warnings in the System Output window navigate to file and line on double-click. | Build with a compile error, double-click, confirm navigation. | P3 |
| FR-ENG-541 | Build, Run and other command pages shall offer a Remote Host field (hostname:port) that runs the command through a Satellite service on that Windows or Linux machine. | Configure remote host, build on a Linux machine through the service. | P3 |
| FR-ENG-542 | The Clean page shall define the command run by Clean and by Rebuild before Build. | Rebuild, confirm Clean ran first. | P3 |
| FR-ENG-543 | The Test page shall define the unit test command (for example nunit-console with an assembly or a JUnit text runner with the %N token for the test Class name) and its output parsing. | Configure NUnit and JUnit, run tests. | P3 |
| FR-ENG-544 | The Test > Testpoints page shall specify where Testpoint run output is sent (Debug window or file). | Set output to file, run Testpoints, confirm file contents. | P3 |
| FR-ENG-545 | The Run page (Ctrl+Alt+N) shall define the command to run the application. | Configure and run. | P3 |
| FR-ENG-546 | The Deploy page (Ctrl+Shift+Alt+F12) shall define a command or batch script to deploy the application. | Configure an xcopy deploy, run. | P3 |
| FR-ENG-547 | The Merge page (Ctrl+Alt+M) and the Source Control pages (Changes, History, Commit, Working Copy, Repository) shall each define a command executed by the matching context menu item. | Configure svn or git commands, run each. | P3 |
| FR-ENG-548 | The Debug > Platform page shall define the debugger platform, application path or attach mode, command line arguments, default directory, "Build first", "Show console", "Show diagnostic messages", and connection settings (host, port, source paths) for remote protocols. | Configure each platform in section 8.40, start debugging. | P3 |
| FR-ENG-549 | The Debug > Tracepoints page shall specify where tracepoint output is sent (Debug window or file). | Set to file, hit tracepoint, confirm file entry. | P3 |
| FR-ENG-550 | The Debug > Workbench page shall specify, for .NET projects, the assembly to load for the Object Workbench (not required for Java). | Set assembly, create workbench instance. | P3 |
| FR-ENG-551 | The Debug > Runtime Host page shall allow launching the program to be debugged through a host that waits until the debugger connects. [unverified] | Launch through host, confirm debugger attaches before main executes. | P3 |
| FR-ENG-552 | The Recording page shall define recording options including stack depth limit, "Enable Filter" with exclusion filters of the form class_token::method_token supporting the "*" wildcard (case sensitive, Class token optional for global functions), and diagram generation options. | Exclude "*::Get*", record, confirm getters absent. | P3 |
| FR-ENG-553 | The Simulation page shall configure simulation control (for example the simulation to start and input/trigger settings) used by Start Simulation. | Configure and start a simulation. | P4 |
| FR-ENG-554 | The Run JavaScript page shall store a JavaScript script executed as a job by "Run JavaScript". | Store and run a script, confirm Job Queue entry. | P4 |
| FR-ENG-555 | The Job Settings page shall allow "Post on completion" notifications naming a Job Identity text and a Model Mail user group that receive a message when the job completes. | Enable, run a job, confirm message received by the group. | P4 |
| FR-ENG-556 | Script commands (Build, Test, Run, Deploy and others) shall run as jobs in a Job Queue window with columns Name, Task, Status (OK or failure with tick or exclamation mark), Errors, Completed and Host, allowing several queued jobs while the user continues to work. | Queue 3 jobs, keep editing, confirm completion statuses. | P3 |
| FR-ENG-557 | Job output shall be captured on a "Job History" tab of the System Output window. | Run a job, inspect history. | P3 |
| FR-ENG-558 | An Analyzer Script shall not be required to debug model scripts written in JavaScript, JScript or VBScript. | Debug a model script without any Analyzer Script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.40 Debugger platforms

The debugger runs out of process and supports several runtimes and protocols, locally and remotely.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-559 | The system shall debug Microsoft native applications (C, C++, Visual Basic) built with the Microsoft compiler when matching PDB debug symbols are available. | Debug a native C++ sample with PDB, hit breakpoint. | P3 |
| FR-ENG-560 | The system shall report native modules whose symbols are missing or do not match, so breakpoints can be explained. | Debug with a stale PDB, confirm warning. | P3 |
| FR-ENG-561 | The system shall debug Microsoft .NET applications (C#, VB.NET, C++/CLI, J#) for .NET Framework 2.0, 3.5 and 4.x, including mixed managed and unmanaged code, COM interop and ASP.NET (WCF) applications by attaching to the hosting process. | Debug each scenario with a reference sample. | P3 |
| FR-ENG-562 | The system shall debug Mono applications on Windows and Linux. | Debug a Mono sample on each OS. | P3 |
| FR-ENG-563 | The system shall debug Java applications (JDK 5.0 or later, 32 and 64 bit) through the JVMTI in-process interface and through the Java Debug Wire Protocol (JDWP) socket transport. | Debug a Java sample with each protocol. | P3 |
| FR-ENG-564 | The system shall attach to a running Java virtual machine. | Start JVM with agent options, attach, hit breakpoint. | P3 |
| FR-ENG-565 | The system shall debug Java web servers including JBoss and Apache Tomcat (as a process and as a Windows service), and Java applets in browsers where supported, with documented server start options; Oracle WebLogic is not supported for debug and record. | Debug a servlet on Tomcat. | P3 |
| FR-ENG-566 | The system shall debug Java applications on Android devices and emulators through JDWP over a forwarded ADB port (Debugger "Java (JDWP)", Port, Host default localhost, Source path). | Debug a sample app on an emulator. | P3 |
| FR-ENG-567 | The system shall debug PHP scripts on web servers locally and remotely using the XDebug extension. | Debug a PHP page on Apache, hit breakpoint. | P3 |
| FR-ENG-568 | The system shall debug Linux programs through the GNU Debugger (GDB 7.0 or later) locally or remotely through the Agent service, requiring source paths without spaces. | Debug a C program on Linux via GDB. | P3 |
| FR-ENG-569 | The system shall debug model scripts in JavaScript, JScript and VBScript and simulations in UML and BPMN, and Executable StateMachines, with the same debug windows. | Set breakpoint in a JavaScript model script, step. | P4 |
| FR-ENG-570 | The system shall run on UAC-enabled operating systems as a standard user, requiring elevation only to attach to processes running as services. | Debug as standard user; attach to service with elevation. | P3 |
| FR-ENG-571 | Open Architect shall run its debugger natively on Linux and macOS for the platforms available there (GDB or LLDB native code, Java, Mono/.NET, PHP), without requiring WINE. [unverified] | Debug a native program on Linux and macOS. | P3 |
| FR-ENG-572 | The system shall allow registering Open Architect as the operating system Just-in-time debugger so that a crashing external application opens it at the crash source. | Register, crash a test program, confirm debugger opens at the faulting line. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.41 Debug session control and breakpoints

Debug sessions are started from the active script or by attaching to a process, and controlled with stepping commands, breakpoints and markers maintained in sets.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-573 | The system shall start debugging the active script's program with F6 and show a Debug window (Alt+8) capturing all debug output. | Press F6, confirm program starts and output appears. | P3 |
| FR-ENG-574 | The system shall attach the debugger to a running process selected from a process list, choosing the debugging platform manually, without an Analyzer Script. | Attach to a running .NET process. | P3 |
| FR-ENG-575 | The system shall provide Pause and Resume of the debugged process. | Pause during a loop, resume. | P3 |
| FR-ENG-576 | The system shall provide Stop (Ctrl+Alt+F6) with variants Stop (terminate process), Detach (leave process running) and Quit Application (post WM_QUIT to the main window). | Exercise each variant. | P3 |
| FR-ENG-577 | The system shall provide Step Over (Alt+F6), Step In (Shift+F6; returns immediately when no source exists) and Step Out (Ctrl+F6; continues out until a frame with source is reached). | Step through a reference program and compare the line sequence. | P3 |
| FR-ENG-578 | The system shall provide Show Execution Point, highlighting the current line with an execution arrow in the editor margin. | Pause, navigate away, Show Execution Point. | P3 |
| FR-ENG-579 | The system shall provide "Set Debugger to Line" to move the instruction pointer to a selected line while paused (where the platform supports it). | Move execution back two lines, resume, confirm re-execution. | P3 |
| FR-ENG-580 | The system shall set a line breakpoint by clicking in the editor margin and remove it by clicking it again. | Click margin, run, confirm break. | P3 |
| FR-ENG-581 | The system shall provide a Breakpoints & Markers window listing all breakpoints, markers and data breakpoints with enable checkbox, Delete, Delete All, Disable All and properties. | Disable one breakpoint, run, confirm no break there. | P3 |
| FR-ENG-582 | Breakpoints shall be organised in sets: a private per-user Default set and named sets shared with all users of the model, with commands to save, create and switch sets. | Save named set, other user loads it. | P3 |
| FR-ENG-583 | The Breakpoint Properties dialog (Ctrl+click on a marker) shall define Action (break, record start/end, method auto record, stack capture, tracepoint, actionpoint, testpoint, profile point), Line, Stack Height (0 records the entire stack, for stack capture markers), Constraints (a condition expression) and a Trace statement. | Set each property, run, confirm behaviour. | P3 |
| FR-ENG-584 | Breakpoints and markers shall be convertible into each other through their properties. | Convert a breakpoint into a tracepoint. | P3 |
| FR-ENG-585 | Conditional breakpoints shall evaluate constraint expressions over local and member variables with operators =, ==, !=, <>, <, <=, >, >=, AND, OR and mandatory parentheses for compound expressions. | Break only when (this.m_FirstName="Joe") AND (this.m_LastName="Smith"). | P3 |
| FR-ENG-586 | A breakpoint that cannot bind to its line or the three following lines shall show a question-mark marker and a Details warning stating whether the source file does not match the image or is newer than the image, also written to the Debug window. | Edit source without rebuilding, debug, confirm warning. | P3 |
| FR-ENG-587 | The system shall provide a "Process First Chance Exceptions" toggle: off resumes the application on first chance exceptions and breaks only on unhandled (second chance) exceptions; on breaks at every first chance exception. | Throw a handled exception, confirm break only with toggle on. | P3 |
| FR-ENG-588 | Compiler and debugger output shall be shown in the System Output window, with source navigation on double-click. | Double-click an output line with file and line. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.42 Debug inspection windows

Windows for inspecting program state while paused.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-589 | The system shall provide a Locals window showing in-scope variables as an expandable tree with value and type, with type icons distinguishing objects with members, arrays, elemental types, parameters and workbench instances. | Pause inside a method with each kind, confirm icons. | P3 |
| FR-ENG-590 | The editor command Display Variable shall reveal a variable in the Locals window, including deeply nested members, or in the Watches window when it belongs to another scope. | Display a nested member and a static variable. | P3 |
| FR-ENG-591 | The system shall show full content of long string values in a viewer. | Inspect a 10000-character string. | P3 |
| FR-ENG-592 | The system shall show debug variable values in code editor tooltips while paused. | Hover a variable. | P3 |
| FR-ENG-593 | The system shall provide a Watches window for variables in other scopes (global, file, module, static) and user-entered expressions. | Add a static variable watch, confirm value. | P3 |
| FR-ENG-594 | The system shall show elements of arrays with index ranges for large arrays. [unverified] | Inspect an array of 10000 ints by range. | P3 |
| FR-ENG-595 | The system shall provide variable snapshots: Save Variable Snapshot copies a variable and its member hierarchy, Compare Variable Snapshots shows original and current values side by side, and the snapshot can be saved to a file. | Snapshot at function start, compare at end. | P3 |
| FR-ENG-596 | The system shall provide a Call Stack window listing all threads, with markers for the current frame, running threads and threads whose stack history is being recorded; selecting a frame shall show its source line and locals. | Pause in a multi-threaded program, inspect threads. | P3 |
| FR-ENG-597 | The Call Stack window shall save a call stack, record a history of stack changes and generate a Sequence diagram from the current stack or the recorded history. | Generate a Sequence diagram from the stack. | P3 |
| FR-ENG-598 | The Call Stack window shall show per simulated thread context stacks during simulations. | Run a forked Activity simulation, inspect stacks. | P4 |
| FR-ENG-599 | The system shall provide a Memory Viewer showing raw memory in hexadecimal and ASCII at a typed address or at a variable's address (View Memory at Address), for native applications. | View memory of a buffer. | P3 |
| FR-ENG-600 | The system shall provide a Modules window for .NET and native applications listing Path, Load Address, Modified Date, Debug Symbols (type, debug info and line info present), Symbol File Match, Symbol Path and symbol file date. | Inspect modules of a native program. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.43 Tracepoints, Actionpoints and data breakpoints

Advanced breakpoint kinds that output trace text, alter execution or watch memory.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-601 | The system shall provide Tracepoint markers ("Add Tracepoint Marker" on the margin) whose free-form trace statement is evaluated and output when the line executes, without stopping and without changing source. | Add tracepoint, run, confirm messages. | P3 |
| FR-ENG-602 | Trace statements shall substitute variable values using prefix tokens: $ for string representation of objects and @ for primitive values (for example "Account $pAccount->m_sName has a balance of @pAccount->m_fBalance"). | Run the example, confirm values substituted. | P3 |
| FR-ENG-603 | The system shall provide "Break When Variable is Modified" data breakpoints from the Locals window, Watches window or editor, shown in the Breakpoints window with variable name and address, for native platforms (not .NET). | Break when a counter changes. | P3 |
| FR-ENG-604 | The system shall provide "Trace When Variable Changes Value" recording each change and the new value in the Debug window, where double-click opens the changing line. | Trace a variable, inspect output. | P3 |
| FR-ENG-605 | The system shall provide memory address data breakpoints with address, operation Write or Read/Write, and action Break or Trace, deleted when disabled. | Watch a global's address for reads. | P3 |
| FR-ENG-606 | The system shall provide Actionpoints, breakpoints that run an action script and continue, supporting user-defined variables prefixed with "#" (case insensitive, shown in Locals, logged at session end). | Define #count, increment it at an Actionpoint, confirm final log. | P3 |
| FR-ENG-607 | Actionpoint statements shall support "set" (assign primitive locals, members and user-defined variables; several allowed, before any goto), "goto" (continue at another line) and "jmp" (jump) commands. | Use set to change a return value and goto to skip a block. | P3 |
| FR-ENG-608 | Actionpoints shall support timer commands startTimer, printTimer and endTimer for measuring elapsed time between points. | Measure a function duration. | P3 |
| FR-ENG-609 | Actionpoints shall support instruction recording commands recStart [file], recStop, recPause and recResume; when a saved recording exists, recStart compares execution and breaks at the first diverging instruction, printing the iteration. | Record a run, alter input, confirm break at divergence. | P3 |
| FR-ENG-610 | Actionpoint and breakpoint conditions shall accept literals, constants, locals, members and user-defined variables (for example (#myint > 10) AND (#mystr <> "")). | Evaluate a set of reference conditions. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.44 Execution recording, Sequence diagram generation and State Analyzer

The recorder captures program execution without instrumentation and produces Sequence, State, Test Domain and Class collaboration diagrams.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-611 | The system shall record execution of Microsoft native C/C++/VB, .NET (C#, J#, VB), Java, Mono, Android and PHP programs without instrumenting the code. | Record a reference program on each platform. | P3 |
| FR-ENG-612 | The system shall provide Start Recording and End Recording markers (which need not be in the same function) and Method Auto Record markers that record one function and calls from it to a chosen depth. | Place each marker kind, run, confirm recorded calls. | P3 |
| FR-ENG-613 | Recording markers shall nest: a start marker hit during a recording shall be handled per the nesting rules, and a Method Auto Record marker hit during recording shall continue recording from that method. | Run the nested marker reference scenario. | P3 |
| FR-ENG-614 | The system shall provide Stack Auto-Capture markers that record each unique stack trace reaching a line. | Run, confirm unique stacks captured. | P3 |
| FR-ENG-615 | The system shall limit recording depth through a stack depth control on the recorder and breakpoints toolbars. | Set depth 3, confirm deeper calls not recorded. | P3 |
| FR-ENG-616 | Markers shall be grouped in marker sets that can be saved and switched to target different Use Cases, together with filter sets. | Save two marker sets, switch, record. | P3 |
| FR-ENG-617 | The system shall provide a Record & Analyze window with a toolbar (start, pause, resume, stop, step through, clear, options menu) and a recording history where each entry is a call sequence, viewable and navigable to source. | Record, browse history, double-click to source. | P3 |
| FR-ENG-618 | The system shall allow manual recording by stepping through function calls (Step Through) as well as automatic recording at full speed. | Record in each mode. | P3 |
| FR-ENG-619 | The system shall generate a Sequence diagram from all recorded sequences or from a selected sequence into a chosen Package, representing repeating behaviour once in a loop fragment labelled with its iteration count. | Record a loop of 100 iterations, generate, confirm one fragment labelled 100. | P3 |
| FR-ENG-620 | The system shall save recording history to an XML file and load it back. | Save, clear, load, generate diagram. | P3 |
| FR-ENG-621 | The system shall generate Test Domain Class diagrams and Class collaboration diagrams from a recording. | Generate each from one recording. | P3 |
| FR-ENG-622 | The system shall record and report state transitions by mapping a Class's attribute values to States of a chosen StateMachine during recording, adding State changes to the generated Sequence diagram. | Record with a StateMachine, confirm state invariants on lifelines. | P3 |
| FR-ENG-623 | The system shall provide a State Analyzer that applies a State Definition (a Class Constraint of type StateDefinition.<name> composed of one or more "statedef { constraint; ... naming variable; }" specifications) at State points placed in code, listing discovered states and transitions per instance. | Analyze a reference Train Class, confirm discovered states. | P3 |
| FR-ENG-624 | The State Analyzer shall generate a StateMachine from discovered states and transitions and a Heat Map showing the percentage of time in each state. | Generate both from an analysis. | P3 |
| FR-ENG-625 | The system shall visualise run state by highlighting the currently executing element on diagrams during recording and synchronise diagrams with execution. [unverified] | Record with diagram open, confirm highlighting. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.45 Object Workbench

The Object Workbench creates objects from model Classes in a running debug session and invokes their methods.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-626 | The system shall create workbench instances of Java and .NET Classes from the model (choosing a constructor and arguments) using the Debug > Workbench configuration. | Create an instance with a 2-argument constructor. | P3 |
| FR-ENG-627 | The system shall invoke methods on workbench instances with arguments, including other workbench instances as parameters, and show return values. | Invoke a method passing another instance. | P3 |
| FR-ENG-628 | The system shall set properties (fields) of workbench instances. | Set a field, invoke a getter, confirm value. | P3 |
| FR-ENG-629 | Breakpoints and recording markers shall be active during workbench method invocation, allowing debugging and recording of the invoked behaviour. | Invoke a method with a breakpoint, confirm break; record and generate a Sequence diagram. | P3 |
| FR-ENG-630 | The system shall delete workbench instances and close the workbench, ending the hosting process. | Delete, close, confirm process ends. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.46 Profiling

The Profiler samples CPU use and hooks memory routines, producing weighted call graphs and reports that can be stored in the model.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-631 | The system shall profile Microsoft native C/C++/VB, .NET (including mixed mode), Java and Mono processes by periodic call stack sampling, launched from the active script or by attaching to a running process or JVM. | Profile a CPU-bound sample on each platform. | P3 |
| FR-ENG-632 | The Profiler window shall show the target process details and number of samples, and provide start, pause, resume, stop, clear captured data and generate report. | Exercise each control. | P3 |
| FR-ENG-633 | Reporting shall be available only while capture is paused or stopped, and capture shall be resumable after a report without restarting the program. | Pause, report, resume. | P3 |
| FR-ENG-634 | The system shall produce a weighted Call Graph report of unique call stacks with hit counts (branch plus descendants). | Profile a program with a known hot function, confirm it dominates. | P3 |
| FR-ENG-635 | The system shall produce Stack Profiles activated by Profile Point markers, showing the unique stacks reaching a function with occurrence counts. | Place a profile point, run, inspect report. | P3 |
| FR-ENG-636 | The system shall produce Memory Profiles by hooking allocation routines, rating code by allocation volume. | Profile an allocation-heavy program. | P3 |
| FR-ENG-637 | The system shall detect memory leaks by hooking allocation and free routines with toggleable capture, reporting allocations without matching frees as a call graph of allocation stacks, without build or runtime changes to the target. | Profile a program leaking a known allocation, confirm reported stack. | P3 |
| FR-ENG-638 | The Profiler options shall include Attach to Running Process, Switch to Debugger, Load Report, Analyzer Scripts, Delay Sampling, CallGraph Aggregates Method, CallGraph Samples Include Wait State, Start Sampling Immediately, Discard Fragments, Capture Debug Output and Stop Process on Exit. | Toggle each, observe effect. | P3 |
| FR-ENG-639 | The system shall create Function Line reports for a function in a sampler report (Java, .NET, native), showing the function body with a per-line hit count updated about once per second. | Create a line report for a looping function. | P3 |
| FR-ENG-640 | The system shall save and load profile reports as files, save them as Artifact elements in the model, and save them as Model Library posts. | Save in each form, reload. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.47 Testpoints

Testpoints apply contracts (invariants, pre-conditions, post-conditions and line conditions) from the model to running programs without instrumentation.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-641 | The system shall support Testpoint contracts: Class invariants, method pre-conditions, method post-conditions and line conditions. | Define one of each, run, confirm evaluation. | P4 |
| FR-ENG-642 | The system shall provide a Testpoints window, context-sensitive to the selected Class or Test Cut/Set/Suite, showing the Class structure with a marker on Classes and methods that have constraints, and a navigation pane for the domain hierarchy. | Select Class, confirm markers. | P4 |
| FR-ENG-643 | The Testpoints toolbar shall provide commands to run the program normally or for a selected Test Domain, add, edit and delete Testpoints, and show results. | Exercise toolbar commands. | P4 |
| FR-ENG-644 | A Testpoint Editor shall compose constraint expressions with Intelli-sense (Ctrl+Space) on Class member names; True means pass and False means fail. | Write invariant "balance >= 0", run, confirm pass/fail. | P4 |
| FR-ENG-645 | Testpoint constraints shall support arithmetic operators + - * / %, parentheses, array indexing [], member access . and ->, comparison operators = == != <> > >= < <=, and logical operators AND and OR. | Evaluate expressions using each operator. | P4 |
| FR-ENG-646 | The system shall model Test Domains with Test Cut, Test Set and Test Suite elements aggregated by connectors on Test Domain diagrams, and generate a Test Domain diagram from a Use Case. | Build a Test Suite of two Test Sets, run. | P4 |
| FR-ENG-647 | Testpoint results shall be shown in a report window in real time and retained for review in a Test Details dialog and documentation. | Run, review stored results. | P4 |
| FR-ENG-648 | Line conditions shall be addable from the code editor context menu. | Add a line condition from the editor. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.48 Unit testing integration

JUnit and NUnit tests are generated, run and recorded against model Classes.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-649 | The system shall create unit test stubs through the JUnit and NUnit transformations followed by code generation. | Transform and generate, compile the stubs. | P3 |
| FR-ENG-650 | The system shall run the Test script of the active Analyzer Script (Execute > Run > Test) and display xUnit results in the System Output window, identifying passed and failed tests, the failing method, file and line, with double-click navigation. | Run a suite with one failing test. | P3 |
| FR-ENG-651 | When the test Class has been reverse engineered into the script's Package, each run shall add a Test Case to the Class for each test method and update its run time and pass/fail status. | Run twice, confirm Test Cases and statuses. | P4 |
| FR-ENG-652 | Each failure shall append the error description with date and time to the Test Case's results, building a history of failures usable in documentation. | Fail a test twice, confirm two history entries. | P4 |
| FR-ENG-653 | Test Case run statuses shall be displayable in a test compartment on diagram elements. | Show test compartment, confirm statuses. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.49 Execution services

Services enable remote script execution and remote debugging, mainly for Linux.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-654 | The system shall provide a Satellite service that executes Analyzer Script commands on the machine where it runs, listening on a configured Satellite Port, runnable from the application or standalone from a terminal. | Run a build on a remote Linux machine through the service. | P3 |
| FR-ENG-655 | The Satellite service on Linux shall use bash by default with a configurable shell path. | Configure /bin/zsh, run a command, confirm shell. | P3 |
| FR-ENG-656 | The system shall provide an Agent service that manages GDB debug sessions for remote Linux debugging, listening on a configured Agent Port. | Debug a remote Linux program through the agent. | P3 |
| FR-ENG-657 | The system shall provide a Services menu with View Status of all Services, and Start, Stop and Test for the Satellite, Agent and Code Miner services, where Code Miner Start launches every service named in the configuration file with status ON. | Exercise each command. | P3 |
| FR-ENG-658 | The "Private Options > Services" page of an Analyzer Script shall configure the IP address and port of Satellite services for Linux and Windows. | Configure and test connectivity. | P3 |
| FR-ENG-659 | The system shall check and report missing execute permissions on the service programs on Linux. | Remove the execute bit, start service, confirm diagnostic. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/visual-execution-analysis.pdf

## 8.50 SysML parametric model simulation code generation

SysML parametric models annotated in a SysMLSimConfiguration Artifact are generated to Modelica or MATLAB Simulink/Simscape/Stateflow code, compiled and run by those external tools. Plotting and simulation run-time user experience beyond code generation belong to the simulation chapter.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-660 | The system shall store simulation configuration in an Artifact stereotyped SysMLSimConfiguration that references a Package of SysML elements, leaving the SysML model unchanged. | Create the Artifact, point it to a Package. | P4 |
| FR-ENG-661 | The Configure SysML Simulation window shall provide Select Artifact, Create Artifact, Select Package, Reload, Configure Simulation Solver (solver path; MATLAB detected automatically), Save, Validate, Expand All, Collapse All, suppression filter by object type, a target tool selector (OpenModelica or Simulink), Solve (generate, compile, run and plot), result directory selection, and a menu with Run Last Code, Generate Code, Open Simulation Directory and Edit Templates. | Exercise each control. | P4 |
| FR-ENG-662 | The configuration grid shall list ValueTypes (generalising a primitive or substituted by SysMLSimReal), Blocks (SysMLSimClass or SysMLSimModel, with datasets and a default dataset), Properties (SimConstant or SimVariable, with isContinuous, isConserved and changeCycle), Ports, SimFunctions, Generalizations, Binding Connectors (with an option to synchronise mismatched properties), Connectors and Constraint Blocks. | Configure a reference model, confirm each row type. | P4 |
| FR-ENG-663 | The system shall support the SysPhS stereotypes PhSConstant and PhSVariable (isContinuous, isConserved, changeCycle; changeCycle non-zero only when isContinuous is false and never negative) as the preferred way to classify Properties. | Apply stereotypes, confirm grid shows them read-only. | P4 |
| FR-ENG-664 | The Simulation tab shall provide Model (top-level SysMLSimModel), Data Set, Pre-Validate, Start time (default 0 s), Stop time, result Format (plt, csv or mat), Parametric Plot (plot one property against another instead of against time), Use Simscape (Simulink only), Dependencies (types to generate) and Properties to Plot. | Run with each option combination. | P4 |
| FR-ENG-665 | The system shall generate Modelica code where Blocks become classes or models, constants become parameter declarations, variables with initial values get start modifications, ports become connectors (with "flow" for conserved properties), and connections expand into equality coupling for potential properties and sum-to-zero coupling for flow properties. | Generate the electrical circuit example, compare with expected Modelica, simulate in OpenModelica. | P4 |
| FR-ENG-666 | The system shall generate MATLAB Simulink models, optionally Simscape physical networks and Stateflow charts, from the same configuration. | Generate the mass-spring-damper example for Simulink, run in MATLAB. | P4 |
| FR-ENG-667 | The system shall support constraint equations defined inline on Blocks, in reusable ConstraintBlocks used as constraint properties, and through connected constraint properties nested to any depth, solving for any variable. | Run the reference examples (f = m * a, K = K1 * K2) and compare results 98.1 and 120. | P4 |
| FR-ENG-668 | The system shall support Simulation Functions (operations stereotyped SimFunction) used in constraints and generated as functions in the target language. | Run the TankPI example with LimitValue. | P4 |
| FR-ENG-669 | The system shall support multiple datasets per Block with initial and default values typed or imported, and a default dataset. | Run the same model with two datasets, compare plots. | P4 |
| FR-ENG-670 | The system shall write simulation results to ModelName_res.mat (OpenModelica default), ModelName_res.plt or ModelName_res.csv and copy them to a chosen directory. | Run, confirm file. | P4 |
| FR-ENG-671 | Modelica and Simulink code generation shall be driven by editable CTF templates reachable through Edit Templates. | Change a template, regenerate, confirm change. | P4 |
| FR-ENG-672 | The system shall allow listing built-in variables of the target environment (for example "time" in OpenModelica) so they are not duplicated as extracted parameters. | Add "time", generate, confirm no duplicate declaration. | P4 |
| FR-ENG-673 | The system shall call MATLAB or Octave functions through Solver Classes from simulation scripts. | Call a MATLAB function from a JavaScript simulation script. | P4 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/guidebooks/simulation-and-behavior.pdf ; https://sparxsystems.com/resources/user-guides/17.2/model-domains/sysml-models.pdf

## 8.51 Traceability between requirements, model and code

Engineering outputs remain traceable to the model elements and requirements they implement.

| ID | Requirement | Acceptance | Phase |
|----|-------------|------------|-------|
| FR-ENG-674 | The system shall store, per Class, the path of each generated or imported source file and navigate from element to file (F12, Ctrl+E) and from editor content back to the element (Find in Project Browser). | Navigate in both directions. | P3 |
| FR-ENG-675 | The system shall allow a traceable path from requirements (Realization or Trace connectors to Classes and operations) to methods in code, and report it in the Traceability window. | Link a Requirement to an operation, select the Requirement, confirm trace to the code operation and file. | P3 |
| FR-ENG-676 | The system shall record Transformation Dependencies between PIM and PSM elements and between transformed elements and generated code files. | Inspect traceability across PIM, PSM and file. | P3 |
| FR-ENG-677 | The system shall allow hyperlinks to source positions (Copy Position Hyperlink) to be placed in requirements and other notes. | Paste link in a Requirement's notes, click, confirm navigation. | P3 |
| FR-ENG-678 | Database objects created by DDL transformation or schema import shall be traceable to their logical model sources and to the live database connection used. | Inspect traceability of a physical Table. | P3 |

Sources: https://sparxsystems.com/resources/user-guides/17.2/model-domains/software-models.pdf ; https://sparxsystems.com/resources/user-guides/17.2/model-domains/model-transformation.pdf
