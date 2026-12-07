---
title: "Download"
description: "Get Hipparchia v0.1.0: install the hipparchia CLI binary with cargo, clone the repo, or grab the source from the GitHub release."
---

## Install the CLI binary (v0.1.0)

```bash
cargo install --git https://github.com/timrodenbroeker/hipparchia.git --tag v0.1.0
hipparchia --list      # all sketches
hipparchia rectangle   # run one
```

## Clone the repo and run an example

```bash
git clone https://github.com/timrodenbroeker/hipparchia.git
cd hipparchia
cargo run --example rectangle
```

## Source code

- [Release v0.1.0](https://github.com/timrodenbroeker/hipparchia/releases/tag/v0.1.0) (zip / tar.gz)
- [All releases](https://github.com/timrodenbroeker/hipparchia/releases)

## Requirements

- A display for the sketch window; WebGPU-capable graphics stack (Vulkan/GL) —
  without a GPU, wgpu falls back to a software adapter (e.g. Lavapipe)
- Rust toolchain (cargo) only if you build from source or want to compile your
  own sketches — the `hipparchia` binary itself runs without Rust
