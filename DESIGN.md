---
name: Open Architect
description: The desktop shell around EA-faithful UML diagrams - neutral paper, graphite ink, one teal for what is current.
colors:
  graphite: "#151b23"
  slate-muted: "#5a6371"
  chrome-grey: "#f4f5f7"
  paper: "#ffffff"
  rule: "#e3e6ea"
  rule-strong: "#c9ced5"
  control-outline: "#8c949f"
  deep-teal: "#0a7468"
  deep-teal-pressed: "#085e55"
  handle-teal: "#0e9c8a"
  signal-red: "#b42318"
  night-chrome: "#0f1318"
  night-panel: "#151b23"
  night-raised: "#1b222c"
  night-rule: "#252d38"
  night-rule-strong: "#343d49"
  night-control-outline: "#616b78"
  night-ink: "#e6e9ee"
  night-muted: "#9aa3af"
  bright-teal: "#2bc4b0"
  bright-teal-pressed: "#4fd3c1"
  night-red: "#f97066"
typography:
  display:
    fontFamily: "system-ui, Segoe UI, -apple-system, Roboto, Helvetica Neue, Noto Sans, sans-serif"
    fontSize: "22px"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.01em"
  title:
    fontFamily: "system-ui, Segoe UI, -apple-system, Roboto, Helvetica Neue, Noto Sans, sans-serif"
    fontSize: "15px"
    fontWeight: 600
    lineHeight: 1.45
  body:
    fontFamily: "system-ui, Segoe UI, -apple-system, Roboto, Helvetica Neue, Noto Sans, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  label:
    fontFamily: "system-ui, Segoe UI, -apple-system, Roboto, Helvetica Neue, Noto Sans, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    lineHeight: 1.45
  caption:
    fontFamily: "system-ui, Segoe UI, -apple-system, Roboto, Helvetica Neue, Noto Sans, sans-serif"
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 16px
  code:
    fontFamily: "ui-monospace, Cascadia Mono, Consolas, SF Mono, Menlo, monospace"
    fontSize: "11px"
    fontWeight: 400
rounded:
  sm: "3px"
  md: "4px"
  lg: "6px"
spacing:
  "1": "4px"
  "2": "8px"
  "3": "12px"
  "4": "16px"
  "5": "20px"
  "6": "24px"
components:
  button-secondary:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.graphite}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "28px"
  button-primary:
    backgroundColor: "{colors.deep-teal}"
    textColor: "{colors.paper}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "28px"
  button-primary-hover:
    backgroundColor: "{colors.deep-teal-pressed}"
    textColor: "{colors.paper}"
  button-danger:
    backgroundColor: "{colors.signal-red}"
    textColor: "{colors.paper}"
    rounded: "{rounded.md}"
    height: "28px"
  input:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.graphite}"
    rounded: "{rounded.md}"
    padding: "0 7px"
    height: "28px"
  menu:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.graphite}"
    rounded: "{rounded.lg}"
    padding: "4px"
  menu-item:
    rounded: "{rounded.md}"
    padding: "0 8px 0 4px"
    height: "26px"
  dialog:
    backgroundColor: "{colors.paper}"
    rounded: "{rounded.lg}"
    padding: "20px"
  tab:
    textColor: "{colors.slate-muted}"
    padding: "0 2px 0 12px"
    height: "32px"
  tab-active:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.graphite}"
  panel-title:
    textColor: "{colors.graphite}"
    typography: "{typography.label}"
    padding: "0 12px"
    height: "32px"
  status-bar:
    backgroundColor: "{colors.chrome-grey}"
    textColor: "{colors.slate-muted}"
    typography: "{typography.label}"
    height: "24px"
---

# Design System: Open Architect

## Overview

**Creative North Star: "The Specification"**

The shell is set like a well-made technical specification: quiet paper, one ink, ordered sections divided by hairline rules, and a single teal mark that says what is current. It exists to serve the diagram, which is drawn by Rust to match Enterprise Architect pixel for pixel and is never restyled by the shell. Everything around the canvas is calmer than the canvas, so the model is always the strongest thing on screen.

The system refuses the category default of an IDE skin with a coloured title bar, gradients, glowing focus halos and decorative grids. It is minimal by subtraction: tonal layering instead of shadows on resting surfaces, right-angled forms with small radii, two weights, one accent. It is robust by construction: every control has hover, pressed, focus, disabled and selected states, control outlines reach 3:1, and text reaches AA in both themes.

The brand mark (an element frame open at one corner, where its resize handle sits; see `docs/brand.md`) gives the system its one signature: the handle. A small teal square marks the view on show in the activity bar, and agent states are small squares, not dots.

**Key Characteristics:**
- Neutral chrome and paper; the canvas keeps its own colours.
- Graphite ink at two weights; tabular figures everywhere.
- Hairline rules divide; shadows only lift what floats (menus, dialogs, popovers).
- Teal means selected, focused, primary or live. Never decoration.
- Light and dark are the same system with different token values.

## Colors

One accent on a neutral ground (a Restrained strategy). The neutrals carry the structure; the teal carries state.

### Primary
- **Deep Teal** (#0a7468, dark theme Bright Teal #2bc4b0): primary buttons, focus rings, the active tab rule, checkmarks, matched text in the palette, the pressed toolbox tool, selected zoom preset, splitter on hover. 5.7:1 with white text in light; dark text on Bright Teal reaches 8.5:1.
- **Handle Teal** (#0e9c8a): the handle of the brand mark on light grounds only. A graphic colour, never used for text.
- **Teal tints** (`rgb(14 156 138 / 14%)` selected, `/ 10%` soft): selected tree rows, highlighted menu and palette items, chosen diagram type.

### Neutral
- **Graphite** (#151b23): all text and icons at rest in light; also the dark theme's panel ground.
- **Slate Muted** (#5a6371 / #9aa3af): secondary text, labels, key caps, inactive tabs, the status bar. 5.6:1 on chrome grey.
- **Chrome Grey** (#f4f5f7 / #0f1318): title bar, activity bar, tab strip, status bar, sunken fields, licence text.
- **Paper** (#ffffff / #151b23): panels (Browser, Toolbox, Agents, Inspector), the start page, the active tab.
- **Raised** (#ffffff / #1b222c): menus, dialogs, popovers.
- **Rule** (#e3e6ea / #252d38) and **Rule Strong** (#c9ced5 / #343d49): dividers; outlines of secondary buttons and cards.
- **Control Outline** (#8c949f / #616b78): inputs, selects, the Browser filter, segmented controls; 3:1 against the panel.

### Feedback
- **Signal Red** (#b42318 / #f97066): errors, invalid fields, the danger button.

### Named Rules
**The Teal Means Current Rule.** Teal marks what is selected, focused, primary or live, and nothing else. Diagram and relationship icons are ink; a second teal button on one screen is a mistake (the Browser's empty-state actions are secondary because the start page carries the primary one).

**The Canvas Is Not Ours Rule.** The diagram paper, shapes, connectors, labels and the editing overlay keep their own colours (`--overlay-*` in `editing.css`, the in-place name editor). Shell tokens never reach into the canvas.

## Typography

**UI Font:** the platform's system UI face (`system-ui`, Segoe UI, San Francisco, Roboto, Noto Sans). **Code Font:** `ui-monospace` / Cascadia Mono / Consolas, only for code, URLs, configuration and licence texts.

**Character:** one workhorse sans in two weights; hierarchy comes from size steps and weight, never from colour or case.

### Hierarchy
- **Display** (600, 22px, 1.2, -0.01em): the start page title only.
- **Title** (600, 15px): dialog titles, the Inspector's item name, editor messages.
- **Body** (400, 13px, 1.45): everything else, with tabular figures.
- **Label** (600, 12px): panel titles, section headings, the status bar text (400).
- **Caption** (400, 11px): key caps in the shortcut reference, agent activity metadata, code.

### Named Rules
**The Two Weights Rule.** 400 and 600 only. No uppercase tracked labels, no eyebrows above headings.

## Layout

- Spacing steps of 4 px (`--space-1` to `--space-6`); panels use 12 px side padding, dialogs 20 px.
- Fixed chrome sizes: title bar 36, tab strip and panel titles 32, status bar 24, activity bar 44, controls 28.
- The title bar gives way on narrow windows: below 1100 px the search button drops its label, below 900 px the brand name and its key caps go too; the menus and the document title always stay.
- The screen tour (`apps/desktop/e2e/screens.e2e.mjs`) checks that no screen scrolls or overflows at 1280 by 720, 1024 by 640 and 800 by 560.

## Elevation & Depth

Flat by default, tonal layering for structure (chrome grey below paper), shadows only for what floats above the work.

### Shadow Vocabulary
- **Raised** (`0 12px 32px rgb(21 27 35 / 12%), 0 1px 3px rgb(21 27 35 / 8%)`; dark `0 14px 36px rgb(0 0 0 / 45%), 0 2px 6px rgb(0 0 0 / 30%)`): menus, context menus, dialogs, the zoom popup.
- **Float** (`0 4px 12px rgb(21 27 35 / 10%), 0 1px 2px rgb(21 27 35 / 6%)`): the find bar, the Pan and Zoom window, drag ghosts, the zen hint.

## Shapes

Right angles with small radii: 3 px (key caps in the shortcut reference, tab close buttons), 4 px (buttons, inputs, list rows, cards), 6 px (menus, dialogs, popovers). No circles in the chrome except where a control's platform form requires one.

## Components

### Buttons
- **Shape:** 4 px radius, 28 px tall, 12 px side padding, label never wraps.
- **Secondary:** raised ground, Rule Strong outline; hover darkens the outline to Control Outline and adds the hover tint; pressed uses the pressed tint.
- **Primary:** Deep Teal ground, white (dark: graphite) label, weight 600; hover and pressed go to the pressed teal.
- **Toggle:** `aria-pressed="true"` gives a teal outline, teal tint and teal label.
- **Danger:** Signal Red ground; hover darkens by an inset shade.
- **Disabled:** sunken ground, rule outline, muted label.
- **Focus:** 2 px teal outline, 2 px offset.

### Inputs / Fields
- **Style:** Control Outline at 1 px, 4 px radius, raised ground, 28 px tall; placeholder in Slate Muted.
- **Focus:** the outline turns teal and doubles to 2 px inside (no glow).
- **Error / Disabled:** Signal Red outline; disabled fields sink to the chrome grey.

### Navigation
- **Menu bar:** plain text buttons on the chrome; hover tint, open menu pressed tint.
- **Menus and the command palette:** raised, 6 px radius, 4 px inner padding, 26 to 30 px rows; the highlighted row takes the teal selected tint; shortcuts as quiet muted text (`Ctrl+Shift+P`). Flat key caps appear only in the shortcut reference, where the keys are the content.
- **Tabs:** inactive tabs muted on the chrome; the active tab becomes paper with a 2 px teal top rule and joins the canvas below.
- **Activity bar:** muted icons; the view on show gets the pressed tint and the handle.

### The Handle (signature)
A 5 px teal square at the bottom-right corner of the active activity bar button, mirroring the brand mark. Agent connection states use 7 px squares in the same language (muted when off, teal when on, red on error, pulsing teal while busy unless reduced motion is set).

### Choice lists
The New Diagram type picker is a two-column list of quiet 28 px rows without a repeated glyph; the chosen type takes the selected tint and teal label, the list scrolls by whole rows.

### Panels and empty states
Paper ground, 32 px title row with a hairline below, sections divided by hairlines. Empty states centre a 36 px square outline icon, a 600 weight title and one muted sentence that says what to do.

## Do's and Don'ts

### Do:
- **Do** keep teal for selected, focused, primary and live state only.
- **Do** divide with 1 px rules and the two neutral grounds before reaching for a shadow.
- **Do** give every interactive element hover, pressed, focus-visible and disabled states.
- **Do** check new screens with the screen tour in both themes.

### Don't:
- **Don't** change anything the diagram canvas draws, its paper or the editing overlay colours.
- **Don't** put the title bar or any panel on a brand colour field.
- **Don't** add gradients, glows, glass, soft focus halos or decorative grids.
- **Don't** use uppercase tracked labels or a third font weight.
- **Don't** show two primary buttons on one screen.
