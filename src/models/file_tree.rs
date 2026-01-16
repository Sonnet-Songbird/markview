use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNode {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub children: Vec<FileNode>,
}

impl FileNode {
    pub fn new(path: String, name: String, is_dir: bool) -> Self {
        Self {
            path,
            name,
            is_dir,
            children: Vec::new(),
        }
    }

    pub fn add_child(&mut self, child: FileNode) {
        self.children.push(child);
    }

    pub fn sort_children(&mut self) {
        self.children.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });

        // Recursively sort children's children
        for child in &mut self.children {
            if child.is_dir {
                child.sort_children();
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTree {
    pub root: FileNode,
    pub total_files: usize,
}

impl FileTree {
    pub fn new(root: FileNode, total_files: usize) -> Self {
        Self { root, total_files }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub path: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_number: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_content: Option<String>,
    pub query: String,
}

impl SearchResult {
    pub fn from_filename(path: String, name: String, query: String) -> Self {
        Self {
            path,
            name,
            line_number: None,
            line_content: None,
            query,
        }
    }

    pub fn from_content(
        path: String,
        name: String,
        line_number: usize,
        line_content: String,
        query: String,
    ) -> Self {
        Self {
            path,
            name,
            line_number: Some(line_number),
            line_content: Some(line_content),
            query,
        }
    }
}
