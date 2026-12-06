//! GIF recording on the [`Context`]: `save_gif`/`save_gif_to` start a recording,
//! the runner feeds one RGBA frame at a time via `record_gif_frame`.

use crate::context::Context;

/// State of an active GIF recording started with [`Context::save_gif`].
/// The encoder is created lazily on the first frame so the GIF size follows
/// the canvas size at draw time, not at `save_gif` time.
pub(crate) struct GifRecording {
    /// Output file path.
    pub path: String,
    /// Frames per second (frame delay is stored in 10 ms units).
    pub fps: u16,
    /// Frames left to record; the recording ends when this reaches 0.
    pub remaining: u64,
    /// File writer, handed to the encoder on the first frame.
    writer: Option<std::io::BufWriter<std::fs::File>>,
    /// GIF encoder, created on the first recorded frame.
    encoder: Option<gif::Encoder<std::io::BufWriter<std::fs::File>>>,
}

impl Context {
    /// Record the next `frames` frames as an animated GIF at `fps` frames per
    /// second, saved to `sketch.gif` in the working directory. Call once,
    /// typically in `setup`. The file is finished once all frames are recorded.
    pub fn save_gif(&mut self, fps: u16, frames: u64) {
        if let Err(e) = self.save_gif_to("sketch.gif", fps, frames) {
            eprintln!("save_gif: {e}");
        }
    }

    /// Like [`Context::save_gif`], but with an explicit output path.
    pub fn save_gif_to(&mut self, path: &str, fps: u16, frames: u64) -> std::io::Result<()> {
        let file = std::fs::File::create(path)?;
        self.gif = Some(GifRecording {
            path: path.to_string(),
            fps: fps.max(1),
            remaining: frames,
            writer: Some(std::io::BufWriter::new(file)),
            encoder: None,
        });
        Ok(())
    }

    /// Whether a GIF recording is currently active.
    pub fn is_recording_gif(&self) -> bool {
        self.gif.is_some()
    }

    pub(crate) fn gif_path(&self) -> Option<String> {
        self.gif.as_ref().map(|g| g.path.clone())
    }

    /// Encode one rendered frame (RGBA8) into the GIF. Returns `true` when the
    /// last frame was written and the file is finished.
    pub(crate) fn record_gif_frame(&mut self, width: u32, height: u32, rgba: &[u8]) -> bool {
        if self.gif.is_none() {
            return false;
        }
        let finished = {
            let rec = self.gif.as_mut().unwrap();
            if rec.encoder.is_none() {
                let writer = rec.writer.take().expect("gif writer missing");
                let mut encoder = match gif::Encoder::new(writer, width as u16, height as u16, &[]) {
                    Ok(e) => e,
                    Err(e) => {
                        eprintln!("save_gif: cannot create encoder: {e}");
                        self.gif = None;
                        return true;
                    }
                };
                let _ = encoder.set_repeat(gif::Repeat::Infinite);
                rec.encoder = Some(encoder);
            }
            // quantize RGBA to a local palette (NeuQuant) and build the frame
            let mut pixels = rgba.to_vec();
            let mut frame = gif::Frame::from_rgba(width as u16, height as u16, &mut pixels);
            // GIF delay is in 10 ms units: round(100 / fps), at least 1
            frame.delay = ((100 + rec.fps as u32 / 2) / rec.fps as u32).max(1) as u16;
            frame.dispose = gif::DisposalMethod::Any;
            if let Some(encoder) = &mut rec.encoder {
                if let Err(e) = encoder.write_frame(&frame) {
                    eprintln!("save_gif: write_frame failed: {e}");
                }
            }
            rec.remaining = rec.remaining.saturating_sub(1);
            rec.remaining == 0
        };
        if finished {
            // dropping the encoder writes the GIF trailer and closes the file
            self.gif = None;
        }
        finished
    }
}
