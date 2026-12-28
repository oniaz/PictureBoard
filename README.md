# PictureBoard

A simple scrapbook for your screen. Drop in pictures, move them around, add text, shapes, stickers and marker scribbles, then export or drag the result wherever you need it.

## Download
Get the latest `.dmg` from [Releases](https://github.com/oniaz/PictureBoard/releases).

- **macOS:** 12.3 (Monterey) or later.

### First launch
PictureBoard is not notarized by Apple, so macOS will warn you the first time.

1. Open the `.dmg` and drag PictureBoard into **Applications**.
2. Open it once and close the warning.
3. Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway**.

On macOS Monterey, right-click the app and choose **Open** instead.

## Quick start
1. Click **+** to add pictures, drop files onto the window, or paste with **Command + V**.
2. Drag a picture from the bottom strip onto the board.
3. Pick a tool on the left. Its options appear at the top.
4. Use **Export PNG**, **Copy image** or **Drag out** to share it.

Press **?** in the app for the full guide.

## What you can do
- **Pictures:** move, resize, rotate, crop, round corners, add borders, erase parts and blur private details.
- **Draw and write:** brush, highlighter, text with many fonts, arrows, rectangles, circles and emoji.
- **Arrange:** select several items, duplicate, reorder, nudge with arrow keys and line things up with guides.
- **Background:** solid color, picture or transparent, with a custom board size.
- **Make it yours:** 13 languages, several themes, and hide any tools you don't need.

## Shortcuts
| Key | Action |
|---|---|
| S, B, H, T | Select, Brush, Highlighter, Text |
| A, R, C, E, G | Arrow, Rectangle, Circle, Emoji, Background |
| U, X | Blur, Eraser (select a picture first) |
| Arrow keys | Move 1 px (with Shift, 10 px) |
| Command + Z / Shift + Command + Z | Undo / Redo |
| Command + D | Duplicate |
| Command + O / S / E / I | Open project, Save project, Export, Import |

## Saving
- Your board is **saved automatically** on your computer.
- **Save project** makes an editable `.json` file you can reopen later.
- **Export PNG** makes the finished picture.

> **Privacy:** blurred and erased areas stay hidden in exported images, but project files and autosave keep the original pictures. Don't share a project file that contains private information.

## Build it yourself
You need the Xcode command line tools (`xcode-select --install`), [Rust](https://rustup.rs) and [Node.js](https://nodejs.org).

```sh
npm install
npm run dev     # try it
npm run build   # build for this Mac
```

To make one app for both Apple Silicon and Intel Macs:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build -- --target universal-apple-darwin
```

The result is in `src-tauri/target/universal-apple-darwin/release/bundle/`. The app itself lives in `src/index.html`.

## Feedback
Found a problem? [Open an issue](https://github.com/oniaz/PictureBoard/issues).