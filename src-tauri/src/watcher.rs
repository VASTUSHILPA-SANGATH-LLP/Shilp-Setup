use notify::{recommended_watcher, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use crate::fs_ops::user_projects_root;
use crate::storage::load_profile;

const DEBOUNCE_DELAY: Duration = Duration::from_millis(300);

struct ActiveWatcher {
    watched_path: PathBuf,
    _watcher: RecommendedWatcher,
}

#[derive(Default)]
pub struct WatcherManager {
    inner: Mutex<Option<ActiveWatcher>>,
}

fn is_hidden_or_internal_event(event: &Event) -> bool {
    if event.paths.is_empty() {
        return false;
    }
    event.paths.iter().all(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with('.'))
            .unwrap_or(false)
    })
}

pub fn update_watcher(app: &AppHandle, target_dir: &Path) {
    let manager = app.state::<WatcherManager>();
    let mut guard = manager.inner.lock().unwrap_or_else(|e| e.into_inner());

    if let Some(active) = guard.as_ref() {
        if active.watched_path == target_dir {
            return;
        }
    }

    // Drop previous watcher before creating a new one for the updated path.
    *guard = None;

    if !target_dir.is_dir() {
        return;
    }

    let (tx, rx) = mpsc::channel::<()>();
    let mut watcher = match recommended_watcher(move |res: Result<Event, notify::Error>| {
        if let Ok(event) = res {
            if !is_hidden_or_internal_event(&event) {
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
    let projects_root = user_projects_root(Path::new(&profile.root_folder), &profile.user_name);
    update_watcher(app, &projects_root);
}
