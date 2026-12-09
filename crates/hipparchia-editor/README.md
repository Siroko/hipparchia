# hipparchia-editor

Desktop editor for [Hipparchia](https://github.com/Siroko/hipparchia) sketches: side-by-side code editor and live WebAssembly preview built in Rust with `eframe`/`egui`.

## Prerequisites

- Rust toolchain (`cargo` and `rustc`) with the `wasm32-unknown-unknown` target installed:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

## Running

From the workspace root:

```bash
# Open the default starter sketch
cargo run -p hipparchia-editor

# Open an existing sketch file
cargo run -p hipparchia-editor -- examples/dither.rs
```

## Features

- **Three-section sidebar**: browse all bundled read-only framework **Examples** (with image assets resolved and one-click Duplicate into My Sketches), create sketches from the 5 starter **Templates** (`docs/content/boilerplates.md`), and manage your own remembered **My Sketches** folder.
- **Rust syntax highlighting & line numbers**: `syntect`-powered Rust highlighting in the code pane with an aligned line-number gutter.
- **Inline compiler diagnostics**: parses Cargo's JSON diagnostics to mark error and warning lines in the gutter with hover tooltips, underline offending spans, and list clickable problems in the output panel that jump straight to the line. Keeps the last working sketch running when a build fails.
- **Live reload on save**: compiles sketches on save (`Cmd+S` / `Ctrl+S`) or external disk changes to `wasm32-unknown-unknown` in a per-sketch Cargo project sharing a warm target cache directory, then runs them inside an embedded `wasmtime` host (`hipparchia-host`).
- **Loop playback & transport controls**: Play/Pause, Restart, single-frame Step, frame counter, live FPS readout, and a **Loop** toggle (on by default) that seamlessly restarts from `setup()` and frame 1 when a sketch reaches `dur()` or calls `exit()`.
- **GIF export with 128 KB budget preview**: Export GIF uses the sketch's `save_gif` settings (or editable FPS/Frames fields when none are set) via `SketchRunner::export_gif`, records the sketch's frames once (unaffected by preview looping), and opens an animated preview showing the file size against Hipparchia's 128 KB budget (green under, red over).
- **Centralized toolchain resolver**: `src/toolchain.rs` (with `HIPPARCHIA_TOOLCHAIN_DIR` and `<exe_dir>/toolchain` overrides) ready for Phase 3 bundled toolchains.
