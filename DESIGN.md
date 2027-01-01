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

## Motion

- Whatever appears, moves or goes does so in about a quarter of a second, without bouncing. On the Mac it starts at full speed and eases out, so a click is answered at once. Reduced motion in the system settings turns this off.
- Android: opening a page slides it in slightly from the right while it fades in, and back does the reverse. A dropped row glides from under the finger to its place.
- Mac: pages fade into each other. The history list slides in from the right as the sidebar leaves to the left, and Done does the reverse. Dialogs and panels fade in and grow very slightly.
- On both, rows glide to their new places when a folder opens or a page is added, moved or deleted.
- Typing, search results and ink are always instant.

## Colours and type

- The colour names in the mockup are the names to use in code. `core` holds the values once for both apps.
- Instrument Sans is bundled with both apps (SIL Open Font License). Code stays monospaced. Caveat in the mockup only stands in for handwriting.

## Page list

- Note: its name, with its first line below in faint, cut to one line.
- Whiteboard: its name, with a small picture of the whole drawing on the right, ink on a rounded tile with a thin border.
- No icons and no dividers.
- Page names are unique, so links are never ambiguous: a second "Plan" becomes "Plan 2".
- Mac: "+ Note" and "+ Whiteboard" sit at the bottom, and folders are made from the File menu.
- Android: one round "+" sits at the bottom right, beside the search field. It opens a sheet to choose a note, a whiteboard, a folder, sync or export.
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

## Sync

- Mac: File, then "Sync with Another Device…". Android: "+", then "Sync". Both are dialogs or sheets like the others.
- Once sync is on, the Mac shows a code to scan on the phone, and both show the recovery key. The code is always black on white so that cameras can read it.
- Changes from the other device appear in place, without moving the caret. Being offline shows nothing: changes wait and are sent later.

## History

- A page's context menu on the Mac, or its sheet on Android, has "History". On the Mac it is also in the File menu.
- It lists when the page was edited, newest first from the top on the Mac and from the bottom on Android. Edits within ten minutes are one version. Edits from before times were saved are together under "Earlier".
- Mac: the list takes the place of the sidebar and the chosen version shows in the page area. Android: tapping a time opens that version, and back returns to the list.
- Old versions can be read but not changed. "Restore" is page on ink, at the bottom. Restoring is itself an edit, so it can be undone from the history.

## Export

- Mac: File, then "Export as Markdown…". It saves a folder with the day's date and shows it in Finder. Android: "+", then "Export as Markdown". It saves a zip with the day's date.
- One page: "Share" in its context menu or sheet, and "Share Page…" in the File menu, open the system's share menu with its Markdown file, and its drawing if it has one.
- Every page becomes a Markdown file, in the same folders. Drawings are pictures beside it, black on white, shown at the end of the page. Recently deleted pages are left out.
- Links keep working in apps that follow `[[name]]`. A name that cannot be a file name is changed, and the links to it with it.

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

- A note shows its name, then its text. Ink can go anywhere on the page: over the text, in the margins, below the last line. It never changes the layout of the text.
- A faint scribble at the bottom right switches the pen on and off. With the pen off, a finger or click only scrolls and types. With the pen on, one finger only draws; on Android two fingers scroll the note and a two-finger tap undoes.
- While the pen is on, the scribble is page on ink and ends the bar of whiteboard tools. It widens into the bar and back.
- Ink belongs to the line it was drawn by, or to the last line when drawn below it, and stays beside that line when text is added above it or wraps differently. Ink drawn on a wider screen shrinks to fit.
- On the Mac the text of a note has a fixed width.
- The caret is as tall as the letters.
- Whiteboard tools float at the bottom centre in a rounded bar: pen, eraser, select, undo, redo, as thin line icons. The active tool has the selected colour behind it.
- Select: drawing a loop around ink, or tapping a stroke, selects it. A dashed faint box shows the selection, and dragging it moves the ink. Tapping elsewhere or changing tool lets go.
- Mac pointers: a pen for the pen, a circle as large as what the eraser removes, a lasso for select, and a hand over a selection that can be moved.
- Strokes use ink on page. The feel of drawing does not change.

## Android

Touch does not work on the top centimetre of the owner's phone. Every control sits at the bottom, and text at the top can be scrolled into reach.

## Icon

[design/icon.svg](design/icon.svg): a black notebook with its elastic band, on white. It is the same in light and dark. The platform cuts the corners. For Android's themed icon, use the notebook alone.
