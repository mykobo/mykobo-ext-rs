use mykobo_ext_rs::Error;
use std::io::{Error as IoError, ErrorKind};

#[test]
fn test_error_new() {
    let error = Error::new("Test error message".to_string());
    assert_eq!(error.message, "Test error message");
}

#[test]
fn test_error_display() {
    let error = Error::new("Display test".to_string());
    assert_eq!(format!("{}", error), "Display test");
}

#[test]
fn test_error_from_serde_json_error() {
    let invalid_json = "{ invalid json }";
    let json_error: Result<serde_json::Value, _> = serde_json::from_str(invalid_json);
    let json_error = json_error.unwrap_err();

    let error: Error = json_error.into();
    assert!(error.message.contains("A deserialisation error occurred"));
}

#[test]
fn test_error_from_io_error() {
    let io_error = IoError::new(ErrorKind::NotFound, "File not found");

    let error: Error = io_error.into();
    assert!(error.message.contains("An IO error occurred"));
    assert!(error.message.contains("File not found"));
}

#[test]
fn test_error_from_io_error_permission_denied() {
    let io_error = IoError::new(ErrorKind::PermissionDenied, "Access denied");

    let error: Error = io_error.into();
    assert!(error.message.contains("An IO error occurred"));
    assert!(error.message.contains("Access denied"));
}

#[test]
fn test_error_from_reqwest_status_code() {
    let status = reqwest::StatusCode::NOT_FOUND;

    let error: Error = status.into();
    assert!(
        error
            .message
            .contains("An HTTP error occurred with status code")
    );
    assert!(error.message.contains("404"));
}

#[test]
fn test_error_from_reqwest_status_code_unauthorized() {
    let status = reqwest::StatusCode::UNAUTHORIZED;

    let error: Error = status.into();
    assert!(error.message.contains("401"));
}

#[test]
fn test_error_from_reqwest_status_code_internal_server_error() {
    let status = reqwest::StatusCode::INTERNAL_SERVER_ERROR;

    let error: Error = status.into();
    assert!(error.message.contains("500"));
}

#[test]
fn test_error_debug_format() {
    let error = Error::new("Debug test".to_string());
    let debug_str = format!("{:?}", error);
    assert!(debug_str.contains("Error"));
    assert!(debug_str.contains("Debug test"));
}
