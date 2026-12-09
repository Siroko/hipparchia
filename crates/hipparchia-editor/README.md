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

## Features (Phase 1)

- Side-by-side split view: editable monospace sketch code on the left, live nearest-neighbour scaled render on the right.
- Live reload on save (`Cmd+S` / `Ctrl+S`) and on external file modifications via a cross-platform file watcher.
- Compiles sketches to `wasm32-unknown-unknown` in a per-sketch Cargo project sharing a warm target cache directory, then runs them inside an embedded `wasmtime` host (`hipparchia-host`).
- Keeps the last working sketch running if a build fails and displays raw compiler output and runtime errors in the bottom console panel.
- Playback controls: Play/Pause, Restart, single-frame Step, frame counter, and live FPS readout.
- Centralized toolchain resolver (`src/toolchain.rs`, with `HIPPARCHIA_TOOLCHAIN_DIR` override) ready for Phase 3 bundled toolchains.
