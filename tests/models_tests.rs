use markview::models::file_tree::*;
use serde_json;

#[cfg(test)]
mod file_node_tests {
    use super::*;

    #[test]
    fn test_file_node_new_file() {
        let node = FileNode::new(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            false,
        );

        assert_eq!(node.path, "/path/to/file.md");
        assert_eq!(node.name, "file.md");
        assert!(!node.is_dir);
        assert_eq!(node.children.len(), 0);
    }

    #[test]
    fn test_file_node_new_directory() {
        let node = FileNode::new(
            "/path/to/dir".to_string(),
            "dir".to_string(),
            true,
        );

        assert_eq!(node.path, "/path/to/dir");
        assert_eq!(node.name, "dir");
        assert!(node.is_dir);
        assert_eq!(node.children.len(), 0);
    }

    #[test]
    fn test_file_node_add_child() {
        let mut parent = FileNode::new(
            "/path/to/dir".to_string(),
            "dir".to_string(),
            true,
        );

        let child = FileNode::new(
            "/path/to/dir/file.md".to_string(),
            "file.md".to_string(),
            false,
        );

        parent.add_child(child);

        assert_eq!(parent.children.len(), 1);
        assert_eq!(parent.children[0].name, "file.md");
    }

    #[test]
    fn test_file_node_add_multiple_children() {
        let mut parent = FileNode::new(
            "/path/to/dir".to_string(),
            "dir".to_string(),
            true,
        );

        for i in 1..=5 {
            let child = FileNode::new(
                format!("/path/to/dir/file{}.md", i),
                format!("file{}.md", i),
                false,
            );
            parent.add_child(child);
        }

        assert_eq!(parent.children.len(), 5);
    }

    #[test]
    fn test_file_node_sort_children_directories_first() {
        let mut parent = FileNode::new(
            "/path/to/dir".to_string(),
            "dir".to_string(),
            true,
        );

        // Add files and directories in mixed order
        parent.add_child(FileNode::new("/path/to/dir/file1.md".to_string(), "file1.md".to_string(), false));
        parent.add_child(FileNode::new("/path/to/dir/subdir".to_string(), "subdir".to_string(), true));
        parent.add_child(FileNode::new("/path/to/dir/file2.md".to_string(), "file2.md".to_string(), false));
        parent.add_child(FileNode::new("/path/to/dir/another".to_string(), "another".to_string(), true));

        parent.sort_children();

        // Directories should come first
        assert!(parent.children[0].is_dir);
        assert!(parent.children[1].is_dir);
        assert!(!parent.children[2].is_dir);
        assert!(!parent.children[3].is_dir);
    }

    #[test]
    fn test_file_node_sort_children_alphabetically() {
        let mut parent = FileNode::new(
            "/path/to/dir".to_string(),
            "dir".to_string(),
            true,
        );

        // Add files in reverse alphabetical order
        parent.add_child(FileNode::new("/path/to/dir/zebra.md".to_string(), "zebra.md".to_string(), false));
        parent.add_child(FileNode::new("/path/to/dir/apple.md".to_string(), "apple.md".to_string(), false));
        parent.add_child(FileNode::new("/path/to/dir/monkey.md".to_string(), "monkey.md".to_string(), false));

        parent.sort_children();

        assert_eq!(parent.children[0].name, "apple.md");
        assert_eq!(parent.children[1].name, "monkey.md");
        assert_eq!(parent.children[2].name, "zebra.md");
    }

    #[test]
    fn test_file_node_sort_children_case_insensitive() {
        let mut parent = FileNode::new(
            "/path/to/dir".to_string(),
            "dir".to_string(),
            true,
        );

        parent.add_child(FileNode::new("/path/to/dir/Zebra.md".to_string(), "Zebra.md".to_string(), false));
        parent.add_child(FileNode::new("/path/to/dir/apple.md".to_string(), "apple.md".to_string(), false));
        parent.add_child(FileNode::new("/path/to/dir/MONKEY.md".to_string(), "MONKEY.md".to_string(), false));

        parent.sort_children();

        // Should be sorted case-insensitively
        assert_eq!(parent.children[0].name, "apple.md");
        assert_eq!(parent.children[1].name, "MONKEY.md");
        assert_eq!(parent.children[2].name, "Zebra.md");
    }

    #[test]
    fn test_file_node_sort_children_recursive() {
        let mut root = FileNode::new("/root".to_string(), "root".to_string(), true);

        let mut subdir1 = FileNode::new("/root/subdir1".to_string(), "subdir1".to_string(), true);
        subdir1.add_child(FileNode::new("/root/subdir1/z.md".to_string(), "z.md".to_string(), false));
        subdir1.add_child(FileNode::new("/root/subdir1/a.md".to_string(), "a.md".to_string(), false));

        root.add_child(subdir1);
        root.add_child(FileNode::new("/root/file.md".to_string(), "file.md".to_string(), false));

        root.sort_children();

        // Check that subdirectory's children are also sorted
        assert_eq!(root.children[0].children[0].name, "a.md");
        assert_eq!(root.children[0].children[1].name, "z.md");
    }

    #[test]
    fn test_file_node_serialize() {
        let node = FileNode::new(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            false,
        );

        let json = serde_json::to_string(&node).unwrap();
        assert!(json.contains("\"path\":\"/path/to/file.md\""));
        assert!(json.contains("\"name\":\"file.md\""));
        assert!(json.contains("\"is_dir\":false"));
    }

    #[test]
    fn test_file_node_deserialize() {
        let json = r#"{
            "path": "/path/to/file.md",
            "name": "file.md",
            "is_dir": false
        }"#;

        let node: FileNode = serde_json::from_str(json).unwrap();
        assert_eq!(node.path, "/path/to/file.md");
        assert_eq!(node.name, "file.md");
        assert!(!node.is_dir);
    }

    #[test]
    fn test_file_node_serialize_skips_empty_children() {
        let node = FileNode::new(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            false,
        );

        let json = serde_json::to_string(&node).unwrap();
        // Empty children array should be omitted
        assert!(!json.contains("children"));
    }
}

#[cfg(test)]
mod file_tree_tests {
    use super::*;

    #[test]
    fn test_file_tree_new() {
        let root = FileNode::new("/root".to_string(), "root".to_string(), true);
        let tree = FileTree::new(root, 42);

        assert_eq!(tree.root.name, "root");
        assert_eq!(tree.total_files, 42);
    }

    #[test]
    fn test_file_tree_with_zero_files() {
        let root = FileNode::new("/root".to_string(), "root".to_string(), true);
        let tree = FileTree::new(root, 0);

        assert_eq!(tree.total_files, 0);
    }

    #[test]
    fn test_file_tree_serialize() {
        let root = FileNode::new("/root".to_string(), "root".to_string(), true);
        let tree = FileTree::new(root, 10);

        let json = serde_json::to_string(&tree).unwrap();
        assert!(json.contains("\"total_files\":10"));
        assert!(json.contains("\"root\""));
    }
}

#[cfg(test)]
mod search_result_tests {
    use super::*;

    #[test]
    fn test_search_result_from_filename() {
        let result = SearchResult::from_filename(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            "query".to_string(),
        );

        assert_eq!(result.path, "/path/to/file.md");
        assert_eq!(result.name, "file.md");
        assert_eq!(result.query, "query");
        assert!(result.line_number.is_none());
        assert!(result.line_content.is_none());
    }

    #[test]
    fn test_search_result_from_content() {
        let result = SearchResult::from_content(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            42,
            "This is the matching line".to_string(),
            "query".to_string(),
        );

        assert_eq!(result.path, "/path/to/file.md");
        assert_eq!(result.name, "file.md");
        assert_eq!(result.query, "query");
        assert_eq!(result.line_number, Some(42));
        assert_eq!(result.line_content, Some("This is the matching line".to_string()));
    }

    #[test]
    fn test_search_result_from_content_line_one() {
        let result = SearchResult::from_content(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            1,
            "First line".to_string(),
            "query".to_string(),
        );

        assert_eq!(result.line_number, Some(1));
    }

    #[test]
    fn test_search_result_serialize_filename() {
        let result = SearchResult::from_filename(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            "query".to_string(),
        );

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"path\":\"/path/to/file.md\""));
        assert!(json.contains("\"query\":\"query\""));
        // line_number and line_content should be omitted
        assert!(!json.contains("line_number"));
        assert!(!json.contains("line_content"));
    }

    #[test]
    fn test_search_result_serialize_content() {
        let result = SearchResult::from_content(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            42,
            "matching line".to_string(),
            "query".to_string(),
        );

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"line_number\":42"));
        assert!(json.contains("\"line_content\":\"matching line\""));
    }

    #[test]
    fn test_search_result_deserialize() {
        let json = r#"{
            "path": "/path/to/file.md",
            "name": "file.md",
            "line_number": 10,
            "line_content": "test line",
            "query": "test"
        }"#;

        let result: SearchResult = serde_json::from_str(json).unwrap();
        assert_eq!(result.path, "/path/to/file.md");
        assert_eq!(result.name, "file.md");
        assert_eq!(result.line_number, Some(10));
        assert_eq!(result.line_content, Some("test line".to_string()));
        assert_eq!(result.query, "test");
    }
}
