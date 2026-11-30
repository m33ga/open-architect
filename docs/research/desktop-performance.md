# Desktop application performance

How fast the desktop application responds to direct manipulation, edits, opening and the Browser, measured in its release build, with the budgets the editing work of decision [0008](../decisions/0008-smooth-editing.md) aims at. `cargo xtask perf` repeats every number in this document.

## Budgets

| What | Budget |
|------|--------|
| Direct manipulation frame (drag, resize, rubber band, zoom, pan): input event to the painted frame | under 16 ms |
| Command round trip: an edit or undo sent to the frame that paints the committed rendering | under 50 ms |
| Opening a typical diagram (up to about 50 elements) | under 200 ms |
| Updates | no visible flash, relayout or jump |

## Method

- `src/canvas/perf.ts` probes the release build itself. `input` is a pointer or wheel event's time stamp to the end of the animation frame that painted its effect; `command` is an edit sent to the frame that painted the new rendering; `open` is a tab asking for a diagram to its first paint. Stage probes split a round trip into the change notification, the rendering request and answer, and the preparation of the paint operations.
- `e2e/perf.mjs` drives the release application over the DevTools protocol like a user and reads the probes: open the project, expand its package, open the diagram, drag an element 150 by 90 pixels in 40 pointer moves, undo and redo it, resize with a corner handle, draw a selection rectangle, zoom 8 steps in and out with Ctrl+wheel, pan with 30 wheel events, and type into the Inspector. It also records every animation frame interval, so a long React render or paint shows even where no probe covers it. On the 50,000 element project it also expands the package and filters the Browser.
- Projects, written by `oa-app`'s `perf_model` example through the command layer: **small**, one class diagram of 12 classes and 15 connectors; **large**, one class diagram of 400 classes (one to three attributes and up to two operations each) and 623 connectors; **model50k**, a 30 class diagram and a package of 50,000 classes.
- Machine: Windows 10, 1500 by 900 window at 125 percent display scale, a 144 Hz display (a frame interval of 6.9 ms is the display's own). Projects on an NVMe disk (`OA_PERF_RUN`) unless noted; the hard disk column shows how a commit depends on the disk.

Values are median / 95th percentile / maximum in milliseconds; single values are one measurement.

## Results

Before is the build of `main` at the start of this work (with the probes added), after is the finished branch, both release builds run one after the other on the same projects. The machine was in use during the runs, so single values (open times, round trips) vary by tens of percent between runs; the before run on the NVMe disk happened during heavier load than the after run. The hard disk before column was measured with an earlier version of the script that missed the dragged element on the large projects (a dash).

### NVMe disk

| Measurement | small before | small after | large before | large after | model50k before | model50k after |
|---|---|---|---|---|---|---|
| Project open (session, ms) | 31 | 105 | 35 | 23 | 771 | 23 |
| Project open (window reload to Browser, ms) | 633 | 445 | 450 | 341 | 595 | 232 |
| Package expand (ms) | 39 | 9 | 21 | 20 | 91 | 21 |
| Diagram open | 154.1 / 154.1 / 154.1 | 68 / 68 / 68 | 1474.5 / 1474.5 / 1474.5 | 827.2 / 827.2 / 827.2 | 347.5 / 347.5 / 347.5 | 81.7 / 81.7 / 81.7 |
| Drag: input to paint | 4.7 / 9.9 / 16 | 6.1 / 13.3 / 14.1 | 5.4 / 8.1 / 30.1 | 4.2 / 14.5 / 22.9 | 3.2 / 9.1 / 26.7 | 6.1 / 7.9 / 16.1 |
| Drag: frame interval | 6.9 / 7.1 / 13.8 | 6.9 / 7.2 / 12.4 | 6.9 / 7.1 / 12.8 | 6.9 / 7.1 / 27.8 | 6.9 / 7.1 / 104.2 | 6.9 / 7.3 / 14 |
| Drag: commit round trip | 113.4 / 113.4 / 113.4 | 59.1 / 59.1 / 59.1 | - | 243.1 / 243.1 / 243.1 | 432.6 / 432.6 / 432.6 | 64 / 64 / 64 |
| Resize: input to paint | 3.7 / 9.2 / 16.6 | 5 / 10 / 13.7 | 4.4 / 9.5 / 20.6 | 4.3 / 9.7 / 21 | 4.5 / 6.3 / 18.7 | 2 / 8.1 / 8.6 |
| Rubber band: input to paint | 3.9 / 8.5 / 8.7 | 6.2 / 7.5 / 14.6 | 3.4 / 6.8 / 9 | 5.7 / 6.6 / 7 | 4.4 / 7 / 10.3 | 5.6 / 7.6 / 8 |
| Zoom (Ctrl+wheel): input to paint | 20.3 / 35.9 / 35.9 | 16.3 / 24.3 / 24.3 | 13 / 31 / 31 | 24.9 / 80.8 / 80.8 | 12.1 / 15.5 / 15.5 | 20.2 / 24.2 / 24.2 |
| Pan (wheel): input to paint | 12.8 / 15.7 / 16.5 | 11.1 / 14.5 / 14.8 | 14.2 / 54.7 / 71.7 | 11.7 / 21.3 / 27.2 | 13.2 / 16.9 / 17.1 | 11.4 / 26.3 / 28.8 |
| Undo and redo round trip | 113.8 / 113.8 / 113.8 | 44 / 44 / 44 | 893.7 / 893.7 / 893.7 | 239.2 / 239.2 / 239.2 | 234.2 / 234.2 / 234.2 | 46.3 / 46.3 / 46.3 |
| Inspector typing: frame interval | 6.9 / 7.1 / 166.7 | 6.9 / 7.2 / 13.9 | 6.9 / 7.1 / 11.6 | 6.9 / 7.4 / 20.3 | 6.9 / 7.1 / 55.5 | 6.9 / 7.4 / 34.8 |
| 50,000 element package expand (ms) | - | - | - | - | 1813 | 640 |
| 50,000 element Browser filter (ms) | - | - | - | - | 1189 | 351 |

### Hard disk

| Measurement | small before | small after | large before | large after | model50k before | model50k after |
|---|---|---|---|---|---|---|
| Project open (session, ms) | 13 | 60 | 42 | 955 | 181 | 446 |
| Project open (window reload to Browser, ms) | 239 | 426 | 213 | 233 | 165 | 343 |
| Package expand (ms) | 9 | 20 | 13 | 14 | 23 | 19 |
| Diagram open | 55 / 55 / 55 | 73.1 / 73.1 / 73.1 | 632.7 / 632.7 / 632.7 | 653.8 / 653.8 / 653.8 | 83.3 / 83.3 / 83.3 | 71.9 / 71.9 / 71.9 |
| Drag: input to paint | 1.7 / 7.8 / 14.2 | 6.7 / 12.8 / 13.4 | - | 5.9 / 8.5 / 19.8 | - | 7.9 / 19.2 / 40.6 |
| Drag: frame interval | 6.9 / 7.1 / 12.4 | 6.9 / 7.1 / 7.6 | 6.9 / 7 / 12.5 | 6.9 / 7.4 / 13.9 | 6.9 / 7.1 / 20.9 | 6.9 / 13.9 / 48.9 |
| Drag: commit round trip | 502.2 / 502.2 / 502.2 | 724.2 / 724.2 / 724.2 | - | 922.4 / 922.4 / 922.4 | 758.8 / 758.8 / 758.8 | 458.4 / 458.4 / 458.4 |
| Resize: input to paint | - | 4.8 / 8.2 / 10.5 | - | 5.7 / 7.9 / 10.3 | - | 2.2 / 7.8 / 10.9 |
| Rubber band: input to paint | 1.8 / 7.1 / 7.5 | 15.6 / 15.6 / 15.6 | - | 7 / 7.8 / 8.8 | - | 14.5 / 14.5 / 14.5 |
| Zoom (Ctrl+wheel): input to paint | 15.1 / 19.1 / 19.1 | 15.7 / 19.4 / 19.4 | 12.2 / 126.7 / 126.7 | 24.8 / 128.1 / 128.1 | 19.1 / 22.9 / 22.9 | 18.5 / 23.8 / 23.8 |
| Pan (wheel): input to paint | 11.4 / 13.9 / 14 | 11.3 / 14.3 / 14.6 | 12.5 / 25.1 / 26 | 11.9 / 19 / 34.2 | 11.5 / 14.3 / 14.3 | 11.6 / 22.5 / 27.7 |
| Undo and redo round trip | 169.1 / 169.1 / 169.1 | 1255.8 / 1255.8 / 1255.8 | - | 727.9 / 727.9 / 727.9 | 1214 / 1214 / 1214 | 1065.4 / 1065.4 / 1065.4 |
| Inspector typing: frame interval | 6.9 / 7.1 / 7.3 | 6.9 / 7.4 / 12.6 | 6.9 / 7 / 97.2 | 6.9 / 7.3 / 13.8 | 6.9 / 7 / 20.8 | 6.9 / 7.4 / 13.8 |
| 50,000 element package expand (ms) | - | - | - | - | 446 | 378 |
| 50,000 element Browser filter (ms) | - | - | - | - | 366 | 278 |

Stages of a round trip after the changes, NVMe disk (median ms from the edit): large diagram drag, change notified 11, rendering received 212, prepared 214, painted 243; small diagram drag, change notified 24, rendering received 42, painted 59.

## Where the time went, and what changed

The causes and the changes are described in decision [0008](../decisions/0008-smooth-editing.md). In short:

- **The disk.** A command runs in about 0.2 ms; the synchronous SQLite commit takes 11 ms on the NVMe disk and 120 ms on the hard disk, and the first commit of a session up to 1.7 s on the hard disk. Durability stays as it is; the live drag preview shows the committed picture before the commit finishes, so direct manipulation never waits for the disk.
- **Projecting a diagram** read thousands of rows one at a time (450 ms for the large diagram), most of it spent finding columns by name. Column positions are now remembered per statement (380 ms), and an edit that only moves, sizes or restyles placements and links projects just those again (under 5 ms).
- **The whole display list crossed the bridge and was parsed again after every edit** (2 MB and 8,300 paths for the large diagram, 75 ms of parsing). Renderings after the first are patches of the segments that changed: parsing fell to about 1 ms.
- **The Inspector read the whole diagram** to show one element's appearance, a connector's colour (a full projection) or a diagram's counts, on every change. It now reads the one row it shows.
- **The diagram view rendered the whole shell again on every frame**: it handed the shell a new controls object after each render, and the shell's render rendered the view again. The controls object is now created once.
- **Painting** keeps only the view and half a view around it in its cache, so zoom steps paint sharply at once; overlay colours are read once per theme instead of every frame.
- **Creating an element in a large package** read the whole package for the next position (generating 50,000 elements took minutes); the next position is remembered during a transaction, and connections use a 64 MB page cache.
- **The Browser** read every loaded level again after each structural change; it now reads the levels that show a changed item.

## Remaining over budget

- **Rendering a large diagram after a content change.** The large diagram's round trip is about 240 ms on the NVMe disk: the incremental projection takes milliseconds, but the renderer still draws all 8,300 items (about 60 ms), converts them to the wire format and diffs them (most of the remaining time). Direct manipulation does not wait for it, because the drag preview shows the result at once; undo, redo and Inspector edits do. Next step: render only the changed groups, reusing the drawn groups of the previous rendering, and send the patch without converting unchanged groups.
- **Opening the large diagram** takes 650 to 830 ms (projection 380 ms, index 60 ms, rendering, transfer of 2 MB and preparation). Typical diagrams open in 70 ms. Next step: read a diagram's rows in bulk (attributes, operations, stereotypes and connectors of all placed elements in one query each) instead of one query per element.
- **Commits on a hard disk** take about 120 ms, and the first of a session over a second; small round trips are therefore 450 ms to 1.2 s on the hard disk. Durability is kept on purpose (decision 0008).
- **Zoom on the large diagram** paints 25 ms per step at the median with a long tail (80 to 130 ms) when zoomed out far enough to show most of it; that tail shows the scaled image for 120 ms before the sharp repaint. A level of detail for far zoom (skipping text below a pixel) would remove it.
- **Expanding the 50,000 element package** takes 380 to 640 ms (reading and sending 50,000 rows). The Browser draws only the visible rows; reading the level in pages would make it independent of the package size.
- **Pan p95** reaches 20 to 30 ms on the large diagram when a pan leaves the cached margin and the view is painted again.
