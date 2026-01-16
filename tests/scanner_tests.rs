use markview::services::scanner::*;
use markview::utils::error::AppError;
use std::fs;
use tempfile::TempDir;

#[cfg(test)]
mod scanner_integration_tests {
    use super::*;

    fn create_test_file(dir: &TempDir, path: &str, content: &str) {
        let file_path = dir.path().join(path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(file_path, content).unwrap();
    }

    // Test scan_directory()
    #[test]
    fn test_scan_directory_simple() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "another.md", "# Another");

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.total_files, 2);
        assert_eq!(result.root.children.len(), 2);
    }

    #[test]
    fn test_scan_directory_with_subdirectories() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "root.md", "# Root");
        create_test_file(&temp_dir, "subdir1/file1.md", "# File 1");
        create_test_file(&temp_dir, "subdir1/file2.md", "# File 2");
        create_test_file(&temp_dir, "subdir2/file3.md", "# File 3");

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.total_files, 4);
        // 1 root file + 2 subdirectories
        assert_eq!(result.root.children.len(), 3);
    }

    #[test]
    fn test_scan_directory_nested_structure() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "a/b/c/deep.md", "# Deep file");

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.total_files, 1);
        // Should have one child (directory 'a')
        assert_eq!(result.root.children.len(), 1);
        assert!(result.root.children[0].is_dir);
    }

    #[test]
    fn test_scan_directory_only_markdown_files() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "test.txt", "Not markdown");
        create_test_file(&temp_dir, "README", "No extension");
        create_test_file(&temp_dir, "script.js", "// JavaScript");

        let result = scan_directory(temp_dir.path()).unwrap();

        // Should only count the .md file
        assert_eq!(result.total_files, 1);
        assert_eq!(result.root.children.len(), 1);
        assert_eq!(result.root.children[0].name, "test.md");
    }

    #[test]
    fn test_scan_directory_markdown_extension() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "other.markdown", "# Other");

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.total_files, 2);
    }

    #[test]
    fn test_scan_directory_case_insensitive_extension() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.MD", "# Test");
        create_test_file(&temp_dir, "other.Markdown", "# Other");

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.total_files, 2);
    }

    #[test]
    fn test_scan_directory_skips_hidden_files() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "visible.md", "# Visible");
        create_test_file(&temp_dir, ".hidden.md", "# Hidden");

        let result = scan_directory(temp_dir.path()).unwrap();

        // Should skip hidden files
        assert_eq!(result.total_files, 1);
        assert_eq!(result.root.children[0].name, "visible.md");
    }

    #[test]
    fn test_scan_directory_skips_hidden_directories() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "visible.md", "# Visible");
        create_test_file(&temp_dir, ".hidden/file.md", "# In hidden dir");

        let result = scan_directory(temp_dir.path()).unwrap();

        // Should skip files in hidden directories
        assert_eq!(result.total_files, 1);
    }

    #[test]
    fn test_scan_directory_empty() {
        let temp_dir = TempDir::new().unwrap();

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.total_files, 0);
        assert_eq!(result.root.children.len(), 0);
    }

    #[test]
    fn test_scan_directory_empty_subdirectories_not_included() {
        let temp_dir = TempDir::new().unwrap();
        fs::create_dir(temp_dir.path().join("empty_dir")).unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");

        let result = scan_directory(temp_dir.path()).unwrap();

        // Empty directory should not be included
        assert_eq!(result.root.children.len(), 1);
        assert!(!result.root.children[0].is_dir);
    }

    #[test]
    fn test_scan_directory_sorted_directories_first() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "zzz.md", "# File");
        create_test_file(&temp_dir, "aaa_dir/file.md", "# In dir");

        let result = scan_directory(temp_dir.path()).unwrap();

        // Directory should come before file
        assert!(result.root.children[0].is_dir);
        assert!(!result.root.children[1].is_dir);
    }

    #[test]
    fn test_scan_directory_sorted_alphabetically() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "zebra.md", "# Z");
        create_test_file(&temp_dir, "apple.md", "# A");
        create_test_file(&temp_dir, "monkey.md", "# M");

        let result = scan_directory(temp_dir.path()).unwrap();

        assert_eq!(result.root.children[0].name, "apple.md");
        assert_eq!(result.root.children[1].name, "monkey.md");
        assert_eq!(result.root.children[2].name, "zebra.md");
    }

    #[test]
    fn test_scan_directory_sorted_case_insensitive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "Zebra.md", "# Z");
        create_test_file(&temp_dir, "apple.md", "# A");
        create_test_file(&temp_dir, "MONKEY.md", "# M");

        let result = scan_directory(temp_dir.path()).unwrap();

        // Should be sorted case-insensitively
        assert_eq!(result.root.children[0].name, "apple.md");
        assert_eq!(result.root.children[1].name, "MONKEY.md");
        assert_eq!(result.root.children[2].name, "Zebra.md");
    }

    #[test]
    fn test_scan_directory_not_found() {
        let result = scan_directory("/nonexistent/path");

        assert!(result.is_err());
        match result {
            Err(AppError::NotFound(_)) => assert!(true),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[test]
    fn test_scan_directory_not_a_directory() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("file.txt");
        fs::write(&file_path, "content").unwrap();

        let result = scan_directory(&file_path);

        assert!(result.is_err());
        match result {
            Err(AppError::InvalidOperation(_)) => assert!(true),
            _ => panic!("Expected InvalidOperation error"),
        }
    }

    // Test get_all_markdown_files()
    #[test]
    fn test_get_all_markdown_files_simple() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "another.md", "# Another");

        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_get_all_markdown_files_recursive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "root.md", "# Root");
        create_test_file(&temp_dir, "sub1/file1.md", "# File 1");
        create_test_file(&temp_dir, "sub1/sub2/file2.md", "# File 2");

        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        assert_eq!(files.len(), 3);
    }

    #[test]
    fn test_get_all_markdown_files_filters_non_markdown() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "test.txt", "Text");
        create_test_file(&temp_dir, "README", "Readme");

        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        assert_eq!(files.len(), 1);
    }

    #[test]
    fn test_get_all_markdown_files_skips_hidden() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "visible.md", "# Visible");
        create_test_file(&temp_dir, ".hidden.md", "# Hidden");
        create_test_file(&temp_dir, ".config/file.md", "# In hidden dir");

        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        // At minimum, should find the visible file
        assert!(files.len() >= 1);

        // Check that visible.md is included
        assert!(files.iter().any(|f| f.file_name().unwrap() == "visible.md"));

        // Check that .hidden.md is NOT included
        assert!(!files.iter().any(|f| f.file_name().unwrap() == ".hidden.md"));
    }

    #[test]
    fn test_get_all_markdown_files_empty_directory() {
        let temp_dir = TempDir::new().unwrap();

        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        assert_eq!(files.len(), 0);
    }

    #[test]
    fn test_get_all_markdown_files_not_found() {
        let result = get_all_markdown_files("/nonexistent/path");

        assert!(result.is_err());
        match result {
            Err(AppError::NotFound(_)) => assert!(true),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[test]
    fn test_get_all_markdown_files_returns_paths() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");

        let files = get_all_markdown_files(temp_dir.path()).unwrap();

        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("test.md"));
        assert!(files[0].is_absolute());
    }
}
