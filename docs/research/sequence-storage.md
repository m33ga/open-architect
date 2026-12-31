# Sequence, communication and behavioural storage in Enterprise Architect 17.2

Status: observed with Enterprise Architect 17.2 (build 1722, trial edition) through its automation interface, on copies of its example model (`EAExample.qea`) and on projects Open Architect built through its MCP server. Each finding names the rows, the change and what Enterprise Architect drew or saved. The files Enterprise Architect wrote and its images are not in the repository (D-12); the tests build the observed rows themselves.

Method: a copy of a project was opened with `EA.Repository.OpenFile`, every chosen diagram exported with `Project.PutDiagramImageToFile` before and after `OpenDiagram`, `SaveDiagram` and `CloseDiagram`, and the rows compared before and after with `sqlite3`. Edited variants change one or a few columns of one project, so a difference in the drawing or in the saved rows comes from that change.

## 1. Partitions (fragment operands, State regions, Loop and Conditional Node sections)

The parts of an element are a `t_xref` row `Name='Partitions'`, `Type='element property'`, with one block per part in `Description`:

```
@PAR;Name=<name>;Size=<extent>;GUID=<guid>;@ENDPAR;   (ConditionalNode sections add ClauseGUID=<guid>;)
```

- **The list is stored bottom first.** Diagram 838 "doReadUSB" stores `@PAR;Name=<anonymous>;Size=81;@ENDPAR;@PAR;Name=bValid;Size=110;@ENDPAR;` and Enterprise Architect draws `[bValid]` as the top operand, with the divider 110 px below the top, and the anonymous operand below it. The same holds for every list compared: the Loop Node "LoopNode1" (`Body`, `Test`, `Setup` stored; `Setup` drawn on top), the regions of "State1" on diagram 991 (`y`, `x` stored; `[x]` on top), the regions of "SubMachine" on diagram 365 (`RegionZ`, `RegionY`, `RegionX`; `[RegionX]` on top), and the three-operand fragment Open Architect built (`else`, `x < 0`, `x > 0` stored; `[x > 0]` on top).
- **Every part has a `Size`**, its own extent: in all 31 non-timing lists of the example model. For a Combined Fragment the sizes add up to its height (51 + 193 = 244, 154, 191, 86, 98 + 95 + 116 = 309, 105 + 387 = 492; one list of an old diagram is 9 px short). For a State they add up to the height less the 21 or 22 px name compartment (60 + 66 = 126 of 148, 285 of 307, 367 of 389, 89 of 110). A single operand also stores its size.
- **A part without a name** is stored as `<anonymous>` and drawn without a guard.
- **The top part needs its `Size`.** With the list `else` (Size 100), `card accepted` (no Size), the top operand collapses: `[else]` is drawn over the operator tab and `[card accepted]` right below it, without a divider. With `Size=115` on `card accepted` the divider is drawn 115 px below the top.
- **Sections and regions without a size.** For a Loop or Conditional Node whose sections store `Size=0`, Enterprise Architect draws 40 px per section, draws the node as tall as its 34 px name compartment plus its sections whatever its stored height (154 and 114 px for stored heights of 100), and writes `Size=40` and the grown height when it saves the diagram. For State regions with `Size=0` it shares the region area evenly, draws at least 40 px per region, keeps `Size=0` when it saves and stores the State 21 + 40 per region px tall (101 px instead of 60).
- Region and section names are drawn in brackets, `[RegionX]`, `[Setup]`, like operand guards.
- On save Enterprise Architect adds a `GUID` to every region and section that has none; recent fragments in the example model have one per operand as well.

Open Architect reads and writes this form: `oa_repo::partitions` returns the parts top first, `oa_repo::partitions_text` writes them bottom first with a `Size` (0 when unknown) and a `GUID` on each part, and the sequence layout gives every operand its height, so that the heights add up to the fragment's. Open Architect 0.1 stored the list top first and left the last part without a `Size`; a list in that form is still read top first (decision 0006).

## 2. Message rows

A Message is a `t_connector` row of type `Sequence` (sequence diagrams) or `Collaboration` (communication diagrams), bound to its diagram by `DiagramID` and ordered by `SeqNo`.

| Column | Sequence diagram | Communication diagram |
|---|---|---|
| `PDATA1` | `Synchronous` or `Asynchronous` | `Synchronous` |
| `PDATA2` | call details, below | empty or `retval=void;` |
| `PDATA3` | `Call` | `Call` |
| `PDATA4` | `1` for a reply, `0` otherwise | the sequence number drawn before the label: `1.1`, `1.2`, `0.1` |
| `PDATA5` | position offset and label geometry, section 3 | position of the arrow beside the link, `SX=..;SY=..;EX=..;EY=..;EDGE=2;` |
| `StateFlags` | `Activation=0;ExtendActivationUp=0;` and similar | `IsReturn=false;` (`IsReturn=true;` for a reply, drawn dashed) |
| `SourceIsAggregate` | 0 | the `Connector_ID` of the link the Message is drawn along |
| `StyleEx` | `paramvalues=<arguments>;` (and `aliasparamsTO`, `aliasparams` for a bound operation) | |
| `Top_Start_Label` | empty | `<number>: <label>` (`1.1: DeleteUser()`) |
| `Top_Mid_Label` | ` <label>` with a leading space | empty |
| `Btm_Mid_Label` | empty (NULL on all 214 sequence Messages of the example model) | empty |
| `Start_Edge`, `End_Edge` | 2 and 4 when the line points right (a self message too), 4 and 2 when it points left | 0 |
| `RouteStyle` | 1 | 1 |

Timing diagram Messages differ: `PDATA2` is `void`, `PDATA4` and `StateFlags` are empty, and the times are `StyleEx` keys (see [timing-diagrams.md](timing-diagrams.md)).

`PDATA2` holds `retval=<return value>;`, `void` when there is none. A Message bound to an operation adds `params=<parameter types>;paramsDlg=<parameter names>;` (for example `retval=void;params=String[];paramsDlg=args;` on `main(String[])`) and may add `retatt=<attribute>;`, the attribute the result is assigned to. Older rows of the example model also keep free text arguments in `params`.

### The label Enterprise Architect draws

Enterprise Architect computes the label when it draws; it does not read `Top_Mid_Label` (a Message whose cached label was set to `XYZ` was drawn `checkout(cart)`). Observed on edited rows of one diagram:

| Rows | Drawn |
|---|---|
| name `checkout`, `StyleEx paramvalues=cart;` | `checkout(cart)` |
| also `PDATA2 retval=Order;` | `place(cart): Order` |
| `PDATA2 retval=void;`, `StyleEx retval=Money;paramvalues=total;` | `charge(total)`: the `StyleEx` `retval` is not drawn |
| a reply named `ok`, `PDATA2 retval=total;` | `ok(): total` |
| a reply named `ok` without arguments | `ok()` |
| `PDATA2 retval=void;retatt=x;`, `paramvalues=a;` | `x= cancel(a)` |
| name `confirm(id)`, `paramvalues=7;` | `confirm(7)` |
| name `send`, `PDATA2 retval=void;params=array_size;`, no `paramvalues` (example model) | `send(array_size)` |
| name `AddBook(string, string, decimal, bool)`, `PDATA2 params=string,string,decimal,bool;`, no `paramvalues` | `AddBook(string, string, decimal, bool)` |
| no name | nothing |
| `Btm_Mid_Label` `[retval=void;params=cart;paramsDlg=cart;]` | the cached bottom label and a colon before the label: `[[retval=void;params=cart;paramsDlg=cart;]]:checkout(cart)` |

So the label is `[<retatt>= ]<name>(<arguments>)[: <retval>]`: the name up to its first bracket, the arguments from `paramvalues`, else from `PDATA2` `params` (commas followed by a space), else the name's own brackets, and the return value unless it is empty or `void`. A non-empty `Btm_Mid_Label` is drawn before it.

On a communication diagram the label is preceded by `PDATA4` and a colon: `1.1: createNewAccount()`. A sequence number `PDATA4 = 1` is a number there, not the reply mark: Open Architect 0.1 wrote `1` on its communication replies, and Enterprise Architect drew `1: ok()`.

## 3. Communication Messages ride on links

Every communication Message of the example model (diagrams 23 "Create Account", 26 "Delete User", 27 "View Account Details") names in `SourceIsAggregate` the link it is drawn along: an Association between the two objects, `Direction=Unspecified`, `RouteStyle=3`, shown with a `Mode=3` diagram link. Enterprise Architect draws the Message as a short arrow beside that link with its label next to the arrow (`1.1: DeleteUser() ->`).

Open Architect's communication diagrams (the MCP golden scenario) had no link: Enterprise Architect drew the labels alone, far from the objects, and no lines. Edited copies show what each column does:

- With `PDATA4` set to `1`, `2`, `3`, `IsReturn` in `StateFlags` and no bottom label, the labels are right (`1: place()`, `3: ok()`) but there are still no lines, with or without `Mode=1` diagram link rows and edges.
- With an Association between each pair of objects (and its `Mode=3` link) and the Messages' `SourceIsAggregate` pointing at it, the links are drawn and each Message is an arrow beside its link; the reply's arrow is dashed. When it saves the diagram Enterprise Architect adds a `Mode=1` diagram link for every Message that has none, copying the point part of its `PDATA5`, and changes nothing else.
- `PDATA5` `SX=0;SY=0;EX=0;EY=0` puts every Message on a link at the same spot; `SY=EY=-20` moves the arrow and the label 20 px down (positive is up). Two Messages on one link at the same spot overlap.
- Enterprise Architect colours the labels and arrows by the first part of the sequence number: group 1 black, group 2 dark red, group 3 green (`1.1` and `1.2` are both group 1).

Open Architect makes an Association when no link joins the ends of a new communication Message on its diagram, points the Message at the link, numbers it `1`, `2`, ... in `PDATA4`, moves each further Message on the same link 20 px (down beside an upright link, up beside a level one), and writes the `Mode=1` link row. Enterprise Architect opens such a diagram with its links and arrows and leaves the rows unchanged when it saves it.

## 4. Message positions on a sequence diagram

Enterprise Architect does not draw a Message at its stored `PtStartY`. It computes the position from the order and an offset, and rewrites `PtStartY`/`PtEndY` when it saves the diagram:

- the first Message is at `SeqTopMargin + 85 - SY`, the others at `previous + 35 - SY`, in `SeqNo` order;
- `SeqTopMargin` is the diagram's `StyleEx` key (50 when absent), `SY` is the `PDATA5` key (0 when absent; negative moves the Message down);
- a self message's line returns 15 px below where it leaves, and the next Message is measured from where it leaves;
- Combined Fragments, refs and other elements do not move the Messages, and Enterprise Architect does not move them when it saves.

Evidence:

- Diagram 29 "Close Account" (ten Messages, no `SY`): stored at 128, 156, 184 ... (28 px apart, from an older version), drawn and saved at 135, 170, 205 ... 450.
- Diagram 41: `SY` of -7, 0, 0, 0, -24, -17, -13, -25 give 142, 177, 212, 247, 306, 358, 406, 466.
- Diagram 838: `SY=-45` gives 180; a self message with `SY=-84` gives 299 (end 314); the next with `SY=-73` gives 407.
- Open Architect's showcase (stored at 125, 235, 295, 330, 365, 435, 510, 545 without `SY`) is drawn at 135, 170, ... 380; an edited copy with `SY=-20` on the first Message and `SY=10` on the third gives 155, 190, 215; `EY` alone does not move a Message; with `SeqTopMargin=80;` the first Message is at 165.

The lifeline heads are at `SeqTopMargin`. A lifeline created by a create message (`SubType='New'`) is stored with its top at `SeqTopMargin` like the others and drawn with its head centred on the create message. When Enterprise Architect corrects a lifeline whose top was elsewhere, it stores its bottom 30 px below the last Message; a lifeline that already starts at `SeqTopMargin` and reaches below the last Message keeps its bottom. All stems are drawn down to the lowest lifeline bottom.

`PDATA5` of a sequence Message is `[SX=0;SY=<offset>;EX=0;EY=<offset>;]$LLB=;LLT=;LMT=<label box>;LMB=;LRT=;LRB=;IRHS=;ILHS=;`, where the label box is `CX=<text width>:CY=14:OX=0:OY=0:HDN=0:BLD=0:ITA=0:UND=0:CLR=-1:ALN=0:DIR=0:ROT=0` (empty for a Message without a label) and is rewritten on save with the width Enterprise Architect measures. `PtStartX`/`PtEndX` are the activation edges, 5 px either side of the lifeline centres; a create message ends at the side of the created head; a self message ends 5 px further right and 15 px lower.

Open Architect reads Message heights with this rule and stores the heights its layout chooses as `SY` offsets from it (none for a Message 35 px below the one before), with `SeqNo` in top to bottom order and the caches Enterprise Architect writes. The showcase "Checkout" diagram and the MCP golden sequence diagrams built that way keep every Message, lifeline, fragment and operand row when Enterprise Architect opens and saves them; only the label widths change (Enterprise Architect's font). Enterprise Architect's own diagrams, whose caches are often stale (diagram 29 above), are drawn by Open Architect at Enterprise Architect's heights.

Because each offset counts from the Message before, a Message inserted between two others moves the ones after it down as far as it is below the one before it, and a deleted one moves them up as far as it was below the one before; their offsets stay as they were. Open Architect edits this way and moves the fragments, refs, message ends and lifeline bottoms below the change by as much, growing or shrinking a fragment across it in the operand that holds it (FR-UML-195, FR-UML-213). A Message dragged up or down takes everything below it along; with Shift held (or with `before` and `after` over MCP) it may pass other Messages, which renumbers `SeqNo`.

Sequence Messages have no `t_diagramlinks` row: the example model has none on its sequence diagrams and Enterprise Architect adds none when it saves one. On communication diagrams every Message has a link row, `Style='Mode=1;EOID=..;SOID=..;Color=-1;LWidth=0;'`, with the same point part as its `PDATA5` and the eight label slots.

## 5. Lifeline heads and participant names

Measured on a probe project (Enterprise Architect 17.2, exports at 100 and 137 percent) and the example model's sequence and communication diagrams.

- **Icon or rectangle.** A Lifeline (`Object_Type='Sequence'`) or Object with the stereotype `boundary`, `control` or `entity` is drawn as the analysis icon when the stereotype is applied without a profile or from Enterprise Architect's own `EAUML` profile (`t_xref` `Stereotypes` with no `FQName`, or `FQName=EAUML::boundary`). The same name from another profile (`ICONIX::boundary`, `SoaML::`, `VHDL::entity`) is drawn as a rectangle with the keyword, which Enterprise Architect cuts to the head's width with an ellipsis (`«bo...` in a 50 px head).
- **Instances of Actors.** A Lifeline or Object whose classifier (`Classifier`) is an Actor is drawn as an Actor figure with `name: Actor` below it in regular type, on sequence and communication diagrams (example model diagrams 29 and 140).
- **Icon size.** An analysis icon heading a lifeline is a circle 5/6 of the head's smaller side (42 px in the usual 50 by 50 head), centred and at the top of the head; the bar of a boundary stands 4 to 5 px left of the circle, the arrowhead of a control rises above the head, the line of an entity lies under the circle. The bar spans all but the top and bottom 7 percent of the circle; the control's arrowhead has its tip at the top of the circle and arms 0.16 of the diameter long, 0.14 up and down.
- **Name.** Rectangle heads read `name: Classifier` (`:Classifier` without a name, `name` without a classifier) in regular type, not underlined. Icon heads read the same, bold; an Object's icon name is underlined, a Lifeline's is not. On a communication diagram every instance (Object or Lifeline) is named the same way, bold and not underlined; an Actor element stays bold, an Actor figure standing for an instance is regular.
- **Stems.** Every stem runs down to the lowest lifeline bottom of the diagram, whatever the lifeline's own stored bottom; the dashes are 7 px with 4 px gaps, starting half a pixel below the head.
- **Framed diagrams.** A sequence diagram with `SF=1` in its `StyleEx` (the SysML diagrams 780 to 782 and 894 to 897 of the example model) is drawn without its own Interaction (`t_diagram.ParentID`) even when that element is placed on it, at the size of the whole diagram; the diagram frame stands for it. Without `SF=1` the Interaction is drawn as a frame titled `int <name>`, and another Interaction on the diagram is drawn with or without `SF=1` (probe project, both cases). Enterprise Architect sizes the image of such a diagram close to its other elements; for the 89x diagrams it is exactly the size of the hidden Interaction, for 780 to 782 narrower.

## 6. Activations

Enterprise Architect 17.2 derives the activation bars from the Messages and stores none. Measured on the probe diagram "Activations" at 100 percent (Messages at 135, 170, ... 415: `call1` a to b, `call2` b to c, `self1` on c, `back` reply c to b, `self2` on b, `done` reply b to a, `async1` asynchronous a to c, `cb` c to a, `last` a to b):

- a bar ends 15 px below the last Message it takes part in after it starts (b 135 to 325 after `done` at 310, c 170 to 255 after `back` at 240), and is 10 px high when no later Message touches it (b 415 to 425 for `last`);
- the bar a self message returns into is 11 px high, starting where the loop returns 15 px below the Message (c 220 to 231, b 290 to 301);
- an asynchronous call ends the sender's bar 15 px below it (a 135 to 360 for `async1` at 345); the receiver's bar lasts to the end of the group (c 345 to 430), and a later call to the sender starts a new bar at level 0 (a 380 to 430 for `cb`), not a nested one;
- a bar's left edge is 5 px left of the stem's pixel column and its right border 4 px right of it (stem at x 80: bar columns 75 to 84); a nested bar starts on the stem column.

Open Architect's layout (`oa-layout`, `layout_sequence`) follows these rules.
