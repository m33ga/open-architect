# Timing diagrams in Enterprise Architect 17.2

How Enterprise Architect 17.2 stores and draws timing diagrams, observed
in December 2026 with Enterprise Architect 17.2 (trial) on Windows 11.
Open Architect reads and writes this form and draws it by these rules
(`oa_repo::xref`, `oa_app::timing`, `oa_notation::shapes::timing`).

## Sources

- **The example model** that ships with Enterprise Architect
  (`EAExample.qea`): 13 timing diagrams, among them the "Timing Diagram"
  of the access control example (three lifelines, two messages, an axis
  from 0 to 190 in `Time (ms)`). Read with SQL (Node 24 `node:sqlite`) on a
  copy, and exported as images through the automation interface
  (`Project.PutDiagramImageToFile`).
- **Probe projects**: about 80 timing diagrams written into copies of an
  empty project, each varying one thing (axis range and width, start
  position, states, transition times, events, constraints, lifeline
  sizes, messages, hidden ruler), opened in Enterprise Architect and
  exported as images, so each drawing rule below is measured against a
  controlled change.
- **Rows Enterprise Architect writes**: lifelines, states and
  transitions added through the automation interface
  (`Element.Partitions`, `Element.RunState`, `Diagram.StyleEx`), and the
  newer diagrams of the example model (made with Enterprise Architect
  between 2016 and 2020).
- **Timing diagrams Open Architect builds** (MCP `diagram_build`), opened
  in Enterprise Architect and exported as images: they draw with all their
  states, transitions, events, constraints, values, messages and ruler,
  and the images match Open Architect's own to the pixel in geometry.

None of these files are in the repository (D-12): the example model and
the images are Sparx Systems' material, and the probe projects were
written by Enterprise Architect.

## Stored form

### Lifelines

A State Lifeline and a Value Lifeline are both `t_object` rows of
`Object_Type` `TimeLine`; `NType` 0 is a State Lifeline, 1 a Value
Lifeline. A lifeline dropped from the Toolbox is 390 x 90 px and has one state,
`Default`, entered at time 0 (example model lifelines of 2017).

### States

The states (or values) are a `t_xref` row of `Name` `Partitions`, `Type`
`element property`, `Supplier` `<none>`, owned by the lifeline (`Client`
its GUID). The payload lists one block per state **from the bottom of the
lifeline to the top**:

```
@PAR;Name=Idle;Size=40;GUID={...};@ENDPAR;@PAR;Name=WaitCard;Size=40;GUID={...};@ENDPAR;
```

Rows from the 2004 example model have no `GUID` key and a NULL
`Partition`; rows Enterprise Architect 17.2 writes have a GUID per state
and `Partition` `0`. The automation interface writes `Size=20`, the dialog
`Size=40`; the size does not change the drawing (two probes differing only
in sizes draw the same). Open Architect writes `Size=40` and a GUID per
state, and keeps a state's GUID while its name stays.

### Transitions

The transitions are the lifeline's `t_object.RunState`, one block per
transition, **latest first**:

```
@VAR;Variable=Idle;Value=70;Op==;Event=OK;TConst=t..t+3;@ENDVAR;@VAR;Variable=WaitCard;Value=20;Op==;Event=Code;DConst=d..d*3;@ENDVAR;@VAR;Variable=Idle;Value=0;Op==;Event=Start;@ENDVAR;
```

`Variable` is the state entered, `Value` the time (stored as Enterprise
Architect formats numbers: `00` and `1.66666666666667E-03` occur), `Op`
is always `=`. `Event`, `TConst` (time constraint) and `DConst` (duration
constraint) are optional; constraints are stored without braces and drawn
inside them. A lifeline without transitions has an empty `RunState`.

### Messages

A Message between lifelines is a `t_connector` row of `Connector_Type`
`Sequence`, `SubType` `Timing`, with `DiagramID` set and no
`t_diagramlinks` row. Its times are in `StyleEx`:
`SEQTE=<receive time>;SEQTS=<send time>;SEQTX=<state entered>;`.
`PDATA1` is `Synchronous` or `Asynchronous`, `PDATA2` `void`, `PDATA3`
`Call`, `PDATA5` `SX=0;SY=0;EX=0;EY=0;EDGE=1;`; `PtStartX`/`PtStartY` and
`PtEndX`/`PtEndY` hold the end points Enterprise Architect last drew,
rounded to whole pixels; Enterprise Architect draws from the times, not
from these (a message Open Architect writes with zero points draws in
place). `Start_Edge` and `End_Edge` are 3 (bottom) at the upper end and
1 (top) at the lower end, and `PDATA5`'s `EDGE` repeats `Start_Edge`.

### Time axis

The axis is in the diagram's `StyleEx`, which only timing diagrams carry:

```
TDurLow=0;TDurHigh=100;TDurUnit=;TDurHide=0;StartPos=80;TimeIntervalList=;
```

`TDurLow` and `TDurHigh` are the first and last times, `TDurUnit` the text
at the left of the ruler, `TDurHide=1` hides the ruler and the ticks,
`StartPos` the distance of the start of the axis from the left edge of
every lifeline. These are the values of a new timing diagram.

### Open Architect 0.1

Open Architect 0.1 stored timelines in a form inferred from the
documentation: a `t_xref` row of `Name` `Timeline` with `@STATE` and
`@TX` blocks, braced constraints, and message times in `StartTime` and
`EndTime`. Open Architect still reads that form when a lifeline has no
`Partitions` row and no `RunState` (and the old message keys when the new
ones are absent), and replaces it with Enterprise Architect's form the
next time the lifeline changes. Enterprise Architect ignores the old row.

## Drawing rules

Measured on the exported images at 100% (model pixels); `l`, `t`, `w`,
`h` are the lifeline's rectangle, `n` its number of states.

- **Frame**: a 2 px black border inside the rectangle, a flat fill in the
  element's fill colour, no name compartment line.
- **Name**: bold, rotated to read upwards, centred on the height, 8 px
  inside the left border.
- **States** (State Lifeline): state `k`, counted from 0 at the top, has
  its line at `t + (k + 1) * h / (n + 1) + 7`; its label is bold, starts at
  `l + 40` and is centred on the line.
- **Axis**: time `x` is at `l + StartPos + (x - TDurLow) * (w - StartPos -
  2) / (TDurHigh - TDurLow)`. Times before `TDurLow` are drawn at
  `TDurLow`; a step after `TDurHigh` is not drawn.
- **State line**: 1 px, starts at the start of the axis in the state of the
  first transition, steps vertically at each change and ends 4 px before
  the end of the axis. A lifeline without transitions draws no line.
- **Value Lifeline**: two lines 20 px apart around the middle of the
  rectangle, crossing over 10 px at each change, from the first
  transition to the right border; each value is bold and centred between
  its changes. A Value Lifeline with a single transition opens with half
  a crossing (`<`); with more, the lines start straight.
- **Events and time constraints**: bold, 1 px right of the change; above
  the new line when the lifeline steps up, below it otherwise (below the
  lower line on a Value Lifeline). A time constraint follows the event.
- **Duration constraints**: 22 px below the top of the rectangle, from
  the change to the next change (or the end of the axis), with 12 px bars
  and open arrows at both ends; the constraint is bold and centred above.
- **Ticks**: at every multiple of the tick step within the axis, on the
  bottom border of every lifeline, from 4 px above it to 5 px below. The
  step: ticks may be as close as the label of `TDurHigh` is wide (5 px a
  character, and 3 px); the step that gives is rounded up to a multiple of
  5, or is 1 when 1 is enough. Over the 308 px axis of a new lifeline, 20
  has a tick every 1, 26 to 90 every 5, 100 every 10, 200 every 15, 700
  every 45, 1500 every 115 and 10000 every 910; 100 has a tick every 10
  up to 350 px and every 5 from 388 px.
- **Ruler**: below the lowest lifeline, 20 px high, its top border the
  lifeline's bottom border, a 2 px border and a white fill; the times are
  regular text centred on their ticks (the last one kept inside the right
  border), their baseline 4 px above the bottom; the unit at the left.
- **Messages**: 1 px gray (`#646464`) lines with an open arrowhead, for
  synchronous and asynchronous messages alike, from the source's state
  line at the send time to the target's line at the receive time (on a
  Value Lifeline, the line facing the other end), each on the state the
  lifeline is in just before that time. A receive time between two
  transitions of the target is drawn at the nearer of them (the later one
  when both are as near): 25 between changes at 10 and 50 ends at 10, 40
  at 50; before the first transition or after the last it stays where it
  is. `SEQTX` does not change the drawing. The name is centred on the
  middle of the line on a white box.
- **Stacking**: a lifeline dropped below another shares its bottom border
  (top = bottom of the one above minus 1) and takes its width.
