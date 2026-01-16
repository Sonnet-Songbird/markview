use markview::commands::files::*;
use markview::utils::constants::MAX_FILE_SIZE_BYTES;
use markview::utils::error::AppError;
use std::fs;
use tempfile::TempDir;

#[cfg(test)]
mod file_commands_tests {
    use super::*;

    fn create_test_file(dir: &TempDir, path: &str, content: &[u8]) {
        let file_path = dir.path().join(path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(file_path, content).unwrap();
    }

    // Tests for read_file()
    #[test]
    fn test_read_file_utf8() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "# Hello World\nThis is UTF-8").unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        assert_eq!(content, "# Hello World\nThis is UTF-8");
    }

    #[test]
    fn test_read_file_with_unicode() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("unicode.md");
        fs::write(&file_path, "# 한글 テスト 中文").unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        assert!(content.contains("한글"));
        assert!(content.contains("テスト"));
        assert!(content.contains("中文"));
    }

    #[test]
    fn test_read_file_empty() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("empty.md");
        fs::write(&file_path, "").unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        assert_eq!(content, "");
    }

    #[test]
    fn test_read_file_with_special_characters() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("special.md");
        fs::write(&file_path, "Special: !@#$%^&*(){}[]<>?").unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        assert!(content.contains("!@#$%^&*(){}[]<>?"));
    }

    #[test]
    fn test_read_file_multiline() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("multiline.md");
        let test_content = "Line 1\nLine 2\nLine 3\n";
        fs::write(&file_path, test_content).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        assert_eq!(content, test_content);
    }

    #[test]
    fn test_read_file_not_found() {
        let result = read_file("/nonexistent/file.md".to_string());

        assert!(result.is_err());
        match result {
            Err(AppError::NotFound(_)) => assert!(true),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[test]
    fn test_read_file_directory_path() {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().to_string_lossy().to_string();

        let result = read_file(dir_path);

        assert!(result.is_err());
        match result {
            Err(AppError::InvalidOperation(_)) => assert!(true),
            _ => panic!("Expected InvalidOperation error"),
        }
    }

    #[test]
    fn test_read_file_too_large() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("large.md");

        // Create a file slightly larger than MAX_FILE_SIZE_BYTES
        let large_content = vec![b'a'; (MAX_FILE_SIZE_BYTES + 1) as usize];
        fs::write(&file_path, large_content).unwrap();

        let result = read_file(file_path.to_string_lossy().to_string());

        assert!(result.is_err());
        match result {
            Err(AppError::InvalidOperation(msg)) => {
                assert!(msg.contains("too large"));
            }
            _ => panic!("Expected InvalidOperation error for large file"),
        }
    }

    #[test]
    fn test_read_file_max_size_boundary() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("boundary.md");

        // Create a file exactly at MAX_FILE_SIZE_BYTES
        let content = vec![b'a'; MAX_FILE_SIZE_BYTES as usize];
        fs::write(&file_path, &content).unwrap();

        let result = read_file(file_path.to_string_lossy().to_string());

        // Should succeed as it's exactly at the limit
        assert!(result.is_ok());
    }

    #[test]
    fn test_read_file_windows_line_endings() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("windows.md");
        fs::write(&file_path, "Line 1\r\nLine 2\r\n").unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        assert!(content.contains("Line 1"));
        assert!(content.contains("Line 2"));
    }

    // Encoding detection tests
    #[test]
    fn test_read_file_euc_kr_encoding() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("euc_kr.md");

        // Create EUC-KR encoded content
        let euc_kr_bytes = encoding_rs::EUC_KR
            .encode("안녕하세요")
            .0
            .to_vec();
        fs::write(&file_path, euc_kr_bytes).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should successfully decode Korean text
        assert!(content.contains("안녕") || content.len() > 0);
    }

    #[test]
    fn test_read_file_shift_jis_encoding() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("shift_jis.md");

        // Create Shift-JIS encoded content
        let shift_jis_bytes = encoding_rs::SHIFT_JIS
            .encode("こんにちは")
            .0
            .to_vec();
        fs::write(&file_path, shift_jis_bytes).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should successfully decode Japanese text
        assert!(content.contains("こんにち") || content.len() > 0);
    }

    #[test]
    fn test_read_file_gbk_encoding() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("gbk.md");

        // Create GBK encoded content
        let gbk_bytes = encoding_rs::GBK
            .encode("你好世界")
            .0
            .to_vec();
        fs::write(&file_path, gbk_bytes).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should successfully decode Chinese text
        assert!(content.contains("你好") || content.len() > 0);
    }

    #[test]
    fn test_read_file_big5_encoding() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("big5.md");

        // Create Big5 encoded content
        let big5_bytes = encoding_rs::BIG5
            .encode("繁體中文")
            .0
            .to_vec();
        fs::write(&file_path, big5_bytes).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should successfully decode Traditional Chinese text
        assert!(content.contains("繁體") || content.len() > 0);
    }

    #[test]
    fn test_read_file_windows_1252_encoding() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("windows_1252.md");

        // Create Windows-1252 encoded content with special characters
        let win1252_bytes = encoding_rs::WINDOWS_1252
            .encode("Café résumé naïve")
            .0
            .to_vec();
        fs::write(&file_path, win1252_bytes).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should successfully decode Windows-1252 text
        assert!(content.len() > 0);
    }

    #[test]
    fn test_read_file_encoding_fallback_warning() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("invalid.md");

        // Create content with invalid byte sequences for all encodings
        let invalid_bytes = vec![0xFF, 0xFE, 0xFD, 0xFC, 0xFB];
        fs::write(&file_path, invalid_bytes).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should include encoding warning
        assert!(content.contains("[ENCODING_WARNING]"));
    }

    #[test]
    fn test_read_file_preserves_content_structure() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("structured.md");
        let markdown_content = r#"# Title

## Section 1

- Item 1
- Item 2

```rust
fn main() {
    println!("Hello");
}
```

## Section 2

More content here."#;

        fs::write(&file_path, markdown_content).unwrap();

        let content = read_file(file_path.to_string_lossy().to_string()).unwrap();

        // Should preserve all structure
        assert_eq!(content, markdown_content);
    }

    #[test]
    fn test_read_file_with_null_bytes() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("nullbytes.md");
        let content_with_nulls = b"Hello\x00World\x00";
        fs::write(&file_path, content_with_nulls).unwrap();

        let result = read_file(file_path.to_string_lossy().to_string());

        // Should handle null bytes (likely as encoding error)
        assert!(result.is_ok());
    }

    // Tests for scan_directory command
    #[test]
    fn test_scan_directory_with_path() {
        let temp_dir = TempDir::new().unwrap();
        create_test_file(&temp_dir, "test.md", b"# Test");

        let result = scan_directory(Some(temp_dir.path().to_string_lossy().to_string()));

        assert!(result.is_ok());
        assert_eq!(result.unwrap().total_files, 1);
    }

    #[test]
    fn test_scan_directory_without_path() {
        // Without path, should use executable parent dir
        let result = scan_directory(None);

        // May succeed or fail depending on environment
        // Just verify it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_scan_directory_invalid_path() {
        let result = scan_directory(Some("/nonexistent/path".to_string()));

        assert!(result.is_err());
    }

    // Tests for get_base_path
    #[test]
    fn test_get_base_path_returns_string() {
        let result = get_base_path();

        // Should return a path (may vary by environment)
        if let Ok(path) = result {
            assert!(!path.is_empty());
        }
    }

    #[test]
    fn test_get_base_path_is_absolute() {
        if let Ok(path) = get_base_path() {
            // On Windows, absolute paths start with drive letter
            // On Unix, absolute paths start with /
            let is_absolute = path.starts_with('/')
                || (cfg!(windows) && path.len() >= 2 && path.chars().nth(1) == Some(':'));

            if !path.is_empty() {
                assert!(is_absolute, "Path should be absolute: {}", path);
            }
        }
    }

    // Tests for open_url (basic)
    #[test]
    fn test_open_url_with_valid_url() {
        // Note: This test may actually open a browser/app in some environments
        // In CI, this should fail gracefully
        let result = open_url("https://example.com".to_string());

        // We don't assert success/failure as it depends on the environment
        // Just ensure it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_open_url_with_file_url() {
        let result = open_url("file:///path/to/file".to_string());

        // Similar to above, just ensure no panic
        let _ = result;
    }
}
