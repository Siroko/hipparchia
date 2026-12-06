---
category: "Setup & lifecycle"
title: "run_headless"
description: "Headless run (no window, for CI/export): records a GIF using the sketch's save_gif_to config if present, else the given defaults."
returns: "Result<(), String>"
arguments:
  - name: sketch
    typ: Sketch
    desc: "the sketch to run"
  - name: default_path
    typ: &str
    desc: "fallback GIF path, e.g. out.gif"
  - name: default_fps
    typ: u16
    desc: "fallback fps"
  - name: default_frames
    typ: u64
    desc: "fallback frame count"
---
