use markview::services::searcher::{search_combined, search_files_by_content, search_files_by_name};
use std::fs;
use tempfile::TempDir;

fn create_test_files() -> TempDir {
    let temp_dir = TempDir::new().unwrap();
    let base = temp_dir.path();

    // Create test files with various content
    fs::write(base.join("apple.md"), "# Apple\nThis is about apples.").unwrap();
    fs::write(base.join("banana.md"), "# Banana\nBananas are yellow.").unwrap();
    fs::write(
        base.join("CHERRY.md"),
        "# Cherry\nCherries are red.\nLine 3 with keyword.",
    )
    .unwrap();

    fs::create_dir(base.join("fruits")).unwrap();
    fs::write(
        base.join("fruits/orange.md"),
        "# Orange\nOranges are citrus fruits.",
    )
    .unwrap();
    fs::write(
        base.join("fruits/grape.md"),
        "# Grape\nGrapes grow in bunches.",
    )
    .unwrap();

    fs::create_dir(base.join("search_test")).unwrap();
    fs::write(
        base.join("search_test/test_file.md"),
        "Line 1\nLine 2 with SEARCH term\nLine 3\nLine 4 with search term\nLine 5",
    )
    .unwrap();

    temp_dir
}

#[cfg(test)]
mod search_files_by_name_tests {
    use super::*;

    #[test]
    fn test_search_by_exact_name() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "apple").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "apple.md");
        assert!(results[0].line_number.is_none());
        assert!(results[0].line_content.is_none());
    }

    #[test]
    fn test_search_case_insensitive() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "APPLE").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "apple.md");
    }

    #[test]
    fn test_search_partial_match() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "app").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "apple.md");
    }

    #[test]
    fn test_search_no_results() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "watermelon").unwrap();

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_search_multiple_results() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "e").unwrap();

        // Should match: apple.md, CHERRY.md, orange.md, grape.md, test_file.md
        assert!(results.len() >= 4);
    }

    #[test]
    fn test_search_mixed_case_filename() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "cherry").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "CHERRY.md");
    }

    #[test]
    fn test_search_includes_subdirectories() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "orange").unwrap();

        assert_eq!(results.len(), 1);
        assert!(results[0].path.contains("orange.md"));
    }

    #[test]
    fn test_search_query_stored_in_result() {
        let temp_dir = create_test_files();
        let results = search_files_by_name(temp_dir.path(), "apple").unwrap();

        assert_eq!(results[0].query, "apple");
    }
}

#[cfg(test)]
mod search_files_by_content_tests {
    use super::*;

    #[test]
    fn test_search_content_single_match() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "yellow").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "banana.md");
        assert_eq!(results[0].line_number, Some(2));
        assert!(results[0].line_content.as_ref().unwrap().contains("yellow"));
    }

    #[test]
    fn test_search_content_case_insensitive() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "YELLOW").unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "banana.md");
    }

    #[test]
    fn test_search_content_multiple_files() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "are").unwrap();

        // Should find matches in banana.md, CHERRY.md, orange.md
        assert!(results.len() >= 3);
    }

    #[test]
    fn test_search_content_multiple_lines_same_file() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "search").unwrap();

        // Should find 2 matches in test_file.md (lines 2 and 4)
        let test_file_results: Vec<_> = results
            .iter()
            .filter(|r| r.name == "test_file.md")
            .collect();

        assert_eq!(test_file_results.len(), 2);
        assert_eq!(test_file_results[0].line_number, Some(2));
        assert_eq!(test_file_results[1].line_number, Some(4));
    }

    #[test]
    fn test_search_content_line_numbers_one_indexed() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "Line 1").unwrap();

        assert_eq!(results[0].line_number, Some(1)); // Not 0
    }

    #[test]
    fn test_search_content_no_results() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "nonexistent").unwrap();

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_search_content_trims_whitespace() {
        let temp_dir = create_test_files();
        let results = search_files_by_content(temp_dir.path(), "Line 1").unwrap();

        // Line content should be trimmed
        let content = results[0].line_content.as_ref().unwrap();
        assert_eq!(content, "Line 1");
    }

    #[test]
    fn test_search_content_respects_max_per_file() {
        let temp_dir = TempDir::new().unwrap();

        // Create a file with many matching lines
        let mut content = String::new();
        for i in 1..=20 {
            content.push_str(&format!("Line {} with match keyword\n", i));
        }
        fs::write(temp_dir.path().join("many_matches.md"), content).unwrap();

        let results = search_files_by_content(temp_dir.path(), "match").unwrap();

        // Should be limited to MAX_SEARCH_RESULTS_PER_FILE (10)
        assert_eq!(results.len(), 10);
    }
}

#[cfg(test)]
mod search_combined_tests {
    use super::*;

    #[test]
    fn test_combined_search_includes_filename_matches() {
        let temp_dir = create_test_files();
        let results = search_combined(temp_dir.path(), "apple").unwrap();

        // Should find apple.md by filename
        assert!(results.iter().any(|r| r.name == "apple.md" && r.line_number.is_none()));
    }

    #[test]
    fn test_combined_search_includes_content_matches() {
        let temp_dir = create_test_files();
        let results = search_combined(temp_dir.path(), "citrus").unwrap();

        // Should find orange.md by content
        assert!(results.iter().any(|r| r.name == "orange.md" && r.line_number.is_some()));
    }

    #[test]
    fn test_combined_search_avoids_duplicates() {
        let temp_dir = create_test_files();
        let results = search_combined(temp_dir.path(), "apple").unwrap();

        // Should not duplicate apple.md if it matches both filename and content
        let apple_count = results.iter().filter(|r| r.name == "apple.md").count();
        assert_eq!(apple_count, 1);
    }

    #[test]
    fn test_combined_search_filename_match_has_priority() {
        let temp_dir = create_test_files();
        let results = search_combined(temp_dir.path(), "apple").unwrap();

        // apple.md should appear as filename match (no line number)
        let apple_result = results.iter().find(|r| r.name == "apple.md").unwrap();
        assert!(apple_result.line_number.is_none());
    }

    #[test]
    fn test_combined_search_respects_max_total_results() {
        let temp_dir = TempDir::new().unwrap();

        // Create many files
        for i in 1..=150 {
            fs::write(
                temp_dir.path().join(format!("file{}.md", i)),
                "content with keyword",
            )
            .unwrap();
        }

        let results = search_combined(temp_dir.path(), "keyword").unwrap();

        // Should be limited to MAX_TOTAL_SEARCH_RESULTS (100)
        assert!(results.len() <= 100);
    }

    #[test]
    fn test_combined_search_empty_query() {
        let temp_dir = create_test_files();
        let results = search_combined(temp_dir.path(), "").unwrap();

        // Empty query should match everything (or nothing, depending on implementation)
        // Based on the code, empty string will match all files
        assert!(results.len() > 0);
    }

    #[test]
    fn test_combined_search_special_characters() {
        let temp_dir = TempDir::new().unwrap();
        fs::write(temp_dir.path().join("special.md"), "Line with [brackets]").unwrap();

        let results = search_combined(temp_dir.path(), "[brackets]").unwrap();

        assert!(results.len() > 0);
    }
}
