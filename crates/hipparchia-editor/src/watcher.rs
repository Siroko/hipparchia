use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(120);

/// Notification emitted when the watched sketch file changes on disk.
#[derive(Debug, Clone)]
pub struct WatchEvent {
    pub path: PathBuf,
    pub contents: String,
}

/// Watches a single sketch file via its parent directory so both in-place writes
/// and atomic rename saves (VSCode, Vim, macOS safe-save) are detected reliably.
pub struct SketchWatcher {
    _watcher: RecommendedWatcher,
    watched_path: PathBuf,
    stop_tx: mpsc::Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl SketchWatcher {
    pub fn start<F>(
        file_path: PathBuf,
        event_tx: mpsc::Sender<WatchEvent>,
        on_event: F,
    ) -> Result<Self, notify::Error>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let canonical_parent = file_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();

        let target_name = file_path
            .file_name()
            .map(|n| n.to_os_string())
            .unwrap_or_default();

        let (raw_tx, raw_rx) = mpsc::channel::<()>();
        let target_name_cb = target_name.clone();

        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    if is_relevant_event(&event, &target_name_cb) {
                        let _ = raw_tx.send(());
                    }
                }
            },
            Config::default(),
        )?;

        watcher.watch(&canonical_parent, RecursiveMode::NonRecursive)?;

        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let watch_path_thread = file_path.clone();
        let on_event = Arc::new(on_event);

        let worker = thread::Builder::new()
            .name("hipparchia-file-watcher".into())
            .spawn(move || {
                debounce_loop(watch_path_thread, raw_rx, stop_rx, event_tx, on_event);
            })
            .ok();

        Ok(Self {
            _watcher: watcher,
            watched_path: file_path,
            stop_tx,
            worker,
        })
    }

    pub fn watched_path(&self) -> &Path {
        &self.watched_path
    }
}

impl Drop for SketchWatcher {
    fn drop(&mut self) {
        let _ = self.stop_tx.send(());
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn is_relevant_event(event: &Event, target_name: &std::ffi::OsStr) -> bool {
    let relevant_kind = matches!(
        event.kind,
        EventKind::Modify(_) | EventKind::Create(_) | EventKind::Any
    );
    if !relevant_kind {
        return false;
    }

    event
        .paths
        .iter()
        .any(|p| p.file_name() == Some(target_name))
}

fn debounce_loop(
    file_path: PathBuf,
    raw_rx: Receiver<()>,
    stop_rx: Receiver<()>,
    event_tx: mpsc::Sender<WatchEvent>,
    on_event: Arc<dyn Fn() + Send + Sync>,
) {
    let mut pending_deadline: Option<Instant> = None;
    let mut last_seen_contents: Option<String> = std::fs::read_to_string(&file_path).ok();

    loop {
        if stop_rx.try_recv().is_ok() {
            break;
        }

        let timeout = match pending_deadline {
            Some(deadline) => deadline.saturating_duration_since(Instant::now()),
            None => Duration::from_millis(100),
        };

        match raw_rx.recv_timeout(timeout) {
            Ok(()) => {
                pending_deadline = Some(Instant::now() + DEBOUNCE_WINDOW);
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(deadline) = pending_deadline {
                    if Instant::now() >= deadline {
                        pending_deadline = None;
                        if let Ok(contents) = std::fs::read_to_string(&file_path) {
                            if last_seen_contents.as_deref() == Some(contents.as_str()) {
                                continue;
                            }
                            last_seen_contents = Some(contents.clone());
                            if event_tx
                                .send(WatchEvent {
                                    path: file_path.clone(),
                                    contents,
                                })
                                .is_ok()
                            {
                                on_event();
                            }
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn detects_external_file_modification() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("sketch.rs");
        fs::write(&file, "// initial").expect("write initial");

        let (tx, rx) = mpsc::channel();
        let _watcher = SketchWatcher::start(file.clone(), tx, || {}).expect("start watcher");

        // Give the OS file watcher a brief moment to register.
        thread::sleep(Duration::from_millis(150));
        fs::write(&file, "// updated externally").expect("write update");

        let event = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("expected watch event");
        assert_eq!(event.path, file);
        assert_eq!(event.contents, "// updated externally");
    }

    #[test]
    fn detects_atomic_rename_save() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("sketch.rs");
        let tmp_file = dir.path().join(".sketch.rs.tmp");
        fs::write(&file, "// initial").expect("write initial");

        let (tx, rx) = mpsc::channel();
        let _watcher = SketchWatcher::start(file.clone(), tx, || {}).expect("start watcher");

        thread::sleep(Duration::from_millis(150));
        fs::write(&tmp_file, "// atomic swap").expect("write tmp");
        fs::rename(&tmp_file, &file).expect("atomic rename");

        let event = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("expected watch event on atomic rename");
        assert_eq!(event.path, file);
        assert_eq!(event.contents, "// atomic swap");
    }
}
