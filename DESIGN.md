# Design

Quiet, almost invisible. The owner chose everything here; ask before changing or adding to it. [Mockups](https://claude.ai/artifact/B7JsuUDXaUtKXiDn9zGPzE), private to the owner: list "Preview", links "Filled", icon "A".

## Principles

1. Black, white and grey only. The single exception is blue, which always means "this link leaves Calepin".
2. Notes are text, whiteboards are pictures. That difference, not an icon or a colour, tells them apart in the page list.
3. Same look on both platforms: own colours, typeface, icons and controls, not the system or Material defaults. Behaviour stays native: menus, shortcuts, gestures, text selection.
4. Controls are few and faint. Nothing decorates.
5. Light and dark follow the system. Black and white swap; nothing else changes.

## Colours

| Role | Light | Dark | Used for |
|---|---|---|---|
| page | `#ffffff` | `#161616` | notes, whiteboards, page list on Android |
| side | `#f6f6f6` | `#1d1d1d` | Mac sidebar, whiteboard pictures on Android |
| ink | `#1b1b1b` | `#ececec` | text, strokes, active icons |
| faint | `#6c6c6c` | `#9c9c9c` | first lines, inactive controls, ticked tasks |
| symbol | `#9a9a9a` | `#727272` | Markdown symbols |
| line | `#e7e7e7` | `#2c2c2c` | thin borders |
| selected | `#e9e9e9` | `#2d2d2d` | selected page on the Mac, active tool |
| note link | `#d6d6d6` | `#4a4a4a` | background of links to notes |
| web link | `#2453f0` | `#8fa9ff` | web links, nothing else |

`core` should hold these values once for both apps. When it does, delete this table.

## Type

Instrument Sans everywhere, bundled with both apps (SIL Open Font License). Code stays monospaced.

| | Android | Mac |
|---|---|---|
| Name in the page list | 22 medium | 14 medium |
| First line in the page list | 14 regular | 12 regular |
| Name above a page | 28 semibold | 28 semibold |
| Note text | 17 regular | 16 regular |

## Page list

- Note: its name, with its first line below in faint, cut to one line.
- Whiteboard: its name, with a small picture of the whole drawing on the right, ink on a rounded tile with a thin border. 84 × 56 on Android, 46 × 32 on the Mac.
- No icons and no dividers.
- "+ Note" and "+ Whiteboard" sit at the bottom on both platforms, in faint on Android.

## Links in notes

The symbols stay visible in all of them.

- Web link: blue text, no background.
- Link to a note: ink on the note link colour.
- Link to a whiteboard: page colour on ink, so white on black in light mode.

Both backgrounds have slightly rounded corners and must stay obvious in dark mode.

## Notes and whiteboards

- A note shows its name, then its text. Sketches sit between paragraphs on the page itself, without a frame.
- A faint scribble button at the bottom right adds a sketch.
- Whiteboard tools float at the bottom centre in a rounded bar: pen, eraser, undo, redo, as thin line icons. The active tool has the selected colour behind it.
- Strokes use ink on page. The feel of drawing does not change.

## Android

Touch does not work on the top centimetre of the owner's phone. Every control sits at the bottom, and text at the top can be scrolled into reach.

## Icon

[design/icon.svg](design/icon.svg): a black notebook with its elastic band, on white. It is the same in light and dark. The platform cuts the corners. For Android's themed icon, use the notebook alone.
