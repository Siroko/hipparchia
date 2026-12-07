---
category: "Images"
example_gif: "/gifs/ref/image.gif"
title: "image"
description: "Draw an image file (PNG/JPG/GIF/...) at (x, y) at its natural pixel size, converted to grayscale (128 gray levels) at load — Processing's image(img, x, y). Loaded and cached on first use; the current transform applies."
arguments:
  - name: path
    typ: &str
    desc: "image file path, decoded with the image crate"
  - name: x
    typ: f32
    desc: "left edge in canvas coordinates"
  - name: y
    typ: f32
    desc: "top edge in canvas coordinates"
---
