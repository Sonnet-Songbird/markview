use std::path::PathBuf;

use crate::models::file_tree::SearchResult;
use crate::services::searcher;
use crate::utils::error::AppResult;
use crate::utils::path::get_executable_parent_dir;

#[tauri::command]
pub fn search_files(query: String, path: Option<String>) -> AppResult<Vec<SearchResult>> {
    let search_path = get_search_path(path)?;
    searcher::search_files_by_name(search_path, &query)
}

#[tauri::command]
pub fn search_content(query: String, path: Option<String>) -> AppResult<Vec<SearchResult>> {
    let search_path = get_search_path(path)?;
    searcher::search_files_by_content(search_path, &query)
}

#[tauri::command]
pub fn search_combined(query: String, path: Option<String>) -> AppResult<Vec<SearchResult>> {
    let search_path = get_search_path(path)?;
    searcher::search_combined(search_path, &query)
}

fn get_search_path(path: Option<String>) -> AppResult<PathBuf> {
    if let Some(p) = path {
        Ok(PathBuf::from(p))
    } else {
        get_executable_parent_dir()
    }
}
