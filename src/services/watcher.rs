use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use notify::{Event, RecursiveMode, Watcher as NotifyWatcher};

use crate::utils::error::AppResult;

#[derive(Debug, Clone)]
pub enum FileEvent {
    Created(String),
    Modified(String),
    Deleted(String),
}

pub struct FileWatcher {
    _watcher: notify::RecommendedWatcher,
    receiver: Receiver<Result<Event, notify::Error>>,
}

impl FileWatcher {
    pub fn new<P: AsRef<Path>>(path: P) -> AppResult<Self> {
        let (tx, rx) = channel();

        let mut watcher = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        })?;

        watcher.watch(path.as_ref(), RecursiveMode::Recursive)?;

        Ok(Self {
            _watcher: watcher,
            receiver: rx,
        })
    }

    pub fn next_event(&self, timeout: Duration) -> Option<FileEvent> {
        match self.receiver.recv_timeout(timeout) {
            Ok(Ok(event)) => Self::convert_event(event),
            Ok(Err(_)) | Err(_) => None,
        }
    }

    fn convert_event(event: Event) -> Option<FileEvent> {
        use notify::EventKind;

        let path = event.paths.first()?.to_string_lossy().to_string();

        match event.kind {
            EventKind::Create(_) => Some(FileEvent::Created(path)),
            EventKind::Modify(_) => Some(FileEvent::Modified(path)),
            EventKind::Remove(_) => Some(FileEvent::Deleted(path)),
            _ => None,
        }
    }
}
