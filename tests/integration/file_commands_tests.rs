use markview::commands::files::read_file;
use std::fs;
use tempfile::TempDir;

fn create_test_files() -> TempDir {
    let temp_dir = TempDir::new().unwrap();
    let base = temp_dir.path();

    // UTF-8 file
    fs::write(base.join("utf8.md"), "# UTF-8 File\nこんにちは世界").unwrap();

    // ASCII file
    fs::write(base.join("ascii.md"), "# Simple ASCII File\nHello World").unwrap();

    // Large file (over 10MB)
    let large_content = "x".repeat(11 * 1024 * 1024); // 11 MB
    fs::write(base.join("large.md"), large_content).unwrap();

    // Empty file
    fs::write(base.join("empty.md"), "").unwrap();

    // File with special characters
    fs::write(
        base.join("special.md"),
        "# Special\n<script>alert('test')</script>",
    )
    .unwrap();

    temp_dir
}

#[cfg(test)]
mod read_file_tests {
    use super::*;

    #[test]
    fn test_read_utf8_file() {
        let temp_dir = create_test_files();
        let path = temp_dir.path().join("utf8.md").to_str().unwrap().to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        assert!(content.contains("UTF-8 File"));
        assert!(content.contains("こんにちは世界"));
    }

    #[test]
    fn test_read_ascii_file() {
        let temp_dir = create_test_files();
        let path = temp_dir
            .path()
            .join("ascii.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        assert!(content.contains("Simple ASCII File"));
        assert!(content.contains("Hello World"));
    }

    #[test]
    fn test_read_nonexistent_file() {
        let result = read_file("/nonexistent/file/path.md".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_read_directory_path() {
        let temp_dir = create_test_files();
        let dir_path = temp_dir.path().to_str().unwrap().to_string();

        let result = read_file(dir_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_read_file_too_large() {
        let temp_dir = create_test_files();
        let path = temp_dir
            .path()
            .join("large.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_err());

        let err_msg = format!("{}", result.unwrap_err());
        assert!(err_msg.contains("too large") || err_msg.contains("10MB"));
    }

    #[test]
    fn test_read_empty_file() {
        let temp_dir = create_test_files();
        let path = temp_dir
            .path()
            .join("empty.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        assert_eq!(content, "");
    }

    #[test]
    fn test_read_file_with_special_characters() {
        let temp_dir = create_test_files();
        let path = temp_dir
            .path()
            .join("special.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        assert!(content.contains("<script>"));
        assert!(content.contains("alert"));
    }

    #[test]
    fn test_read_file_with_newlines() {
        let temp_dir = TempDir::new().unwrap();
        let content = "Line 1\nLine 2\nLine 3\n";
        fs::write(temp_dir.path().join("newlines.md"), content).unwrap();

        let path = temp_dir
            .path()
            .join("newlines.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let read_content = result.unwrap();
        assert_eq!(read_content, content);
    }

    #[test]
    fn test_read_file_with_unicode() {
        let temp_dir = TempDir::new().unwrap();
        let content = "Hello 世界 🌍 مرحبا שלום";
        fs::write(temp_dir.path().join("unicode.md"), content).unwrap();

        let path = temp_dir
            .path()
            .join("unicode.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let read_content = result.unwrap();
        assert_eq!(read_content, content);
    }

    #[test]
    #[cfg(unix)]
    fn test_read_file_permission_denied() {
        use std::os::unix::fs::PermissionsExt;

        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("noperm.md");
        fs::write(&file_path, "content").unwrap();

        // Remove read permissions
        let mut perms = fs::metadata(&file_path).unwrap().permissions();
        perms.set_mode(0o000);
        fs::set_permissions(&file_path, perms).unwrap();

        let path = file_path.to_str().unwrap().to_string();
        let result = read_file(path);
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod encoding_detection_tests {
    use super::*;

    #[test]
    fn test_latin1_encoding() {
        let temp_dir = TempDir::new().unwrap();

        // Create a file with Windows-1252 encoding (Latin-1)
        let bytes: Vec<u8> = vec![0x48, 0x65, 0x6C, 0x6C, 0x6F, 0xE9]; // "Helloé" in Windows-1252
        fs::write(temp_dir.path().join("latin1.md"), bytes).unwrap();

        let path = temp_dir
            .path()
            .join("latin1.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        // Should either decode correctly or show encoding warning
        assert!(content.contains("Hello") || content.contains("ENCODING_WARNING"));
    }

    #[test]
    fn test_encoding_fallback_shows_warning() {
        let temp_dir = TempDir::new().unwrap();

        // Create a file with invalid UTF-8 that can't be decoded by any encoding
        let bytes: Vec<u8> = vec![0xFF, 0xFE, 0xFD, 0xFC, 0xFB];
        fs::write(temp_dir.path().join("invalid.md"), bytes).unwrap();

        let path = temp_dir
            .path()
            .join("invalid.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        // Should show encoding warning when using lossy conversion
        assert!(content.contains("ENCODING_WARNING"));
    }

    #[test]
    fn test_utf8_bom() {
        let temp_dir = TempDir::new().unwrap();

        // UTF-8 with BOM
        let bytes: Vec<u8> = vec![0xEF, 0xBB, 0xBF, 0x48, 0x65, 0x6C, 0x6C, 0x6F]; // BOM + "Hello"
        fs::write(temp_dir.path().join("bom.md"), bytes).unwrap();

        let path = temp_dir.path().join("bom.md").to_str().unwrap().to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let content = result.unwrap();
        assert!(content.contains("Hello"));
    }

    #[test]
    fn test_mixed_content() {
        let temp_dir = TempDir::new().unwrap();

        // Create a file with mixed ASCII and UTF-8
        let content = "# English\n中文\n日本語\n한글\nالعربية";
        fs::write(temp_dir.path().join("mixed.md"), content).unwrap();

        let path = temp_dir
            .path()
            .join("mixed.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());

        let read_content = result.unwrap();
        assert!(read_content.contains("English"));
        assert!(read_content.contains("中文"));
    }
}

#[cfg(test)]
mod file_size_validation_tests {
    use super::*;

    #[test]
    fn test_exact_10mb_boundary() {
        let temp_dir = TempDir::new().unwrap();

        // Create exactly 10MB file
        let content = "x".repeat(10 * 1024 * 1024);
        fs::write(temp_dir.path().join("exact10mb.md"), content).unwrap();

        let path = temp_dir
            .path()
            .join("exact10mb.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        // Should succeed at exactly 10MB
        assert!(result.is_ok());
    }

    #[test]
    fn test_just_over_10mb() {
        let temp_dir = TempDir::new().unwrap();

        // Create 10MB + 1 byte file
        let content = "x".repeat(10 * 1024 * 1024 + 1);
        fs::write(temp_dir.path().join("over10mb.md"), content).unwrap();

        let path = temp_dir
            .path()
            .join("over10mb.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        // Should fail
        assert!(result.is_err());
    }

    #[test]
    fn test_small_file() {
        let temp_dir = TempDir::new().unwrap();

        // Create small file (1KB)
        let content = "x".repeat(1024);
        fs::write(temp_dir.path().join("small.md"), content).unwrap();

        let path = temp_dir
            .path()
            .join("small.md")
            .to_str()
            .unwrap()
            .to_string();

        let result = read_file(path);
        assert!(result.is_ok());
    }
}
