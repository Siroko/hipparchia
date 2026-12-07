# Hipparchia

Hipparchia is an experimental Creative Coding framework inspired by Processing, built with tight limitations in mind, written in Rust by me, Tim Rodenbröker. It started as a bold experiment and turned out to work quite well.

I am not a Rust developer but I deeply resonate with it's aesthetics and it's low level character.

Hipparchia is one of the very few known female philosophers from ancient greece. She was following the school of the cynics, which advocated for radical minimalism, life within constraints and ascetism. The hipparchia framework experimentally translates a few of these ideas into Creative Coding: it is limited to 2d, basic geometry and images, the gif format, 128 colors plus one spot color and 128KB of final file size. I hope to make it one day my teaching framework when giving workshops circling around the 128KB framework.

I've built the foundation for this project as careful as I could with the help of Mistral Vibe in late 2026. I am aware if the contradiction.

Thanks for reading!

For long, Creative Coding frameworks have been following the philosophy of "Low Threshold, High Ceiling, Wide Walls", which translates to a low learning curve and many preferably many possibilities. In other words: Most Creative Coding frameworks reduce friction and lower the entry. Hipparchia keeps the entry step a little bit higher, with the benefit of learning the foundations of Rust and also applies a set of limits. This has many reasons. Hipparchia is not aiming to become an alternative to a highly versatile tool like Processing, it is simply not made to be versatile, it is made to be a great framework to develop works for the 128KB framework.

## Docs

https://tim-rodenbroeker.github.io/Hipparchia/

## Quickstart

```bash
cargo run --example rectangle    # opens the sketch window (zoom 4 -> 512x512)
cargo run --example save_gif     # window + writes save_gif-1.gif (128x128)

# or run any sketch by name with the CLI binary:
cargo run --bin hipparchia -- rectangle
cargo run --bin hipparchia -- --list   # all sketches
# after `cargo install --path .` simply: hipparchia rectangle
```

See `examples/` for all sketches (`cargo run --example <name>`).
