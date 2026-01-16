use std::fmt;

#[derive(Debug)]
pub enum AppError {
    IoError(std::io::Error),
    PathError(String),
    NotFound(String),
    InvalidOperation(String),
    WatcherError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::IoError(err) => write!(f, "Filesystem error: {}", err),
            AppError::PathError(msg) => write!(f, "Path error: {}", msg),
            AppError::NotFound(path) => write!(f, "File not found: {}", path),
            AppError::InvalidOperation(msg) => write!(f, "Invalid operation: {}", msg),
            AppError::WatcherError(msg) => write!(f, "File watcher error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::IoError(err)
    }
}

impl From<notify::Error> for AppError {
    fn from(err: notify::Error) -> Self {
        AppError::WatcherError(err.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
