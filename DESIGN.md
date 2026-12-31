# Design

Quiet, almost invisible. The owner chose everything here; ask before changing or adding to it.

![The whole design, light then dark](design/mockup.png)

[design/mockup.html](design/mockup.html) is the reference for every colour, size and spacing: its CSS pixels are points on the Mac and dp or sp on Android. This file only says what the mockup cannot show. After editing the mockup, take the picture again.

## Principles

1. Black, white and grey only. The single exception is blue, which always means "this link leaves Calepin".
2. Notes are text, whiteboards are pictures. That difference, not an icon or a colour, tells them apart in the page list.
3. Same look on both platforms: own colours, typeface, icons and controls, not the system or Material defaults. Behaviour stays native: menus, shortcuts, gestures, text selection.
4. Controls are few and faint. Nothing decorates.
5. Light and dark follow the system. Black and white swap; nothing else changes.

## Colours and type

- The colour names in the mockup are the names to use in code. `core` holds the values once for both apps.
- Instrument Sans is bundled with both apps (SIL Open Font License). Code stays monospaced. Caveat in the mockup only stands in for handwriting.

## Page list

- Note: its name, with its first line below in faint, cut to one line.
- Whiteboard: its name, with a small picture of the whole drawing on the right, ink on a rounded tile with a thin border.
- No icons and no dividers.
- Page names are unique, so links are never ambiguous: a second "Plan" becomes "Plan 2".
- Mac: "+ Note" and "+ Whiteboard" sit at the bottom, and folders are made from the File menu.
- Android: one round "+" sits at the bottom right, beside the search field. It opens a sheet to choose a note, a whiteboard or a folder.
- Folder: its name in bold, with its page count in faint on the right. It opens in place, with its contents just below it, indented by 20 on Android and 14 on the Mac. Folders can hold folders and come before pages.
- "Recently deleted", in faint, ends the list when it holds something, and opens in place like a folder.
- Actions on a row are in its context menu on the Mac, and in a sheet at the bottom after a long press on Android.
- Dragging a row onto a folder, or onto anything in it, moves it there; dropping it among the pages outside folders takes it out. The folder it would land in has the selected colour. The dragged row is a card on the page colour with a thin border. On Android a short hold of 200 ms starts the drag, and the card shrinks slightly and stays under the finger.
- Deleting asks first only when a folder takes pages with it, or when it is forever.

## Search

- Search covers the names of all pages and the text of notes, and ignores case and accents. Pages whose name matches come first. A note shows the line that matches.
- Mac: ⌘K or the magnifier at the top right of the sidebar opens a floating panel.
- Android: a search field sits at the bottom, beside "+", and stays just above the keyboard while typing. The list stays until something is typed, so opening search is instant.

## Dialogs

A floating panel on the page colour, over a dimmed window. The main button is page on ink and Cancel is ink on the selected colour, never red. Android uses its native dialog shape in the same colours.

## Links in notes

The symbols stay visible in all of them.

- Web link: blue text, no background.
- Link to a note: ink on the note link colour.
- Link to a whiteboard: page colour on ink, so white on black in light mode.

Both backgrounds have slightly rounded corners and must stay obvious in dark mode.

- Typing `[[` suggests pages, found like in Search, in a floating panel: below the link on the Mac, above the keyboard on Android.
- A click or tap opens the link. On Android, back always returns to the list.
- A name that matches no page stays plain text. Renaming a page updates the links to it.

## Notes and whiteboards

- A note shows its name, then its text. Sketches sit between paragraphs on the page itself, without a frame.
- A faint scribble at the bottom right switches the pen on and off. With the pen off, a finger or click only scrolls and types, and sketches are pictures. With the pen on, one finger only draws; on Android two fingers scroll the note and a two-finger tap undoes.
- While the pen is on, the scribble is page on ink and ends the bar of whiteboard tools, and every sketch has a thin border in the symbol colour. Tapping the text starts a sketch below that line. A note without a sketch gets one below the line being written. Sketches left blank disappear when the pen goes off.
- A sketch is as wide as the text and grows downwards while drawing, never shrinking under the hand. One drawn on a wider screen shrinks to fit.
- Nothing about a sketch jumps: the scribble widens into the bar, borders fade, and a sketch opens, grows and folds away while the text below slides, all in about a third of a second.
- The caret is as tall as the letters and never sits beside a sketch. Deleting next to a sketch first selects it, with an ink border; deleting again removes it.
- Whiteboard tools float at the bottom centre in a rounded bar: pen, eraser, undo, redo, as thin line icons. The active tool has the selected colour behind it.
- Strokes use ink on page. The feel of drawing does not change.

## Android

Touch does not work on the top centimetre of the owner's phone. Every control sits at the bottom, and text at the top can be scrolled into reach.

## Icon

[design/icon.svg](design/icon.svg): a black notebook with its elastic band, on white. It is the same in light and dark. The platform cuts the corners. For Android's themed icon, use the notebook alone.
