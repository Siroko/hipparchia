use crate::toolchain::{Toolchain, WASM_TARGET};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const HIPPARCHIA_GIT_URL: &str = "https://github.com/Siroko/hipparchia.git";
pub const HIPPARCHIA_GIT_BRANCH: &str = "main";
const SKETCH_CRATE_PREFIX: &str = "hipparchia_sketch_";

/// Source used for the `hipparchia-sketch` dependency in generated per-sketch
/// Cargo projects.
///
/// Defaults to the local workspace `crates/hipparchia-sketch` path when running
/// from the Hipparchia workspace, falling back to the `Siroko/hipparchia` `main`
/// git repository otherwise. Phase 3 installers can point this at bundled crate
/// sources via [`SketchCrateSource::LocalPath`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SketchCrateSource {
    LocalPath(PathBuf),
    Git { url: String, branch: String },
}

impl SketchCrateSource {
    /// Resolves `crates/hipparchia-sketch` from the surrounding workspace when
    /// running inside this repository, or falls back to [`Self::git_default`].
    pub fn discover() -> Self {
        if let Some(local) = discover_workspace_sketch_crate() {
            return Self::LocalPath(local);
        }
        Self::git_default()
    }

    pub fn git_default() -> Self {
        Self::Git {
            url: HIPPARCHIA_GIT_URL.to_string(),
            branch: HIPPARCHIA_GIT_BRANCH.to_string(),
        }
    }
}

/// Configuration for generating per-sketch Cargo build projects and caching
/// build artifacts in a warm shared target directory.
#[derive(Debug, Clone)]
pub struct CompilerConfig {
    pub cache_root: PathBuf,
    pub sketch_source: SketchCrateSource,
}

impl Default for CompilerConfig {
    fn default() -> Self {
        let cache_root = dirs::cache_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("hipparchia-editor");
        Self {
            cache_root,
            sketch_source: SketchCrateSource::discover(),
        }
    }
}

impl CompilerConfig {
    /// Warm shared `CARGO_TARGET_DIR` reused across all sketches.
    pub fn shared_target_dir(&self) -> PathBuf {
        self.cache_root.join("target")
    }

    /// Deterministic per-sketch Cargo project directory.
    pub fn sketch_project_dir(&self, sketch_path: &Path) -> PathBuf {
        let hash = stable_path_hash(sketch_path);
        self.cache_root
            .join("projects")
            .join(format!("{hash:016x}"))
    }
}

/// Request queued for the background compiler worker.
#[derive(Debug, Clone)]
pub struct BuildRequest {
    pub request_id: u64,
    pub sketch_path: PathBuf,
    pub assets_dir: PathBuf,
}

/// Outcome events emitted by [`BuildWorker`] back to the UI thread.
#[derive(Debug, Clone)]
pub enum BuildEvent {
    Started {
        request_id: u64,
        sketch_path: PathBuf,
    },
    Succeeded {
        request_id: u64,
        sketch_path: PathBuf,
        assets_dir: PathBuf,
        wasm_bytes: Vec<u8>,
        output: String,
        duration: Duration,
    },
    Failed {
        request_id: u64,
        sketch_path: PathBuf,
        summary: String,
        output: String,
        duration: Duration,
    },
}

struct WorkerQueue {
    pending: Option<BuildRequest>,
    shutdown: bool,
}

/// Single-threaded background compiler with latest-wins request coalescing.
/// Running one cargo invocation at a time avoids lock contention on the shared
/// warm target directory while ensuring every save builds the newest sketch.
pub struct BuildWorker {
    queue: Arc<(Mutex<WorkerQueue>, Condvar)>,
    next_id: Mutex<u64>,
    handle: Option<JoinHandle<()>>,
}

impl BuildWorker {
    pub fn spawn<F>(
        toolchain: Toolchain,
        config: CompilerConfig,
        event_tx: mpsc::Sender<BuildEvent>,
        on_event: F,
    ) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        let queue = Arc::new((
            Mutex::new(WorkerQueue {
                pending: None,
                shutdown: false,
            }),
            Condvar::new(),
        ));

        let queue_bg = Arc::clone(&queue);
        let on_event = Arc::new(on_event);

        let handle = thread::Builder::new()
            .name("hipparchia-compiler".into())
            .spawn(move || {
                worker_loop(toolchain, config, queue_bg, event_tx, on_event);
            })
            .expect("failed to spawn compiler worker thread");

        Self {
            queue,
            next_id: Mutex::new(1),
            handle: Some(handle),
        }
    }

    /// Enqueues a build of `sketch_path`. If another build is currently running,
    /// this request replaces any unstarted pending request so only the latest
    /// edit is built next.
    pub fn trigger_build(&self, sketch_path: PathBuf, assets_dir: PathBuf) -> u64 {
        let mut id_guard = self.next_id.lock().unwrap();
        let request_id = *id_guard;
        *id_guard += 1;
        drop(id_guard);

        let (lock, cvar) = &*self.queue;
        let mut guard = lock.lock().unwrap();
        guard.pending = Some(BuildRequest {
            request_id,
            sketch_path,
            assets_dir,
        });
        cvar.notify_one();
        request_id
    }
}

impl Drop for BuildWorker {
    fn drop(&mut self) {
        let (lock, cvar) = &*self.queue;
        if let Ok(mut guard) = lock.lock() {
            guard.shutdown = true;
            guard.pending = None;
            cvar.notify_one();
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn worker_loop(
    toolchain: Toolchain,
    config: CompilerConfig,
    queue: Arc<(Mutex<WorkerQueue>, Condvar)>,
    event_tx: mpsc::Sender<BuildEvent>,
    on_event: Arc<dyn Fn() + Send + Sync>,
) {
    let (lock, cvar) = &*queue;
    loop {
        let req = {
            let mut guard = lock.lock().unwrap();
            while guard.pending.is_none() && !guard.shutdown {
                guard = cvar.wait(guard).unwrap();
            }
            if guard.shutdown {
                break;
            }
            guard.pending.take().unwrap()
        };

        let _ = event_tx.send(BuildEvent::Started {
            request_id: req.request_id,
            sketch_path: req.sketch_path.clone(),
        });
        on_event();

        let started = Instant::now();
        let event = match compile_sketch(&toolchain, &config, &req.sketch_path) {
            Ok((wasm_bytes, output)) => BuildEvent::Succeeded {
                request_id: req.request_id,
                sketch_path: req.sketch_path,
                assets_dir: req.assets_dir,
                wasm_bytes,
                output,
                duration: started.elapsed(),
            },
            Err((summary, output)) => BuildEvent::Failed {
                request_id: req.request_id,
                sketch_path: req.sketch_path,
                summary,
                output,
                duration: started.elapsed(),
            },
        };

        let _ = event_tx.send(event);
        on_event();
    }
}

/// Compiles `sketch_path` to `wasm32-unknown-unknown` in a per-sketch Cargo
/// project sharing `config.shared_target_dir()`, returning the `.wasm` bytes and
/// combined compiler output.
pub fn compile_sketch(
    toolchain: &Toolchain,
    config: &CompilerConfig,
    sketch_path: &Path,
) -> Result<(Vec<u8>, String), (String, String)> {
    let source = fs::read_to_string(sketch_path).map_err(|e| {
        (
            format!("Failed to read sketch file: {e}"),
            format!("Could not read {}: {e}", sketch_path.display()),
        )
    })?;

    let crate_name = sketch_crate_name(sketch_path);
    let project_dir = config.sketch_project_dir(sketch_path);
    let target_dir = config.shared_target_dir();

    prepare_project(&project_dir, &crate_name, config, &source).map_err(|e| {
        (
            format!("Failed to prepare build project: {e}"),
            format!("Project setup error in {}: {e}", project_dir.display()),
        )
    })?;

    fs::create_dir_all(&target_dir).map_err(|e| {
        (
            format!("Failed to create target cache dir: {e}"),
            format!("Could not create {}: {e}", target_dir.display()),
        )
    })?;

    let mut cmd = toolchain.cargo_command();
    cmd.arg("build")
        .arg("--manifest-path")
        .arg(project_dir.join("Cargo.toml"))
        .arg("--target")
        .arg(WASM_TARGET)
        .arg("--color")
        .arg("never")
        .env("CARGO_TARGET_DIR", &target_dir);

    let output = cmd.output().map_err(|e| {
        (
            format!("Failed to invoke cargo: {e}"),
            format!("Could not execute {}: {e}", toolchain.cargo.display()),
        )
    })?;

    let combined = combine_output(&output.stdout, &output.stderr);
    if !output.status.success() {
        let summary = format!("Build failed ({})", output.status);
        return Err((summary, combined));
    }

    let wasm_path = expected_wasm_path(&target_dir, &crate_name);
    let wasm_bytes = fs::read(&wasm_path).map_err(|e| {
        (
            format!("Compiled wasm artifact not found: {e}"),
            format!(
                "{combined}\n\nExpected wasm artifact at {}, but could not read it: {e}",
                wasm_path.display()
            ),
        )
    })?;

    Ok((wasm_bytes, combined))
}

fn sketch_crate_name(sketch_path: &Path) -> String {
    let hash = stable_path_hash(sketch_path);
    format!("{SKETCH_CRATE_PREFIX}{hash:016x}")
}

fn expected_wasm_path(target_dir: &Path, crate_name: &str) -> PathBuf {
    target_dir
        .join(WASM_TARGET)
        .join("debug")
        .join(format!("{crate_name}.wasm"))
}

fn prepare_project(
    project_dir: &Path,
    crate_name: &str,
    config: &CompilerConfig,
    source: &str,
) -> io::Result<()> {
    let src_dir = project_dir.join("src");
    fs::create_dir_all(&src_dir)?;

    let cargo_toml = generate_cargo_toml(crate_name, config, source);
    write_if_changed(&project_dir.join("Cargo.toml"), &cargo_toml)?;
    write_if_changed(&src_dir.join("main.rs"), source)?;
    Ok(())
}

fn discover_workspace_sketch_crate() -> Option<PathBuf> {
    let candidates = [
        std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from),
        std::env::current_dir().ok(),
        std::env::current_exe().ok(),
    ];

    for start in candidates.into_iter().flatten() {
        if let Some(found) = find_workspace_sketch_crate_from(&start) {
            return Some(found);
        }
    }
    None
}

fn find_workspace_sketch_crate_from(start: &Path) -> Option<PathBuf> {
    for ancestor in start.ancestors() {
        let candidate = ancestor.join("crates").join("hipparchia-sketch");
        if is_hipparchia_sketch_crate(&candidate) {
            return Some(normalize_local_path(&candidate));
        }
    }
    None
}

fn is_hipparchia_sketch_crate(dir: &Path) -> bool {
    let manifest = dir.join("Cargo.toml");
    let Ok(contents) = fs::read_to_string(&manifest) else {
        return false;
    };
    contents.contains(r#"name = "hipparchia-sketch""#)
}

fn normalize_local_path(path: &Path) -> PathBuf {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(path))
                .unwrap_or_else(|_| path.to_path_buf())
        }
    });
    strip_windows_verbatim_prefix(resolved)
}

fn strip_windows_verbatim_prefix(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(s) = path.to_str() {
            if let Some(stripped) = s.strip_prefix(r"\\?\") {
                if !stripped.starts_with("UNC\\") {
                    return PathBuf::from(stripped);
                }
            }
        }
    }
    path
}

fn generate_cargo_toml(crate_name: &str, config: &CompilerConfig, source: &str) -> String {
    let source_fields = match &config.sketch_source {
        SketchCrateSource::LocalPath(path) => {
            format!("path = {}", toml_basic_string(&path.to_string_lossy()))
        }
        SketchCrateSource::Git { url, branch } => format!(
            "git = {}, branch = {}",
            toml_basic_string(url),
            toml_basic_string(branch),
        ),
    };

    let dep_line = if uses_hipparchia_sketch_ident(source) {
        format!("hipparchia-sketch = {{ {source_fields} }}")
    } else {
        format!(r#"hipparchia = {{ package = "hipparchia-sketch", {source_fields} }}"#)
    };

    format!(
        r#"[workspace]

[package]
name = "{crate_name}"
version = "0.1.0"
edition = "2021"

[dependencies]
{dep_line}
"#
    )
}

fn toml_basic_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn uses_hipparchia_sketch_ident(source: &str) -> bool {
    source.contains("hipparchia_sketch::") || source.contains("extern crate hipparchia_sketch")
}

fn write_if_changed(path: &Path, content: &str) -> io::Result<()> {
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == content {
            return Ok(());
        }
    }
    fs::write(path, content)
}

fn combine_output(stdout: &[u8], stderr: &[u8]) -> String {
    let out = String::from_utf8_lossy(stdout);
    let err = String::from_utf8_lossy(stderr);
    match (out.trim().is_empty(), err.trim().is_empty()) {
        (true, true) => String::new(),
        (false, true) => out.into_owned(),
        (true, false) => err.into_owned(),
        (false, false) => format!("{out}\n{err}"),
    }
}

fn stable_path_hash(path: &Path) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolchain::{ToolchainResolver, ToolchainStatus};
    use hipparchia_host::SketchRunner;

    const DEFAULT_SKETCH_SOURCE: &str = r#"use hipparchia::prelude::*;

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

    #[test]
    fn stable_hash_is_deterministic() {
        let a = stable_path_hash(Path::new("/tmp/sketch_a.rs"));
        let b = stable_path_hash(Path::new("/tmp/sketch_a.rs"));
        let c = stable_path_hash(Path::new("/tmp/sketch_b.rs"));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn generated_manifest_aliases_hipparchia_or_hipparchia_sketch_for_git_fallback() {
        let cfg = CompilerConfig {
            sketch_source: SketchCrateSource::git_default(),
            ..CompilerConfig::default()
        };
        let default_toml = generate_cargo_toml("test_sketch", &cfg, DEFAULT_SKETCH_SOURCE);
        assert!(default_toml.contains("hipparchia = { package = \"hipparchia-sketch\""));
        assert!(default_toml.contains(HIPPARCHIA_GIT_URL));
        assert!(default_toml.contains(HIPPARCHIA_GIT_BRANCH));

        let sketch_toml =
            generate_cargo_toml("test_sketch", &cfg, "use hipparchia_sketch::prelude::*;");
        assert!(sketch_toml.contains("hipparchia-sketch = {"));
        assert!(!sketch_toml.contains("hipparchia = {"));
    }

    #[test]
    fn generated_manifest_uses_local_path_and_escapes_backslashes() {
        let cfg = CompilerConfig {
            sketch_source: SketchCrateSource::LocalPath(PathBuf::from(
                r"C:\work\hipparchia\crates\hipparchia-sketch",
            )),
            ..CompilerConfig::default()
        };
        let toml = generate_cargo_toml("test_sketch", &cfg, DEFAULT_SKETCH_SOURCE);
        assert!(toml.contains("[workspace]"));
        assert!(toml.contains(
            r#"hipparchia = { package = "hipparchia-sketch", path = "C:\\work\\hipparchia\\crates\\hipparchia-sketch" }"#
        ));
        assert!(!toml.contains("git ="));
    }

    #[test]
    fn default_config_discovers_workspace_sketch_crate() {
        let cfg = CompilerConfig::default();
        match cfg.sketch_source {
            SketchCrateSource::LocalPath(path) => {
                assert!(
                    path.join("Cargo.toml").is_file(),
                    "discovered path {} must contain Cargo.toml",
                    path.display()
                );
            }
            other => panic!(
                "expected local workspace hipparchia-sketch path when running in workspace, got {other:?}"
            ),
        }
    }

    #[test]
    fn discovery_returns_none_outside_workspace() {
        let temp = tempfile::tempdir().expect("tempdir");
        assert_eq!(find_workspace_sketch_crate_from(temp.path()), None);
    }

    #[test]
    fn compiles_and_runs_real_sketch_live_reload_loop() {
        let toolchain = match ToolchainResolver::default().resolve() {
            ToolchainStatus::Ready(toolchain) => toolchain,
            other => panic!(
                "expected wasm32-unknown-unknown toolchain to be ready for real-render editor test, got: {other:?}"
            ),
        };

        let temp = tempfile::tempdir().expect("tempdir");
        let sketch_file = temp.path().join("demo.rs");
        fs::write(&sketch_file, DEFAULT_SKETCH_SOURCE).expect("write valid sketch");

        let config = CompilerConfig {
            cache_root: temp.path().join("cache"),
            ..CompilerConfig::default()
        };
        assert!(
            matches!(config.sketch_source, SketchCrateSource::LocalPath(_)),
            "workspace test should compile sketches against local crates/hipparchia-sketch, got {:?}",
            config.sketch_source
        );

        // 1. Build initial sketch and verify wasm executes inside hipparchia-host.
        let (wasm1, _output) =
            compile_sketch(&toolchain, &config, &sketch_file).expect("valid sketch should build");
        assert!(wasm1.starts_with(b"\0asm"), "output must be valid wasm");

        let mut runner1 =
            SketchRunner::new(&wasm1, temp.path()).expect("host should instantiate wasm");
        runner1.setup().expect("setup");
        runner1.step().expect("step");
        let frame1 = runner1.frame();
        assert_eq!(frame1.width, 128);
        assert_eq!(frame1.height, 128);
        assert_eq!(frame1.rgba.len(), (128 * 128 * 4) as usize);
        let pixels1 = frame1.rgba.to_vec();

        // 2. Edit sketch (change background gray value), recompile, and verify pixels change.
        let edited = DEFAULT_SKETCH_SOURCE.replace("h.background(120);", "h.background(20);");
        fs::write(&sketch_file, edited).expect("write edited sketch");
        let (wasm2, _output) =
            compile_sketch(&toolchain, &config, &sketch_file).expect("edited sketch should build");
        let mut runner2 =
            SketchRunner::new(&wasm2, temp.path()).expect("host should instantiate edited wasm");
        runner2.setup().expect("setup edited");
        runner2.step().expect("step edited");
        let pixels2 = runner2.frame().rgba.to_vec();
        assert_ne!(
            pixels1, pixels2,
            "edited sketch must render visibly different frame pixels"
        );

        // 3. Switching between two sketches in the same shared target dir must not collide.
        let sketch_b = temp.path().join("other.rs");
        let other_src = DEFAULT_SKETCH_SOURCE.replace("h.background(120);", "h.background(80);");
        fs::write(&sketch_b, other_src).expect("write second sketch");
        let (wasm_b, _) =
            compile_sketch(&toolchain, &config, &sketch_b).expect("second sketch should build");
        // Switching back to sketch_file (already cached) must still return sketch_file's wasm.
        let (wasm_back, _) = compile_sketch(&toolchain, &config, &sketch_file)
            .expect("cached first sketch should build");
        assert_ne!(
            wasm_b, wasm_back,
            "switching back to a previously compiled sketch must not load the other sketch's wasm"
        );

        // 4. Introduce a syntax error and verify compiler diagnostics are returned.
        fs::write(&sketch_file, "fn main() { let x: u32 = \"oops\"; }")
            .expect("write invalid sketch");
        let err = compile_sketch(&toolchain, &config, &sketch_file);
        assert!(err.is_err(), "broken sketch must fail build");
        let (_summary, output) = err.unwrap_err();
        assert!(
            output.contains("mismatched types") || output.contains("error["),
            "expected rustc diagnostic in output, got:\n{output}"
        );
    }
}
