use std::env;
use std::path::{Path, PathBuf};

use super::error::{AppError, AppResult};

pub fn is_markdown_file<P: AsRef<Path>>(path: P) -> bool {
    let path = path.as_ref();

    if let Some(ext) = path.extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        ext_str == "md" || ext_str == "markdown"
    } else {
        false
    }
}

pub fn get_file_name<P: AsRef<Path>>(path: P) -> AppResult<String> {
    let path = path.as_ref();

    path.file_name()
        .and_then(|name| name.to_str())
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::PathError("Invalid file name".to_string()))
}

pub fn get_executable_parent_dir() -> AppResult<PathBuf> {
    let exe_path = env::current_exe()
        .map_err(|e| AppError::PathError(format!("Failed to get executable path: {}", e)))?;

    exe_path
        .parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| AppError::PathError("Failed to get parent directory".to_string()))
}
