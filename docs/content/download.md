---
title: "Download"
description: "Hipparchia v0.1.0 source code from the GitHub release (zip / tar.gz)."
---

- [Release v0.1.0](https://github.com/timrodenbroeker/hipparchia/releases/tag/v0.1.0) — zip / tar.gz
- [All releases](https://github.com/timrodenbroeker/hipparchia/releases)

Prefer git? Clone and run an example — see [Getting Started](/getting-started/):

```bash
git clone https://github.com/timrodenbroeker/hipparchia.git
cd hipparchia
cargo run --example rectangle
```

## Requirements

- Rust toolchain (cargo) — sketches are compiled `.rs` files
- A display for the sketch window; WebGPU-capable graphics stack (Vulkan/GL) —
  without a GPU, wgpu falls back to a software adapter (e.g. Lavapipe)
