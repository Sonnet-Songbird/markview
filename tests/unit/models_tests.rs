use markview::models::file_tree::{FileNode, FileTree, SearchResult};

#[cfg(test)]
mod file_node_tests {
    use super::*;

    #[test]
    fn test_new_file_node() {
        let node = FileNode::new(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            false,
        );

        assert_eq!(node.path, "/path/to/file.md");
        assert_eq!(node.name, "file.md");
        assert!(!node.is_dir);
        assert!(node.children.is_empty());
    }

    #[test]
    fn test_new_directory_node() {
        let node = FileNode::new("/path/to/dir".to_string(), "dir".to_string(), true);

        assert_eq!(node.path, "/path/to/dir");
        assert_eq!(node.name, "dir");
        assert!(node.is_dir);
        assert!(node.children.is_empty());
    }

    #[test]
    fn test_add_child() {
        let mut parent = FileNode::new("/path".to_string(), "path".to_string(), true);
        let child = FileNode::new("/path/file.md".to_string(), "file.md".to_string(), false);

        parent.add_child(child);

        assert_eq!(parent.children.len(), 1);
        assert_eq!(parent.children[0].name, "file.md");
    }

    #[test]
    fn test_add_multiple_children() {
        let mut parent = FileNode::new("/path".to_string(), "path".to_string(), true);

        parent.add_child(FileNode::new(
            "/path/file1.md".to_string(),
            "file1.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/file2.md".to_string(),
            "file2.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/subdir".to_string(),
            "subdir".to_string(),
            true,
        ));

        assert_eq!(parent.children.len(), 3);
    }

    #[test]
    fn test_sort_children_directories_first() {
        let mut parent = FileNode::new("/path".to_string(), "path".to_string(), true);

        // Add files first, then directories
        parent.add_child(FileNode::new(
            "/path/file.md".to_string(),
            "file.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/dir".to_string(),
            "dir".to_string(),
            true,
        ));

        parent.sort_children();

        // Directory should come first
        assert!(parent.children[0].is_dir);
        assert_eq!(parent.children[0].name, "dir");
        assert!(!parent.children[1].is_dir);
        assert_eq!(parent.children[1].name, "file.md");
    }

    #[test]
    fn test_sort_children_alphabetically() {
        let mut parent = FileNode::new("/path".to_string(), "path".to_string(), true);

        parent.add_child(FileNode::new(
            "/path/zebra.md".to_string(),
            "zebra.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/apple.md".to_string(),
            "apple.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/banana.md".to_string(),
            "banana.md".to_string(),
            false,
        ));

        parent.sort_children();

        assert_eq!(parent.children[0].name, "apple.md");
        assert_eq!(parent.children[1].name, "banana.md");
        assert_eq!(parent.children[2].name, "zebra.md");
    }

    #[test]
    fn test_sort_children_case_insensitive() {
        let mut parent = FileNode::new("/path".to_string(), "path".to_string(), true);

        parent.add_child(FileNode::new(
            "/path/Zebra.md".to_string(),
            "Zebra.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/apple.md".to_string(),
            "apple.md".to_string(),
            false,
        ));
        parent.add_child(FileNode::new(
            "/path/Banana.md".to_string(),
            "Banana.md".to_string(),
            false,
        ));

        parent.sort_children();

        assert_eq!(parent.children[0].name, "apple.md");
        assert_eq!(parent.children[1].name, "Banana.md");
        assert_eq!(parent.children[2].name, "Zebra.md");
    }

    #[test]
    fn test_sort_children_recursive() {
        let mut root = FileNode::new("/root".to_string(), "root".to_string(), true);

        // Create subdirectory with unsorted children
        let mut subdir = FileNode::new("/root/subdir".to_string(), "subdir".to_string(), true);
        subdir.add_child(FileNode::new(
            "/root/subdir/z.md".to_string(),
            "z.md".to_string(),
            false,
        ));
        subdir.add_child(FileNode::new(
            "/root/subdir/a.md".to_string(),
            "a.md".to_string(),
            false,
        ));

        root.add_child(subdir);

        root.sort_children();

        // Check that subdirectory's children are also sorted
        assert_eq!(root.children[0].children[0].name, "a.md");
        assert_eq!(root.children[0].children[1].name, "z.md");
    }

    #[test]
    fn test_serde_serialization() {
        let node = FileNode::new("/path/file.md".to_string(), "file.md".to_string(), false);

        let json = serde_json::to_string(&node).unwrap();
        assert!(json.contains("\"path\":\"/path/file.md\""));
        assert!(json.contains("\"name\":\"file.md\""));
        assert!(json.contains("\"is_dir\":false"));
    }

    #[test]
    fn test_serde_deserialization() {
        let json = r#"{"path":"/path/file.md","name":"file.md","is_dir":false}"#;
        let node: FileNode = serde_json::from_str(json).unwrap();

        assert_eq!(node.path, "/path/file.md");
        assert_eq!(node.name, "file.md");
        assert!(!node.is_dir);
        assert!(node.children.is_empty());
    }

    #[test]
    fn test_serde_children_omitted_when_empty() {
        let node = FileNode::new("/path/file.md".to_string(), "file.md".to_string(), false);

        let json = serde_json::to_string(&node).unwrap();
        assert!(!json.contains("\"children\""));
    }

    #[test]
    fn test_serde_children_included_when_not_empty() {
        let mut parent = FileNode::new("/path".to_string(), "path".to_string(), true);
        parent.add_child(FileNode::new(
            "/path/file.md".to_string(),
            "file.md".to_string(),
            false,
        ));

        let json = serde_json::to_string(&parent).unwrap();
        assert!(json.contains("\"children\""));
    }
}

#[cfg(test)]
mod file_tree_tests {
    use super::*;

    #[test]
    fn test_new_file_tree() {
        let root = FileNode::new("/root".to_string(), "root".to_string(), true);
        let tree = FileTree::new(root, 5);

        assert_eq!(tree.root.name, "root");
        assert_eq!(tree.total_files, 5);
    }

    #[test]
    fn test_file_tree_with_zero_files() {
        let root = FileNode::new("/empty".to_string(), "empty".to_string(), true);
        let tree = FileTree::new(root, 0);

        assert_eq!(tree.total_files, 0);
    }

    #[test]
    fn test_file_tree_serialization() {
        let root = FileNode::new("/root".to_string(), "root".to_string(), true);
        let tree = FileTree::new(root, 10);

        let json = serde_json::to_string(&tree).unwrap();
        assert!(json.contains("\"total_files\":10"));
    }
}

#[cfg(test)]
mod search_result_tests {
    use super::*;

    #[test]
    fn test_from_filename() {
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
    fn test_from_content() {
        let result = SearchResult::from_content(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            42,
            "This is the matching line".to_string(),
            "matching".to_string(),
        );

        assert_eq!(result.path, "/path/to/file.md");
        assert_eq!(result.name, "file.md");
        assert_eq!(result.query, "matching");
        assert_eq!(result.line_number, Some(42));
        assert_eq!(
            result.line_content,
            Some("This is the matching line".to_string())
        );
    }

    #[test]
    fn test_filename_result_serialization_omits_optional_fields() {
        let result = SearchResult::from_filename(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            "query".to_string(),
        );

        let json = serde_json::to_string(&result).unwrap();
        assert!(!json.contains("\"line_number\""));
        assert!(!json.contains("\"line_content\""));
    }

    #[test]
    fn test_content_result_serialization_includes_optional_fields() {
        let result = SearchResult::from_content(
            "/path/to/file.md".to_string(),
            "file.md".to_string(),
            42,
            "matching line".to_string(),
            "matching".to_string(),
        );

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"line_number\":42"));
        assert!(json.contains("\"line_content\":\"matching line\""));
    }

    #[test]
    fn test_search_result_deserialization() {
        let json = r#"{"path":"/path/file.md","name":"file.md","line_number":10,"line_content":"test","query":"test"}"#;
        let result: SearchResult = serde_json::from_str(json).unwrap();

        assert_eq!(result.path, "/path/file.md");
        assert_eq!(result.name, "file.md");
        assert_eq!(result.line_number, Some(10));
        assert_eq!(result.line_content, Some("test".to_string()));
        assert_eq!(result.query, "test");
    }
}
