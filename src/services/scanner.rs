use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::models::file_tree::{FileNode, FileTree};
use crate::utils::error::{AppError, AppResult};
use crate::utils::path::{get_file_name, is_markdown_file};

/// Scan a directory recursively for markdown files
pub fn scan_directory<P: AsRef<Path>>(base_path: P) -> AppResult<FileTree> {
    let base_path = base_path.as_ref();

    if !base_path.exists() {
        return Err(AppError::NotFound(format!(
            "Directory not found: {:?}",
            base_path
        )));
    }

    if !base_path.is_dir() {
        return Err(AppError::InvalidOperation(format!(
            "Path is not a directory: {:?}",
            base_path
        )));
    }

    let mut total_files = 0;
    let root_name = get_file_name(base_path)?;
    let mut root = FileNode::new(base_path.to_string_lossy().to_string(), root_name, true);

    // Build the file tree
    build_file_tree(base_path, &mut root, &mut total_files)?;

    // Sort all children
    root.sort_children();

    Ok(FileTree::new(root, total_files))
}

/// Recursively build the file tree
fn build_file_tree(
    dir_path: &Path,
    parent_node: &mut FileNode,
    total_files: &mut usize,
) -> AppResult<()> {
    let entries: Vec<_> = std::fs::read_dir(dir_path)?
        .filter_map(|e| e.ok())
        .collect();

    for entry in entries {
        let path = entry.path();
        let metadata = entry.metadata()?;

        // Get file name
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };

        // Skip hidden files and directories (starting with .)
        if name.starts_with('.') {
            continue;
        }

        if metadata.is_dir() {
            // Create directory node
            let mut dir_node = FileNode::new(path.to_string_lossy().to_string(), name, true);

            // Recursively scan subdirectory
            build_file_tree(&path, &mut dir_node, total_files)?;

            // Only add directory if it contains markdown files or subdirectories with markdown files
            if !dir_node.children.is_empty() {
                parent_node.add_child(dir_node);
            }
        } else if metadata.is_file() && is_markdown_file(&path) {
            // Create file node
            let file_node = FileNode::new(path.to_string_lossy().to_string(), name, false);

            parent_node.add_child(file_node);
            *total_files += 1;
        }
    }

    Ok(())
}

/// Get all markdown files in a directory (flat list)
pub fn get_all_markdown_files<P: AsRef<Path>>(base_path: P) -> AppResult<Vec<PathBuf>> {
    let base_path = base_path.as_ref();

    if !base_path.exists() {
        return Err(AppError::NotFound(format!(
            "Directory not found: {:?}",
            base_path
        )));
    }

    let mut files = Vec::new();

    for entry in WalkDir::new(base_path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();

        // Skip hidden files and directories
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with('.'))
            .unwrap_or(false)
        {
            continue;
        }

        if path.is_file() && is_markdown_file(path) {
            files.push(path.to_path_buf());
        }
    }

    Ok(files)
}
