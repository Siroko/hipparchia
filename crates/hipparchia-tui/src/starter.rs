use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Default starter sketch using the standard Hipparchia API.
pub const DEFAULT_SKETCH_SOURCE: &str = r#"use hipparchia::prelude::*;

struct MySketch;

impl Sketch for MySketch {
    fn setup(&mut self, h: &mut Context) {
        h.size(128, 128);
        h.zoom(4.0);
    }

    fn draw(&mut self, h: &mut Context) {
        h.background(120);
        h.no_stroke();
        h.fill(0);
        let t = (h.frame_count as f32) * 0.08;
        let x = 64.0 + cos(t) * 34.0;
        let y = 64.0 + sin(t) * 34.0;
        h.circle(x, y, 24.0);
    }
}

fn main() {
    hipparchia::run(MySketch);
}
"#;

/// Returns the user's "My sketches" directory, shared with `hipparchia-editor`.
pub fn my_sketches_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("hipparchia-editor")
        .join("sketches")
}

/// Ensures the default writable sketch exists in "My sketches" and returns its path.
pub fn ensure_default_sketch_file() -> io::Result<PathBuf> {
    let base = my_sketches_dir();
    fs::create_dir_all(&base)?;
    let path = base.join("untitled.rs");
    if !path.exists() {
        fs::write(&path, DEFAULT_SKETCH_SOURCE)?;
    }
    Ok(path)
}

/// Creates a new uniquely named sketch (`sketch_1.rs`, `sketch_2.rs`, ...) in `dir`
/// populated with [`DEFAULT_SKETCH_SOURCE`].
pub fn create_new_sketch_in(dir: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    for idx in 1..10_000u32 {
        let candidate = dir.join(format!("sketch_{idx}.rs"));
        if !candidate.exists() {
            fs::write(&candidate, DEFAULT_SKETCH_SOURCE)?;
            return Ok(candidate);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique sketch filename",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_unique_sequential_sketches() {
        let dir = tempfile::tempdir().expect("tempdir");
        let first = create_new_sketch_in(dir.path()).expect("first");
        let second = create_new_sketch_in(dir.path()).expect("second");
        assert_eq!(first.file_name().unwrap(), "sketch_1.rs");
        assert_eq!(second.file_name().unwrap(), "sketch_2.rs");
        assert_eq!(
            fs::read_to_string(&first).expect("read"),
            DEFAULT_SKETCH_SOURCE
        );
    }
}
