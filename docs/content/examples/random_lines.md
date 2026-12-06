---
title: "Random Lines (Processing port)"
description: "Port of a Processing sketch: each frame draws a random filled circle and two random lines of different weight."
weight: 4
gif: "/gifs/random_lines.gif"
gif_name: "random_lines-1.gif"
name: "random_lines"
run: "cargo run --example random_lines"
cascade:
  type: examples
---
Porting notes: size(900, 900) is clamped to 128x128 for the GIF, zoom(900/128) keeps the 900x900 preview; hex colors map to gray levels.
