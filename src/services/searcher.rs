use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use rayon::prelude::*;

use crate::models::file_tree::SearchResult;
use crate::utils::constants::{MAX_SEARCH_RESULTS_PER_FILE, MAX_TOTAL_SEARCH_RESULTS};
use crate::utils::error::AppResult;
use crate::utils::path::get_file_name;

use super::scanner::get_all_markdown_files;

/// Search for files by name
pub fn search_files_by_name<P: AsRef<Path>>(
    base_path: P,
    query: &str,
) -> AppResult<Vec<SearchResult>> {
    let query_lower = query.to_lowercase();
    let files = get_all_markdown_files(base_path)?;

    let results: Vec<SearchResult> = files
        .par_iter()
        .filter_map(|path| {
            let name = get_file_name(path).ok()?;

            if name.to_lowercase().contains(&query_lower) {
                Some(SearchResult::from_filename(
                    path.to_string_lossy().to_string(),
                    name,
                    query.to_string(),
                ))
            } else {
                None
            }
        })
        .collect();

    Ok(results)
}

/// Search for content within files
pub fn search_files_by_content<P: AsRef<Path>>(
    base_path: P,
    query: &str,
) -> AppResult<Vec<SearchResult>> {
    let query_lower = query.to_lowercase();
    let files = get_all_markdown_files(base_path)?;

    let results: Vec<SearchResult> = files
        .par_iter()
        .filter_map(|path| search_in_file(path, &query_lower).ok())
        .flatten()
        .collect();

    Ok(results)
}

/// Search within a single file
fn search_in_file(path: &Path, query_lower: &str) -> AppResult<Vec<SearchResult>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let name = get_file_name(path)?;
    let path_str = path.to_string_lossy().to_string();

    let mut results = Vec::new();

    for (line_num, line) in reader.lines().enumerate() {
        let line = line?;
        let line_lower = line.to_lowercase();

        if line_lower.contains(query_lower) {
            results.push(SearchResult::from_content(
                path_str.clone(),
                name.clone(),
                line_num + 1, // Line numbers start at 1
                line.trim().to_string(),
                query_lower.to_string(),
            ));

            if results.len() >= MAX_SEARCH_RESULTS_PER_FILE {
                break;
            }
        }
    }

    Ok(results)
}

/// Combined search (both filename and content)
pub fn search_combined<P: AsRef<Path>>(base_path: P, query: &str) -> AppResult<Vec<SearchResult>> {
    let base_path = base_path.as_ref();

    // Search by filename first
    let mut results = search_files_by_name(base_path, query)?;

    // Then search by content
    let content_results = search_files_by_content(base_path, query)?;

    // Merge results (avoid duplicates based on path)
    let existing_paths: std::collections::HashSet<_> =
        results.iter().map(|r| r.path.clone()).collect();

    for result in content_results {
        if !existing_paths.contains(&result.path) {
            results.push(result);
        }
    }

    results.truncate(MAX_TOTAL_SEARCH_RESULTS);

    Ok(results)
}
