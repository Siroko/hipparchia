---
category: "GIF export"
example_gif: "/gifs/ref/save_gif.gif"
title: "save_gif"
description: "Record the next frames at fps as an animated GIF, named after the sketch with a running suffix: sketch-1.gif, sketch-2.gif, ... Call once in setup."
arguments:
  - name: fps
    typ: u16
    desc: "frames per second"
  - name: frames
    typ: u64
    desc: "number of frames"
  - name: mode
    typ: GifMode
    desc: "EveryFrame records every frame; OnKey records a frame only when \"s\" is pressed in the window (headless: every frame)"
---
