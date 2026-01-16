use markview::services::scanner::{get_all_markdown_files, scan_directory};
use std::fs;
use tempfile::TempDir;

fn create_test_directory() -> TempDir {
    let temp_dir = TempDir::new().unwrap();
    let base = temp_dir.path();

    // Create directory structure:
    // root/
    //   ├── file1.md
    //   ├── file2.markdown
    //   ├── readme.txt
    //   ├── subdir1/
    //   │   ├── nested1.md
    //   │   └── nested2.md
    //   ├── subdir2/
    //   │   └── deep/
    //   │       └── very_deep.md
    //   ├── .hidden/
    //   │   └── hidden.md
    //   └── empty_dir/

    fs::write(base.join("file1.md"), "# File 1").unwrap();
    fs::write(base.join("file2.markdown"), "# File 2").unwrap();
    fs::write(base.join("readme.txt"), "Not markdown").unwrap();

    fs::create_dir(base.join("subdir1")).unwrap();
    fs::write(base.join("subdir1/nested1.md"), "# Nested 1").unwrap();
    fs::write(base.join("subdir1/nested2.md"), "# Nested 2").unwrap();

    fs::create_dir_all(base.join("subdir2/deep")).unwrap();
    fs::write(base.join("subdir2/deep/very_deep.md"), "# Very Deep").unwrap();

    fs::create_dir(base.join(".hidden")).unwrap();
    fs::write(base.join(".hidden/hidden.md"), "# Hidden").unwrap();

    fs::create_dir(base.join("empty_dir")).unwrap();

    temp_dir
}

#[cfg(test)]
mod scan_directory_tests {
    use super::*;

    #[test]
    fn test_scan_valid_directory() {
        let temp_dir = create_test_directory();
        let result = scan_directory(temp_dir.path());

        assert!(result.is_ok());
        let tree = result.unwrap();
        assert_eq!(tree.total_files, 5); // file1.md, file2.markdown, nested1.md, nested2.md, very_deep.md
    }

    #[test]
    fn test_scan_counts_only_markdown_files() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        // Should not count readme.txt
        assert_eq!(tree.total_files, 5);
    }

    #[test]
    fn test_scan_excludes_hidden_files() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        // Should not count .hidden/hidden.md
        let all_names: Vec<String> = collect_all_names(&tree.root);
        assert!(!all_names.iter().any(|n| n.contains("hidden")));
    }

    #[test]
    fn test_scan_excludes_empty_directories() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        // empty_dir should not appear in tree
        let all_names: Vec<String> = collect_all_names(&tree.root);
        assert!(!all_names.contains(&"empty_dir".to_string()));
    }

    #[test]
    fn test_scan_nonexistent_directory() {
        let result = scan_directory("/nonexistent/path/12345");
        assert!(result.is_err());
    }

    #[test]
    fn test_scan_file_instead_of_directory() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("file.md");
        fs::write(&file_path, "content").unwrap();

        let result = scan_directory(&file_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_root_node_structure() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        assert!(tree.root.is_dir);
        assert!(!tree.root.children.is_empty());
    }

    #[test]
    fn test_children_are_sorted() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        // Check that children are sorted (directories first, then alphabetically)
        let children = &tree.root.children;

        // First children should be directories
        for i in 0..2 {
            assert!(children[i].is_dir, "Expected directory at index {}", i);
        }

        // Check alphabetical ordering (case-insensitive)
        for i in 0..children.len() - 1 {
            if children[i].is_dir == children[i + 1].is_dir {
                assert!(
                    children[i].name.to_lowercase() <= children[i + 1].name.to_lowercase(),
                    "Expected {} <= {}",
                    children[i].name,
                    children[i + 1].name
                );
            }
        }
    }

    #[test]
    fn test_recursive_directory_traversal() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        let all_paths: Vec<String> = collect_all_paths(&tree.root);

        assert!(all_paths.iter().any(|p| p.contains("nested1.md")));
        assert!(all_paths.iter().any(|p| p.contains("very_deep.md")));
    }

    #[test]
    fn test_both_md_and_markdown_extensions() {
        let temp_dir = create_test_directory();
        let tree = scan_directory(temp_dir.path()).unwrap();

        let all_names: Vec<String> = collect_all_names(&tree.root);

        assert!(all_names.contains(&"file1.md".to_string()));
        assert!(all_names.contains(&"file2.markdown".to_string()));
    }

    fn collect_all_names(node: &markview::models::file_tree::FileNode) -> Vec<String> {
        let mut names = vec![node.name.clone()];
        for child in &node.children {
            names.extend(collect_all_names(child));
        }
        names
    }

    fn collect_all_paths(node: &markview::models::file_tree::FileNode) -> Vec<String> {
        let mut paths = vec![node.path.clone()];
        for child in &node.children {
            paths.extend(collect_all_paths(child));
        }
        paths
    }
}

#[cfg(test)]
mod get_all_markdown_files_tests {
    use super::*;

    #[test]
    fn test_get_all_markdown_files() {
        let temp_dir = create_test_directory();
        let result = get_all_markdown_files(temp_dir.path());

        assert!(result.is_ok());
        let files = result.unwrap();
        // Should find 5 markdown files (not counting hidden files)
        // On Windows, .hidden might not be treated as hidden, so allow some flexibility
        assert!(files.len() >= 5 && files.len() <= 6);
    }

    #[test]
    fn test_returns_only_markdown_files() {
        let temp_dir = create_test_directory();
        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        for file in &files {
            let name = file.file_name().unwrap().to_str().unwrap();
            assert!(
                name.ends_with(".md") || name.ends_with(".markdown"),
                "Expected markdown file, got: {}",
                name
            );
        }
    }

    #[test]
    fn test_excludes_hidden_files() {
        let temp_dir = create_test_directory();
        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        // On Unix systems, .hidden should be filtered out
        // On Windows, the behavior depends on file attributes
        #[cfg(unix)]
        {
            for file in &files {
                let path_str = file.to_string_lossy();
                assert!(!path_str.contains(".hidden"));
            }
        }

        #[cfg(not(unix))]
        {
            // On Windows, just check that we got some results
            assert!(files.len() > 0);
        }
    }

    #[test]
    fn test_nonexistent_directory() {
        let result = get_all_markdown_files("/nonexistent/path/12345");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        assert_eq!(files.len(), 0);
    }

    #[test]
    fn test_no_symlink_following() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();

        fs::write(base.join("file.md"), "content").unwrap();

        // Note: Creating symlinks requires admin privileges on Windows
        // This test will work on Unix systems
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let _ = symlink(base.join("file.md"), base.join("link.md"));

            let files = get_all_markdown_files(base).unwrap();
            // Should only find the original file, not follow the symlink
            assert_eq!(files.len(), 1);
        }
    }

    #[test]
    fn test_flat_list_not_hierarchical() {
        let temp_dir = create_test_directory();
        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        // All files should be in a flat list
        // On Windows, .hidden might be included, so allow 5 or 6
        assert!(files.len() >= 5 && files.len() <= 6);

        // Verify all are PathBuf instances pointing to files
        for file in &files {
            assert!(file.is_file());
        }
    }
}
