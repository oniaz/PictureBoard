<p align="center"><img src="app-icon.png" width="140" alt="PictureBoard icon"></p>

# PictureBoard

A simple scrapbook for your screen: drop in pictures, add text, shapes and marker scribbles, then share the result.

**[Try it online](https://oniaz.github.io/PictureBoard/)** · **[Download for macOS](https://github.com/oniaz/PictureBoard/releases)** (macOS 12.3 Monterey or later)

Try the online version before installing, or just keep using it.

## Online or Mac app?
Both have the same editing tools. These are **only in the Mac app**:

- Dragging the finished picture straight to your desktop or a chat
- The menu bar (File, Edit, Window)
- Opening pictures and projects by dropping them on the Dock icon
- Choosing where each export is saved (online, it goes to your browser's downloads)

Online, **Copy image** depends on what your browser allows, and your board is saved only in that browser. The app is designed for desktop screens, so phones are cramped.

### Install the online version as an app
No Mac? Open the [online version](https://oniaz.github.io/PictureBoard/), then:
- **Chrome or Edge:** click the install icon in the address bar.
- **Safari on Mac:** File → Add to Dock.
- **iPhone or iPad:** Share → Add to Home Screen.

It works offline after you've opened it once. Some fonts need a connection the first time.

## Installing the Mac app
PictureBoard isn't notarized by Apple, so macOS warns you the first time.

1. Open the `.dmg` and drag PictureBoard into **Applications**.
2. Open it once and close the warning.
3. Go to **System Settings → Privacy & Security** and click **Open Anyway**. On Monterey, right-click the app and choose **Open**.

## Quick start
1. Click **+**, drop files onto the window, or paste with **Command + V**.
2. Drag a picture from the bottom strip onto the board.
3. Pick a tool on the left. Its options appear at the top.
4. Use **Export PNG** or **Copy image** to share it.

Press **?** in the app for the full guide.

## Features
- **Pictures:** resize, rotate, crop, round corners, borders, eraser and blur.
- **Draw and write:** brush, highlighter, text, arrows, shapes and emoji.
- **Arrange:** multi-select, duplicate, reorder and alignment guides.
- **Zoom:** slider, pinch, or Command + scroll.
- **Background:** color, picture or transparent, at any size up to 4000 px.
- **Yours:** 13 languages, several themes, and hide tools you don't need.

## Shortcuts
| Keys | Action |
|---|---|
| S, B, H, T | Select, Brush, Highlighter, Text |
| A, R, C, E, G | Arrow, Rectangle, Circle, Emoji, Background |
| U, X | Blur, Eraser (select a picture first) |
| Arrow keys | Move 1 px (with Shift, 10 px) |
| Command + Z, Shift + Command + Z | Undo, Redo |
| Command + D | Duplicate |
| Z | Zoom tool; press again to switch between zoom in and out |
| Command + plus, minus, 0 | Zoom in, out, reset |
| Command + O, S, E, I (Mac app) | Open, Save, Export, Import |

## Saving
Your board saves automatically. **Save project** makes an editable `.json` file, and **Export PNG** makes the finished picture.

> **Privacy:** project files and autosave keep the original pictures, including blurred or erased areas. Don't share a project file that contains private information.

## Build it yourself
Install the Xcode command line tools (`xcode-select --install`), [Rust](https://rustup.rs) and [Node.js](https://nodejs.org), then:

```sh
npm install
npm run dev
npm run build
# one app for Apple Silicon and Intel:
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build -- --target universal-apple-darwin
```

The app's code is in `src/`, which is also what the online version serves.

## Feedback
[Open an issue](https://github.com/oniaz/PictureBoard/issues).
