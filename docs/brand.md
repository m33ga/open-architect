# Open Architect brand

The logo, its colours and how to use them. All artwork is original (decision D-13) and licensed with the rest of the repository under Apache-2.0. The files are in [`assets/brand/`](../assets/brand/); the application icon sources are in [`apps/desktop/assets/`](../apps/desktop/assets/).

## The mark

A model element's frame, left open at one corner, where its resize handle sits. It is the moment of editing a model: the element is selected and can be shaped. The open corner stands for the open project; the frame for structure; the handle for the tool in your hand.

The mark is drawn on a 256 unit grid in which every edge falls on a multiple of 16, so at 16 px every edge lands on a whole pixel:

| Part | Geometry (256 grid) |
|------|---------------------|
| Frame | Square from 32 to 208, stroke 32. It stops 16 units before the handle on both sides. |
| Handle | Square from 160 to 224 (64 units), centred on the frame's corner line. |

The reversed files thin the frame to 30 units on its inner edges so that light on dark does not look heavier than dark on light. Only straight lines and right angles are used: no curves, no diagonals, no gradients.

## Files

| File | Use |
|------|-----|
| `logo-mark.svg` | The mark in colour. Follows the viewer's light or dark preference. |
| `logo-mark-mono.svg` | One colour (`currentColor`): print, embossing, single colour UI. |
| `logo-mark-reversed.svg` | Colour, for dark backgrounds that do not follow a colour scheme. |
| `logo-horizontal.svg` | Mark and name side by side, colour, follows light or dark. |
| `logo-horizontal-mono.svg` | Mark and name, one colour (`currentColor`). |
| `logo-horizontal-reversed.svg` | Mark and name for dark backgrounds. |
| `apps/desktop/assets/app-icon.svg` | Application icon: the reversed mark on a graphite tile. Source of the Tauri icon set (`npm run tauri icon assets/app-icon.svg` in `apps/desktop`). |
| `apps/desktop/assets/app-icon-small.svg` | Full-bleed cut of the icon used for the 16, 24 and 32 px entries of `icon.ico` and for `32x32.png`, so the mark stays on whole pixels. |
| `apps/desktop/mcpb/icon.png` | Icon of the MCP Bundle, rendered from `app-icon.svg` at 512 px. |
| `apps/desktop/public/favicon.svg` | The colour mark as the web view document's icon. |

The in-app mark is `apps/desktop/src/components/LogoMark.tsx`, the same geometry, coloured by the `--color-brand-*` tokens of the current theme.

The name is set in IBM Plex Sans SemiBold (SIL Open Font License 1.1) and converted to outlines, so the files need no font. Where the name has to be live text next to the mark, use the application's UI font at weight 600; never imitate the wordmark with another typeface inside an artwork file.

## Colours

| Name | Hex | Role |
|------|-----|------|
| Graphite | `#151B23` | The frame and the name on light backgrounds; the app icon tile |
| Handle teal | `#0E9C8A` | The handle on light backgrounds (3.4:1 on white, a graphic, not text) |
| Paper | `#F2F4F7` | The frame and the name on dark backgrounds |
| Bright teal | `#2BC4B0` | The handle on dark backgrounds and in the app icon (7.9:1 on graphite) |
| Deep teal | `#0A7468` | Teal for text and filled controls in the light interface (5.7:1 with white text) |

The interface takes its accent from the handle: in the application the teal marks what is selected, focused or primary, exactly as the handle marks the selected element. One-colour versions drop the teal; the mark is complete without it.

## Lockup, clear space and size

- **Horizontal lockup.** The name's cap height is 96 units (three frame strokes), centred on the frame's centre line; the gap between the mark and the name is one handle width (64 units).
- **Clear space.** Keep at least one handle width (a quarter of the mark's width) free on every side of the mark or the lockup.
- **Minimum size.** Mark 16 px on screen, 4 mm in print. Horizontal lockup 20 px tall on screen, 6 mm in print. Below that, use the mark alone.

## Do

- Use the supplied files unchanged and scale them proportionally.
- Use the mono files when only one colour is available, and the reversed files on dark backgrounds.
- Give the mark a plain background with enough contrast.

## Do not

- Recolour the frame and the handle in other colours, add gradients, shadows, outlines or glows.
- Close the frame, move the handle to another corner, round the corners or change the stroke.
- Rotate, skew, mirror or stretch the mark.
- Rearrange the mark and the name or set the name in another typeface.
- Put the mark in a container other than the app icon tile.

## Trademark

No trademark search has been made. Before the name and the mark are used commercially, search the relevant trademark registers and run a reverse image search.
