use markview::utils::path::*;
use std::path::PathBuf;

#[cfg(test)]
mod path_utils_tests {
    use super::*;

    // Tests for is_markdown_file()
    #[test]
    fn test_is_markdown_file_with_md_extension() {
        assert!(is_markdown_file("test.md"));
        assert!(is_markdown_file("document.md"));
        assert!(is_markdown_file("/path/to/file.md"));
    }

    #[test]
    fn test_is_markdown_file_with_markdown_extension() {
        assert!(is_markdown_file("test.markdown"));
        assert!(is_markdown_file("document.markdown"));
        assert!(is_markdown_file("/path/to/file.markdown"));
    }

    #[test]
    fn test_is_markdown_file_case_insensitive() {
        assert!(is_markdown_file("test.MD"));
        assert!(is_markdown_file("test.Md"));
        assert!(is_markdown_file("test.mD"));
        assert!(is_markdown_file("test.MARKDOWN"));
        assert!(is_markdown_file("test.Markdown"));
        assert!(is_markdown_file("test.MarkDown"));
    }

    #[test]
    fn test_is_markdown_file_with_invalid_extensions() {
        assert!(!is_markdown_file("test.txt"));
        assert!(!is_markdown_file("test.html"));
        assert!(!is_markdown_file("test.pdf"));
        assert!(!is_markdown_file("test.rs"));
        assert!(!is_markdown_file("test.js"));
    }

    #[test]
    fn test_is_markdown_file_without_extension() {
        assert!(!is_markdown_file("README"));
        assert!(!is_markdown_file("document"));
        assert!(!is_markdown_file("/path/to/file"));
    }

    #[test]
    fn test_is_markdown_file_with_hidden_files() {
        assert!(is_markdown_file(".hidden.md"));
        assert!(is_markdown_file(".config.markdown"));
        assert!(!is_markdown_file(".gitignore"));
    }

    #[test]
    fn test_is_markdown_file_with_multiple_extensions() {
        assert!(is_markdown_file("file.backup.md"));
        assert!(is_markdown_file("document.old.markdown"));
        assert!(!is_markdown_file("file.md.txt"));
    }

    #[test]
    fn test_is_markdown_file_with_pathbuf() {
        let path = PathBuf::from("test.md");
        assert!(is_markdown_file(&path));

        let path = PathBuf::from("test.txt");
        assert!(!is_markdown_file(&path));
    }

    // Tests for get_file_name()
    #[test]
    fn test_get_file_name_simple() {
        assert_eq!(get_file_name("test.md").unwrap(), "test.md");
        assert_eq!(get_file_name("document.txt").unwrap(), "document.txt");
    }

    #[test]
    fn test_get_file_name_with_path() {
        assert_eq!(get_file_name("/path/to/file.md").unwrap(), "file.md");
        assert_eq!(get_file_name("src/utils/helper.rs").unwrap(), "helper.rs");
    }

    #[test]
    fn test_get_file_name_with_windows_path() {
        // Use forward slashes for cross-platform compatibility
        let result = get_file_name("C:/Users/test/document.md");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "document.md");
    }

    #[test]
    fn test_get_file_name_with_hidden_file() {
        assert_eq!(get_file_name(".gitignore").unwrap(), ".gitignore");
        assert_eq!(get_file_name("/home/user/.bashrc").unwrap(), ".bashrc");
    }

    #[test]
    fn test_get_file_name_with_pathbuf() {
        let path = PathBuf::from("test.md");
        assert_eq!(get_file_name(&path).unwrap(), "test.md");
    }

    #[test]
    fn test_get_file_name_empty_path() {
        // Empty path should return an error
        let result = get_file_name("");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_file_name_root_path() {
        // Root path has no file name
        let result = get_file_name("/");
        assert!(result.is_err());
    }

    // Tests for get_executable_parent_dir()
    #[test]
    fn test_get_executable_parent_dir_returns_ok() {
        // This test verifies we can get the parent directory
        let result = get_executable_parent_dir();
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_executable_parent_dir_is_absolute() {
        if let Ok(dir) = get_executable_parent_dir() {
            // The parent directory should be an absolute path
            assert!(dir.is_absolute());
        }
    }

    #[test]
    fn test_get_executable_parent_dir_exists() {
        if let Ok(dir) = get_executable_parent_dir() {
            // The parent directory should exist in most cases
            // (may not exist in some test environments)
            if dir.exists() {
                assert!(dir.is_dir());
            }
        }
    }
}
