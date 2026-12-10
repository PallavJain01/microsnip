# MicroSnip

A tiny, lightweight Windows screenshot utility built with Rust and AutoHotkey v2.

Press **Win + Shift + S** to capture your primary monitor, select a rectangular region, and copy it directly to your clipboard.

## Features

- Captures the primary monitor.
- Simple rectangular region selection.
- Copies the selected area directly to the clipboard.
- No temporary files.
- No editor, extra modes, or unnecessary features.
- Lightweight: the Rust executable runs only when capturing.

## Requirements

- Windows
- [AutoHotkey v2](https://www.autohotkey.com/)
- Rust (only if building from source)

## Usage

1. Run `microsnip.ahk`.
2. Press **Win + Shift + S**.
3. Click and drag to select a region.
4. Release the mouse button to copy the selection.
5. Paste it wherever you need it.

Press **Esc** to cancel a selection.

## Build

Build the release executable from the project directory:

```bash
cargo build --release
```

The executable will be generated at:

```text
target/release/microsnip.exe
```

Keep the executable and autohotkey script in the same directory (or modify script for separate directory).

## Philosophy

MicroSnip does one thing and stays out of the way.

No bloated interface. No background screenshot service. Just a hotkey, a selection, and your clipboard.


## License
[MIT](./LICENSE)
