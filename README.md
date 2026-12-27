# Picture board

A minimal drag-and-drop board for arranging and marking up pictures. It runs in a browser from a single file, `picture-board.html`.

## Getting started
1. Open `picture-board.html` in your browser.
2. Click **+** in the bottom strip, or drop image files onto the window.
3. Drag a picture onto the board, or click it.
4. Use the tools on the left. Their options appear in the top bar.
5. Export the finished picture with **Export PNG**.

## Help and first-time tour
- A short tour runs the first time you open the app. You can skip it.
- The **?** button at the bottom of the sidebar explains the app. Replay the tour from there, and close the window with **×**.
- The tour and help are available in all 13 languages. Versions other than English are shorter.

## Sidebar tools
| Tool | What it does |
|---|---|
| Select | Select, move, resize and rotate items |
| Brush | Freehand drawing, with an eraser for brush and highlighter strokes |
| Highlighter | Wide, see-through strokes with their own remembered color |
| Text | Multi-line text, edited directly on the board |
| Arrow | Heads at the end, start, both or none; solid or dashed |
| Rectangle | Filled or outlined, dotted outline, rounded corners |
| Circle | Filled or outlined, dotted outline |
| Emoji | A picker of emoji for marking up pictures |
| Background | Solid color, picture or transparent; board size |
| Settings | Language, theme, fonts and which tools are shown |

The arrow, rectangle and circle tools stay selected after drawing, so you can draw several in a row. Drag the handles of the one you just made to adjust it.

## Working with items
- **Select several:** drag a box from an empty spot, or Shift-click. Move, recolor, duplicate, reorder or delete them together.
- **Resize:** drag a corner, or an arrow’s end. Pictures keep their proportions unless you hold Shift.
- **Rotate:** drag the round arrow handle. Hold Shift for 15° steps.
- **Reorder:** bring forward or send backward, one step at a time.
- **Duplicate and delete:** use the top bar or the keyboard.
- **Color:** preset swatches, custom color and eyedropper.
- **Opacity and thickness:** sliders in the top bar.
- **Guides:** lines appear when edges or centers align while you draw, move or resize. Angles snap near every 45°. Rotated items do not show resize guides.
- **Details:** size, angle, color code, opacity, corner roundness and line or border thickness show below the board.
- **Values:** opacity, roundness, thickness and the color code also show next to their controls.
- **Narrow windows:** options that do not fit move into the **More (⋯)** menu.

## Pictures
- Crop, round the corners (square by default), and add a border around the outside with its own color and eyedropper.
- Large pictures are scaled to fit the board when added. You can enlarge them afterwards.

## Text
- Double-click text to edit it. Enter starts a new line. Click away, press Escape or Command + Enter to finish.
- Font and size menus, bold, italic, underline and strikethrough. Styles apply to the whole text box.
- The font menu is grouped by writing system: Latin, Arabic, Chinese, Japanese, Korean, Hindi and Russian, plus System.

## Background and board size
- Color, picture or transparent. Reset returns to white.
- A background picture can **Fill**, **Fit** or **Stretch**.
- Set the board size by typing width and height, or by dragging its corner handle.
- **Match image size** takes the background picture’s proportions (up to 4000 px). **Fit window** follows the window again.

## Saving and exporting
| Action | Result |
|---|---|
| Autosave | Keeps the current board and imported pictures in this browser |
| Save project | Downloads an editable `.json` file |
| Open project | Loads a saved `.json` file |
| Export PNG | Downloads the finished, flat picture |

Undo, redo and clear board (with a warning) sit beside these. Undo history is not kept after closing.

## Settings
- **Languages:** English, Arabic, French, Spanish, German, Chinese, Italian, Portuguese, Russian, Japanese, Korean, Turkish, Hindi.
- **Themes:** System, Light, Dark, Sand, Sage, Ocean, Midnight, Plum, Blush.
- **Font options:** choose which writing systems appear in the font menu.
- **Show tools:** a grouped checklist that can hide alignment guides, angle snapping, shape details, color palette, opacity, eyedropper, image cropping, border, corner roundness, layer order, duplicate, dashed lines, font menus, text styles, open project and save project.
- **About:** version number, **Report a problem** (GitHub issues) and **Check for updates** (GitHub releases).

## Keyboard shortcuts
On Windows and Linux, use Control instead of Command.

| Keys | Action |
|---|---|
| Delete or Backspace | Delete the selection |
| Command + Z | Undo |
| Command + Shift + Z | Redo |
| Command + D | Duplicate |
| Control + Command + Space | Mac emoji keyboard, while editing text |

## Good to know
- Fonts other than the system ones need an internet connection.
- Autosave can be lost if browser data is cleared, so save a project for work you care about.

