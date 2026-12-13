use super::helpers::{
    classify_ytdlp_error, is_retryable_download_error, parse_progress_line, stderr_tail,
    validate_task_id,
};
use super::models::DownloadErrorCode;
use crate::services::errors::ServiceError;

#[test]
fn test_parse_progress_line() {
    let line = "download-progress:45.5%|1048576|2097152";
    let (progress, downloaded, total) = parse_progress_line(line).unwrap();
    assert!((progress - 0.455).abs() < 0.0001);
    assert_eq!(downloaded, 1048576);
    assert_eq!(total, 2097152);

    assert!(parse_progress_line("invalid line").is_none());
    assert!(parse_progress_line("").is_none());
}

#[test]
fn test_classify_ytdlp_error() {
    assert_eq!(
        classify_ytdlp_error("ERROR: Requested format is not available"),
        DownloadErrorCode::FormatUnavailable
    );
    assert_eq!(
        classify_ytdlp_error("ERROR: [youtube] x: Private video. Sign in to confirm"),
        DownloadErrorCode::PrivateOrRestricted
    );
    assert_eq!(
        classify_ytdlp_error("ERROR: unable to download video data: HTTP Error 403: Forbidden"),
        DownloadErrorCode::Forbidden
    );
    assert_eq!(
        classify_ytdlp_error("ERROR: [youtube] x: Video unavailable"),
        DownloadErrorCode::VideoUnavailable
    );
    assert_eq!(
        classify_ytdlp_error("ERROR: [youtube] x: This is a live stream. Downloading is not supported"),
        DownloadErrorCode::LiveUnsupported
    );
    assert_eq!(
        classify_ytdlp_error("ERROR: Temporary failure in name resolution"),
        DownloadErrorCode::NetworkError
    );
    assert_eq!(
        classify_ytdlp_error("ERROR: some unexpected failure"),
        DownloadErrorCode::Unknown
    );
    assert_eq!(classify_ytdlp_error(""), DownloadErrorCode::Unknown);
}

#[test]
fn test_stderr_tail_keeps_last_non_empty_lines() {
    let output = "line1\n\nline2\nline3\nline4\n";
    assert_eq!(stderr_tail(output, 2), "line3\nline4");
    assert_eq!(stderr_tail(output, 10), "line1\nline2\nline3\nline4");
    assert_eq!(stderr_tail("", 10), "");
}

#[test]
fn test_retryable_download_errors() {
    assert!(is_retryable_download_error(DownloadErrorCode::Forbidden));
    assert!(is_retryable_download_error(DownloadErrorCode::NetworkError));
    assert!(is_retryable_download_error(
        DownloadErrorCode::FormatUnavailable
    ));
    assert!(is_retryable_download_error(DownloadErrorCode::Unknown));

    assert!(!is_retryable_download_error(
        DownloadErrorCode::VideoUnavailable
    ));
    assert!(!is_retryable_download_error(
        DownloadErrorCode::PrivateOrRestricted
    ));
    assert!(!is_retryable_download_error(DownloadErrorCode::InvalidUrl));
    assert!(!is_retryable_download_error(DownloadErrorCode::StorageError));
}

#[test]
fn test_validate_task_id() {
    assert_eq!(validate_task_id("task_123").unwrap(), "task_123");
    assert!(matches!(
        validate_task_id("../traversal"),
        Err(ServiceError::Validation(_))
    ));
    assert!(matches!(
        validate_task_id(""),
        Err(ServiceError::Validation(_))
    ));
}
