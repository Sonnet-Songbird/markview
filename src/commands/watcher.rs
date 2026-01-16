use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::services::watcher::{FileEvent, FileWatcher};
use crate::utils::constants::WATCHER_POLL_INTERVAL_MS;
use crate::utils::error::AppResult;
use crate::utils::path::{get_executable_parent_dir, is_markdown_file};

#[tauri::command]
pub fn start_watching(app: AppHandle, path: Option<String>) -> AppResult<()> {
    let watch_path = if let Some(p) = path {
        PathBuf::from(p)
    } else {
        get_executable_parent_dir()?
    };

    let watcher = FileWatcher::new(&watch_path)?;
    let watcher = Arc::new(Mutex::new(watcher));

    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_clone = shutdown.clone();

    app.manage(shutdown);

    // Spawn a thread to listen for file events
    thread::spawn(move || {
        while !shutdown_clone.load(Ordering::Relaxed) {
            if let Some(event) = watcher
                .lock()
                .unwrap()
                .next_event(Duration::from_millis(WATCHER_POLL_INTERVAL_MS))
            {
                // Emit event to frontend
                let event_name = match &event {
                    FileEvent::Created(_) => "file-created",
                    FileEvent::Modified(_) => "file-modified",
                    FileEvent::Deleted(_) => "file-deleted",
                };

                let path = match event {
                    FileEvent::Created(p) | FileEvent::Modified(p) | FileEvent::Deleted(p) => p,
                };

                if is_markdown_file(&path) {
                    if let Err(e) = app.emit(event_name, path.clone()) {
                        eprintln!("Failed to emit file event: {}", e);
                    }
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub fn stop_watching(app: AppHandle) -> AppResult<()> {
    if let Some(shutdown) = app.try_state::<Arc<AtomicBool>>() {
        shutdown.store(true, Ordering::Relaxed);
    }
    Ok(())
}
