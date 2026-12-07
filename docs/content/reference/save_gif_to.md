---
category: "GIF export"
example_gif: "/gifs/ref/save_gif_to.gif"
title: "save_gif_to"
description: "Like save_gif, but with an explicit output path (no auto suffix)."
returns: "std::io::Result<()>"
arguments:
  - name: path
    typ: &str
    desc: "output file path"
  - name: fps
    typ: u16
    desc: "frames per second"
  - name: frames
    typ: u64
    desc: "number of frames"
  - name: mode
    typ: GifMode
    desc: "EveryFrame or OnKey (\"s\" key in the window)"
---
