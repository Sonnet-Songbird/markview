use std::fs;
use std::path::PathBuf;

use crate::models::file_tree::FileTree;
use crate::services::scanner;
use crate::utils::constants::MAX_FILE_SIZE_BYTES;
use crate::utils::error::{AppError, AppResult};
use crate::utils::path::get_executable_parent_dir;
use open;

#[tauri::command]
pub fn get_base_path() -> AppResult<String> {
    let base_path = get_executable_parent_dir()?;
    Ok(base_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn scan_directory(path: Option<String>) -> AppResult<FileTree> {
    let scan_path = if let Some(p) = path {
        PathBuf::from(p)
    } else {
        get_executable_parent_dir()?
    };

    scanner::scan_directory(scan_path)
}

#[tauri::command]
pub fn read_file(path: String) -> AppResult<String> {
    let path_buf = PathBuf::from(&path);

    if !path_buf.exists() {
        return Err(AppError::NotFound(path));
    }

    if !path_buf.is_file() {
        return Err(AppError::InvalidOperation(format!(
            "Path is not a file: {}",
            path
        )));
    }

    let metadata = fs::metadata(&path_buf)?;
    if metadata.len() > MAX_FILE_SIZE_BYTES {
        return Err(AppError::InvalidOperation(
            "File too large (exceeds 10MB)".to_string(),
        ));
    }

    let bytes = fs::read(&path_buf)?;

    match String::from_utf8(bytes) {
        Ok(content) => Ok(content),
        Err(e) => decode_with_encoding_detection(&e.into_bytes()),
    }
}

fn decode_with_encoding_detection(bytes: &[u8]) -> AppResult<String> {
    use encoding_rs::{BIG5, EUC_JP, EUC_KR, GBK, SHIFT_JIS, UTF_8, WINDOWS_1252};

    let encodings = [UTF_8, EUC_KR, GBK, BIG5, SHIFT_JIS, EUC_JP, WINDOWS_1252];

    for encoding in &encodings {
        let (decoded, _, had_errors) = encoding.decode(bytes);
        if !had_errors {
            return Ok(decoded.into_owned());
        }
    }

    let content = String::from_utf8_lossy(bytes).into_owned();
    let warning = "⚠️ [ENCODING_WARNING]\n\n---\n\n";
    Ok(format!("{}{}", warning, content))
}

#[tauri::command]
pub fn open_url(url: String) -> AppResult<()> {
    open::that(&url)
        .map_err(|e| AppError::InvalidOperation(format!("Failed to open URL: {}", e)))?;
    Ok(())
}
