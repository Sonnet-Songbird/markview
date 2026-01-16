use markview::services::searcher::*;
use markview::utils::constants::{MAX_SEARCH_RESULTS_PER_FILE, MAX_TOTAL_SEARCH_RESULTS};
use std::fs;
use tempfile::TempDir;

#[cfg(test)]
mod searcher_integration_tests {
    use super::*;

    fn create_test_file(dir: &TempDir, path: &str, content: &str) {
        let file_path = dir.path().join(path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(file_path, content).unwrap();
    }

    // Test search_files_by_name()
    #[test]
    fn test_search_files_by_name_simple() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "example.md", "# Example");

        let results = search_files_by_name(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 1);
        assert!(results[0].name.contains("test"));
        assert!(results[0].line_number.is_none());
        assert!(results[0].line_content.is_none());
    }

    #[test]
    fn test_search_files_by_name_case_insensitive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "TestFile.md", "# Test");

        let results = search_files_by_name(temp_dir.path(), "testfile").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "TestFile.md");
    }

    #[test]
    fn test_search_files_by_name_partial_match() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "document.md", "# Doc");
        create_test_file(&temp_dir, "documentation.md", "# Docs");
        create_test_file(&temp_dir, "readme.md", "# Readme");

        let results = search_files_by_name(temp_dir.path(), "doc").unwrap();

        // Should match both files containing "doc"
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_files_by_name_no_match() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");

        let results = search_files_by_name(temp_dir.path(), "nonexistent").unwrap();

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_search_files_by_name_recursive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");
        create_test_file(&temp_dir, "subdir/test2.md", "# Test 2");
        create_test_file(&temp_dir, "subdir/nested/test3.md", "# Test 3");

        let results = search_files_by_name(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_search_files_by_name_query_stored() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");

        let results = search_files_by_name(temp_dir.path(), "test").unwrap();

        assert_eq!(results[0].query, "test");
    }

    // Test search_files_by_content()
    #[test]
    fn test_search_files_by_content_simple() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Hello World\nThis is a test");

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].line_number, Some(2));
        assert!(results[0].line_content.as_ref().unwrap().contains("test"));
    }

    #[test]
    fn test_search_files_by_content_case_insensitive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# HELLO World");

        let results = search_files_by_content(temp_dir.path(), "hello").unwrap();

        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_search_files_by_content_multiple_matches_same_file() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(
            &temp_dir,
            "test.md",
            "Line 1: test\nLine 2: another\nLine 3: test again",
        );

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        // Should find 2 lines with "test"
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].line_number, Some(1));
        assert_eq!(results[1].line_number, Some(3));
    }

    #[test]
    fn test_search_files_by_content_line_numbers_one_indexed() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "First line has match");

        let results = search_files_by_content(temp_dir.path(), "match").unwrap();

        // Line numbers should start at 1, not 0
        assert_eq!(results[0].line_number, Some(1));
    }

    #[test]
    fn test_search_files_by_content_max_results_per_file() {
        let temp_dir = TempDir::new().unwrap();

        // Create a file with more matches than MAX_SEARCH_RESULTS_PER_FILE
        let mut content = String::new();
        for i in 0..MAX_SEARCH_RESULTS_PER_FILE + 5 {
            content.push_str(&format!("Line {}: match\n", i));
        }
        create_test_file(&temp_dir, "test.md", &content);

        let results = search_files_by_content(temp_dir.path(), "match").unwrap();

        // Should be limited to MAX_SEARCH_RESULTS_PER_FILE
        assert_eq!(results.len(), MAX_SEARCH_RESULTS_PER_FILE);
    }

    #[test]
    fn test_search_files_by_content_multiple_files() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "file1.md", "# Test 1");
        create_test_file(&temp_dir, "file2.md", "# Test 2");
        create_test_file(&temp_dir, "file3.md", "# No match");

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        // Should find matches in 2 files
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_files_by_content_recursive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "root.md", "# Root test");
        create_test_file(&temp_dir, "sub/file.md", "# Sub test");

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_files_by_content_no_match() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Hello World");

        let results = search_files_by_content(temp_dir.path(), "nonexistent").unwrap();

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_search_files_by_content_trims_whitespace() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "   test with spaces   ");

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        // Line content should be trimmed
        assert_eq!(results[0].line_content, Some("test with spaces".to_string()));
    }

    #[test]
    fn test_search_files_by_content_empty_query() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");

        let results = search_files_by_content(temp_dir.path(), "").unwrap();

        // Empty query should match all lines
        assert!(results.len() > 0);
    }

    // Test search_combined()
    #[test]
    fn test_search_combined_filename_and_content() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Hello");
        create_test_file(&temp_dir, "example.md", "# This has test in content");

        let results = search_combined(temp_dir.path(), "test").unwrap();

        // Should find both: one by filename, one by content
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_combined_no_duplicates() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# This has test in content too");

        let results = search_combined(temp_dir.path(), "test").unwrap();

        // Should only return one result (no duplicate for same file)
        assert_eq!(results.len(), 1);
        // The filename match should be returned (no line_number)
        assert!(results[0].line_number.is_none());
    }

    #[test]
    fn test_search_combined_filename_priority() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "query.md", "# Has query in content");

        let results = search_combined(temp_dir.path(), "query").unwrap();

        // Filename match should come first (no line number)
        assert_eq!(results.len(), 1);
        assert!(results[0].line_number.is_none());
    }

    #[test]
    fn test_search_combined_max_total_results() {
        let temp_dir = TempDir::new().unwrap();

        // Create more files than MAX_TOTAL_SEARCH_RESULTS
        for i in 0..MAX_TOTAL_SEARCH_RESULTS + 10 {
            create_test_file(&temp_dir, &format!("test{}.md", i), "# Content");
        }

        let results = search_combined(temp_dir.path(), "test").unwrap();

        // Should be limited to MAX_TOTAL_SEARCH_RESULTS
        assert_eq!(results.len(), MAX_TOTAL_SEARCH_RESULTS);
    }

    #[test]
    fn test_search_combined_case_insensitive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "TEST.md", "# HELLO");
        create_test_file(&temp_dir, "example.md", "# HAS TEST");

        let results = search_combined(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_combined_empty_results() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "file.md", "# Content");

        let results = search_combined(temp_dir.path(), "nonexistent").unwrap();

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_search_combined_special_characters() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test-file.md", "# Test with special chars: []{} ");

        let results = search_combined(temp_dir.path(), "test-file").unwrap();

        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_search_combined_unicode() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "한글.md", "# 한글 테스트");

        let results = search_combined(temp_dir.path(), "한글").unwrap();

        // search_combined deduplicates results - same file found by filename and content
        // returns only once (the filename match, which comes first)
        assert_eq!(results.len(), 1);
        assert!(results[0].path.contains("한글.md"));
    }

    #[test]
    fn test_search_combined_returns_paths() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "# Test");

        let results = search_combined(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 1);
        assert!(results[0].path.contains("test.md"));
    }

    // Edge case tests
    #[test]
    fn test_search_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "empty.md", "");

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_search_very_long_line() {
        let temp_dir = TempDir::new().unwrap();
        let long_line = "a".repeat(10000) + "test" + &"b".repeat(10000);
        create_test_file(&temp_dir, "test.md", &long_line);

        let results = search_files_by_content(temp_dir.path(), "test").unwrap();

        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_search_newlines_in_content() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", "Line 1\n\nLine 3 with match\n");

        let results = search_files_by_content(temp_dir.path(), "match").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].line_number, Some(3));
    }
}
