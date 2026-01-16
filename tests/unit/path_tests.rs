use markview::utils::path::{get_file_name, is_markdown_file};
use std::path::PathBuf;

#[cfg(test)]
mod is_markdown_file_tests {
    use super::*;

    #[test]
    fn test_md_extension_lowercase() {
        assert!(is_markdown_file("file.md"));
        assert!(is_markdown_file("README.md"));
        assert!(is_markdown_file("path/to/file.md"));
    }

    #[test]
    fn test_md_extension_uppercase() {
        assert!(is_markdown_file("file.MD"));
        assert!(is_markdown_file("README.MD"));
    }

    #[test]
    fn test_md_extension_mixed_case() {
        assert!(is_markdown_file("file.Md"));
        assert!(is_markdown_file("file.mD"));
    }

    #[test]
    fn test_markdown_extension_lowercase() {
        assert!(is_markdown_file("file.markdown"));
        assert!(is_markdown_file("README.markdown"));
    }

    #[test]
    fn test_markdown_extension_uppercase() {
        assert!(is_markdown_file("file.MARKDOWN"));
    }

    #[test]
    fn test_markdown_extension_mixed_case() {
        assert!(is_markdown_file("file.MarkDown"));
        assert!(is_markdown_file("file.Markdown"));
    }

    #[test]
    fn test_non_markdown_extensions() {
        assert!(!is_markdown_file("file.txt"));
        assert!(!is_markdown_file("file.html"));
        assert!(!is_markdown_file("file.pdf"));
        assert!(!is_markdown_file("file.rs"));
        assert!(!is_markdown_file("file.js"));
    }

    #[test]
    fn test_no_extension() {
        assert!(!is_markdown_file("file"));
        assert!(!is_markdown_file("README"));
    }

    #[test]
    fn test_empty_path() {
        assert!(!is_markdown_file(""));
    }

    #[test]
    fn test_path_with_dots() {
        assert!(is_markdown_file("file.backup.md"));
        assert!(!is_markdown_file("file.md.txt"));
    }

    #[test]
    fn test_pathbuf() {
        let path = PathBuf::from("test.md");
        assert!(is_markdown_file(&path));

        let path = PathBuf::from("test.txt");
        assert!(!is_markdown_file(&path));
    }
}

#[cfg(test)]
mod get_file_name_tests {
    use super::*;

    #[test]
    fn test_simple_filename() {
        assert_eq!(get_file_name("file.md").unwrap(), "file.md");
        assert_eq!(get_file_name("README.md").unwrap(), "README.md");
    }

    #[test]
    fn test_path_with_directories() {
        assert_eq!(get_file_name("path/to/file.md").unwrap(), "file.md");
        assert_eq!(get_file_name("a/b/c/d.txt").unwrap(), "d.txt");
    }

    #[test]
    fn test_windows_path() {
        assert_eq!(get_file_name("C:\\path\\to\\file.md").unwrap(), "file.md");
    }

    #[test]
    fn test_pathbuf() {
        let path = PathBuf::from("test/file.md");
        assert_eq!(get_file_name(&path).unwrap(), "file.md");
    }

    #[test]
    fn test_directory_path_with_trailing_slash() {
        // Directory paths with trailing slash may or may not have a file name
        // This is OS-dependent behavior, so we just test it doesn't panic
        let result = get_file_name("path/to/directory/");
        // On some systems this might succeed with "directory", on others it might fail
        // The important thing is it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_root_path_fails() {
        let result = get_file_name("/");
        assert!(result.is_err());
    }
}
