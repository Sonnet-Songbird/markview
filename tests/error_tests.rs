use markview::utils::error::*;
use std::io;

#[cfg(test)]
mod error_tests {
    use super::*;

    // Display trait tests
    #[test]
    fn test_io_error_display() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let app_err = AppError::IoError(io_err);
        let display = format!("{}", app_err);

        assert!(display.contains("Filesystem error"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_path_error_display() {
        let app_err = AppError::PathError("Invalid path format".to_string());
        let display = format!("{}", app_err);

        assert_eq!(display, "Path error: Invalid path format");
    }

    #[test]
    fn test_not_found_error_display() {
        let app_err = AppError::NotFound("/path/to/missing/file.md".to_string());
        let display = format!("{}", app_err);

        assert_eq!(display, "File not found: /path/to/missing/file.md");
    }

    #[test]
    fn test_invalid_operation_error_display() {
        let app_err = AppError::InvalidOperation("Cannot read directory as file".to_string());
        let display = format!("{}", app_err);

        assert_eq!(display, "Invalid operation: Cannot read directory as file");
    }

    #[test]
    fn test_watcher_error_display() {
        let app_err = AppError::WatcherError("Failed to watch directory".to_string());
        let display = format!("{}", app_err);

        assert_eq!(display, "File watcher error: Failed to watch directory");
    }

    // From trait tests
    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let app_err: AppError = io_err.into();

        match app_err {
            AppError::IoError(_) => assert!(true),
            _ => panic!("Expected IoError variant"),
        }

        let display = format!("{}", app_err);
        assert!(display.contains("Filesystem error"));
    }

    #[test]
    fn test_from_io_error_not_found() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "no such file");
        let app_err: AppError = AppError::from(io_err);

        assert!(matches!(app_err, AppError::IoError(_)));
    }

    // Serialize trait tests
    #[test]
    fn test_serialize_path_error() {
        let app_err = AppError::PathError("test error".to_string());
        let serialized = serde_json::to_string(&app_err).unwrap();

        assert_eq!(serialized, "\"Path error: test error\"");
    }

    #[test]
    fn test_serialize_not_found() {
        let app_err = AppError::NotFound("/missing/file.md".to_string());
        let serialized = serde_json::to_string(&app_err).unwrap();

        assert_eq!(serialized, "\"File not found: /missing/file.md\"");
    }

    #[test]
    fn test_serialize_invalid_operation() {
        let app_err = AppError::InvalidOperation("test operation".to_string());
        let serialized = serde_json::to_string(&app_err).unwrap();

        assert_eq!(serialized, "\"Invalid operation: test operation\"");
    }

    #[test]
    fn test_serialize_watcher_error() {
        let app_err = AppError::WatcherError("watcher failed".to_string());
        let serialized = serde_json::to_string(&app_err).unwrap();

        assert_eq!(serialized, "\"File watcher error: watcher failed\"");
    }

    // AppResult tests
    #[test]
    fn test_app_result_ok() {
        let result: AppResult<i32> = Ok(42);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }

    #[test]
    fn test_app_result_err() {
        let result: AppResult<i32> = Err(AppError::PathError("test".to_string()));
        assert!(result.is_err());
    }

    #[test]
    fn test_app_result_with_question_mark() {
        fn test_function() -> AppResult<String> {
            let io_err = io::Error::new(io::ErrorKind::NotFound, "test");
            Err(AppError::from(io_err))?
        }

        let result = test_function();
        assert!(result.is_err());
    }

    // Error trait implementation
    #[test]
    fn test_error_trait_source() {
        let app_err = AppError::PathError("test".to_string());
        // AppError implements std::error::Error
        let _err: &dyn std::error::Error = &app_err;
    }

    // Debug trait tests
    #[test]
    fn test_debug_format() {
        let app_err = AppError::PathError("test error".to_string());
        let debug = format!("{:?}", app_err);

        assert!(debug.contains("PathError"));
        assert!(debug.contains("test error"));
    }

    #[test]
    fn test_all_variants_are_debug() {
        let errors = vec![
            AppError::IoError(io::Error::new(io::ErrorKind::Other, "test")),
            AppError::PathError("test".to_string()),
            AppError::NotFound("test".to_string()),
            AppError::InvalidOperation("test".to_string()),
            AppError::WatcherError("test".to_string()),
        ];

        for err in errors {
            let debug_str = format!("{:?}", err);
            assert!(!debug_str.is_empty());
        }
    }
}
