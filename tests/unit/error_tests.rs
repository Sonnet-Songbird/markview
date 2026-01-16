use markview::utils::error::AppError;
use std::io;

#[cfg(test)]
mod app_error_tests {
    use super::*;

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
        let app_err = AppError::PathError("Invalid path".to_string());

        let display = format!("{}", app_err);
        assert_eq!(display, "Path error: Invalid path");
    }

    #[test]
    fn test_not_found_error_display() {
        let app_err = AppError::NotFound("/path/to/file.md".to_string());

        let display = format!("{}", app_err);
        assert_eq!(display, "File not found: /path/to/file.md");
    }

    #[test]
    fn test_invalid_operation_error_display() {
        let app_err = AppError::InvalidOperation("Cannot perform action".to_string());

        let display = format!("{}", app_err);
        assert_eq!(display, "Invalid operation: Cannot perform action");
    }

    #[test]
    fn test_watcher_error_display() {
        let app_err = AppError::WatcherError("Watcher failed".to_string());

        let display = format!("{}", app_err);
        assert_eq!(display, "File watcher error: Watcher failed");
    }

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let app_err: AppError = io_err.into();

        match app_err {
            AppError::IoError(_) => {} // Success
            _ => panic!("Expected IoError variant"),
        }
    }

    #[test]
    fn test_error_trait_implementation() {
        let app_err = AppError::PathError("test".to_string());

        // Test that it implements std::error::Error
        let _: &dyn std::error::Error = &app_err;
    }

    #[test]
    fn test_serialize_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let app_err = AppError::IoError(io_err);

        let json = serde_json::to_string(&app_err).unwrap();
        assert!(json.contains("Filesystem error"));
    }

    #[test]
    fn test_serialize_path_error() {
        let app_err = AppError::PathError("Invalid path".to_string());

        let json = serde_json::to_string(&app_err).unwrap();
        assert_eq!(json, "\"Path error: Invalid path\"");
    }

    #[test]
    fn test_serialize_not_found_error() {
        let app_err = AppError::NotFound("/missing.md".to_string());

        let json = serde_json::to_string(&app_err).unwrap();
        assert_eq!(json, "\"File not found: /missing.md\"");
    }

    #[test]
    fn test_serialize_invalid_operation_error() {
        let app_err = AppError::InvalidOperation("Bad operation".to_string());

        let json = serde_json::to_string(&app_err).unwrap();
        assert_eq!(json, "\"Invalid operation: Bad operation\"");
    }

    #[test]
    fn test_serialize_watcher_error() {
        let app_err = AppError::WatcherError("Watch failed".to_string());

        let json = serde_json::to_string(&app_err).unwrap();
        assert_eq!(json, "\"File watcher error: Watch failed\"");
    }
}
