---
version: 1
slug: "apps-desktop-src"
primary_target: "apps/desktop/src"
related_targets: []
---

# Desktop shell (apps/desktop/src)

Scope: the application chrome of the desktop app: title and menu bar, activity bar, Browser, editor tabs, start page, Toolbox, Inspector, Agents panel, status bar, command palette, context menus and every dialog, in light and dark. Visitor mode: Operate. The diagram canvas content is out of scope and must stay pixel-identical.

Audience and task: modelers in long sessions building and reading UML diagrams, often with an AI agent editing live. Constraints: CSP (no remote fonts or inline styles), AA contrast, keyboard reachability, 1280x720 without overflow, all shortcuts and functions kept.

Decided without an interview (subagent run, no answer channel): the owner's brief pins a minimalist, calm, robust tool with the logo's colours as accent.

## Direction contract

THESIS: The shell is set like a well-made specification: quiet paper, one ink, ordered sections under hairline rules, and one teal mark for what is current. It refuses the category default of a blue-tinted IDE skin with a coloured title bar and decorative grids.

OWN-WORLD: Neutral paper surfaces (light: near-white and a slightly cooler panel grey; dark: graphite #151B23 family), ink text, hairline 1px rules instead of filled boxes, 4px radii, one system sans with tabular figures, teal only for selection, focus and the primary action. Raises: from Ikeda, no mid-grey mush: text is ink or quiet, never in between. From the feed surface, the canvas owns the screen and chrome recedes. From the transit diagram, only right angles: square corners kept small and consistent. From the consumer canon and the orienteering map, teal is reserved for the active layer and for actions, never decoration. From the ticket wallet, disabled states stay visible, never hidden, with their reason on hover (an inline reason is an open follow-up).

STORY: The modeler sees the diagram first, finds every panel where EA habits expect it, and always knows what is selected and where focus is.

FIRST VIEWPORT: Title bar on the panel surface (not a brand colour field) with the mark at 16px, the name and the menus; activity bar left; Browser 260px; tabs over the canvas, which takes the remaining width; Toolbox and Inspector right; 24px status bar. The start page is a centred column: mark, name, two primary actions, recent projects as a ruled list, samples as a quiet grid.

FORM: Candidate 7 of 7, the UML specification document; signature move: the handle, a small teal square, echoing the logo, that marks the view on show in the activity bar and every agent state. The active tab keeps a teal top rule and selected rows a teal tint, and focus keeps a 2px teal ring: in an Operate surface those familiar affordances, and a focus indicator that survives every background, outrank spreading the motif (finish review, round 1). seed:0a1ec5b551653fd1

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
