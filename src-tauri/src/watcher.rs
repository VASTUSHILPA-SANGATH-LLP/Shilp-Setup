use notify::{
    event::{AccessKind, ModifyKind},
    recommended_watcher, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

use crate::storage::{load_profile, profile_projects_root};

const DEBOUNCE_DELAY: Duration = Duration::from_millis(300);

static SUPPRESS_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

pub fn suppress_watcher_for(duration: Duration) {
    let mut guard = SUPPRESS_UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    let until = Instant::now() + duration;
    *guard = Some(match *guard {
        Some(existing) if existing > until => existing,
        _ => until,
    });
}

fn is_suppressed() -> bool {
    let guard = SUPPRESS_UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    guard.map(|until| Instant::now() < until).unwrap_or(false)
}

struct ActiveWatcher {
    watched_path: PathBuf,
    _watcher: RecommendedWatcher,
}

#[derive(Default)]
pub struct WatcherManager {
    inner: Mutex<Option<ActiveWatcher>>,
}

fn should_ignore_event(event: &Event) -> bool {
    if is_suppressed() {
        return true;
    }
    match event.kind {
        EventKind::Access(AccessKind::Read)
        | EventKind::Access(_)
        | EventKind::Modify(ModifyKind::Data(_))
        | EventKind::Modify(ModifyKind::Metadata(_)) => return true,
        _ => {}
    }
    if event.paths.is_empty() {
        return false;
    }
    // Ignore hidden files/folders and non-directory files that currently exist on disk.
    event.paths.iter().all(|path| {
        let is_hidden = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with('.'))
            .unwrap_or(false);
        if is_hidden {
            return true;
        }
        // If path still exists as a regular file (not a directory), ignore it.
        path.is_file()
    })
}

pub fn update_watcher(app: &AppHandle, target_dir: &Path) {
    let manager = app.state::<WatcherManager>();
    let mut guard = manager.inner.lock().unwrap_or_else(|e| e.into_inner());

    if !target_dir.is_dir() {
        *guard = None;
        return;
    }

    if let Some(active) = guard.as_ref() {
        if active.watched_path == target_dir {
            return;
        }
    }

    // Drop previous watcher before creating a new one for the updated path.
    *guard = None;

    let (tx, rx) = mpsc::channel::<()>();
    let mut watcher = match recommended_watcher(move |res: Result<Event, notify::Error>| {
        if let Ok(event) = res {
            if !should_ignore_event(&event) {
                let _ = tx.send(());
            }
        }
    }) {
        Ok(w) => w,
        Err(_) => return,
    };

    if watcher.watch(target_dir, RecursiveMode::Recursive).is_err() {
        return;
    }

    let app_handle = app.clone();
    std::thread::Builder::new()
        .name("shilp-fs-watcher".to_string())
        .spawn(move || {
            while rx.recv().is_ok() {
                loop {
                    match rx.recv_timeout(DEBOUNCE_DELAY) {
                        Ok(()) => continue,
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                let _ = app_handle.emit("projects-synced", ());
            }
        })
        .ok();

    *guard = Some(ActiveWatcher {
        watched_path: target_dir.to_path_buf(),
        _watcher: watcher,
    });
}

pub fn sync_watcher_from_profile(app: &AppHandle) {
    let Ok(data_dir) = app.path().app_data_dir() else {
        return;
    };
    let Ok(Some(profile)) = load_profile(&data_dir) else {
        return;
    };
    let projects_root = profile_projects_root(&profile);
    update_watcher(app, &projects_root);
}
