# Open Architect brand

Original artwork for Open Architect (decision D-13). Licensed with the rest of the repository under Apache-2.0.

## Concept

The mark is a capital A drawn as model notation. Its counter is an open UML aggregation diamond, the legs are the connectors that run from that whole to its parts, and the parts are two nodes the A stands on. One glyph reads as the initial of the name, as a small model (a whole made of parts) and as an architect's drafting geometry: straight lines, one shared slope, no curves. The diamond is hollow because the project is open.

## Files

| File | Use |
|------|-----|
| `logo-mark.svg` | The mark in colour. Follows the viewer's light or dark preference. |
| `logo-mark-mono.svg` | The mark in one colour (`currentColor`) for print, embossing, favicons and single colour UI. |
| `logo-wordmark.svg` | Mark plus "Open Architect", colour. |
| `logo-wordmark-mono.svg` | Mark plus name, one colour (`currentColor`). |
| `../../apps/desktop/assets/app-icon.svg` | Application icon: the mark on a blueprint field. Source of the Tauri icon set. |

The name is set in Archivo SemiBold (SIL Open Font License 1.1, Omnibus-Type) and converted to outlines, so the wordmark needs no font. Where the name has to be live text next to the mark, use `"Archivo", system-ui, "Segoe UI", Roboto, sans-serif` at weight 600.

## Colours

| Name | Hex | Role |
|------|-----|------|
| Drafting ink | `#16233B` | The A and the name on light backgrounds |
| Node teal | `#14A89C` | The two nodes on light backgrounds |
| Vellum | `#EEF2F8` | The A and the name on dark backgrounds |
| Node teal, light | `#2EC4B6` | The two nodes on dark backgrounds and in the app icon |
| Blueprint | `#1F3F73` | App icon field |

## Clear space and size

- Clear space: keep at least one node height (13 units of the 64 unit grid, about a fifth of the mark's height) free on every side.
- Minimum size: the mark 16 px (screen) or 5 mm (print); the wordmark 24 px tall. Below 32 px the diamond closes up and the mark reads as an A on two feet, which is intended.

## Do

- Use the supplied files unchanged and scale them proportionally.
- Use the mono variant when only one colour is available.
- Place the colour mark on plain backgrounds with enough contrast: ink on light, vellum on dark.

## Do not

- Recolour the parts individually, add gradients, shadows, outlines or glows.
- Fill the diamond, rotate, skew or stretch the mark, or change the slope of the legs.
- Set the name in another typeface inside the wordmark, or rearrange mark and name.
- Put the mark inside another shape other than the app icon field.
