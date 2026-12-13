use std::fs;
use std::path::{Path, PathBuf};

use crate::helpers::{extract_song_id, verify_regular_file_inside};
use crate::services::errors::ServiceError;

use super::models::DownloadErrorCode;

pub fn classify_ytdlp_error(output: &str) -> DownloadErrorCode {
    let lower = output.to_lowercase();

    if lower.contains("requested format is not available")
        || lower.contains("no video formats found")
        || lower.contains("no audio formats found")
    {
        return DownloadErrorCode::FormatUnavailable;
    }

    if lower.contains("private video")
        || lower.contains("private playlist")
        || lower.contains("sign in to confirm")
        || lower.contains("please sign in")
    {
        return DownloadErrorCode::PrivateOrRestricted;
    }

    if lower.contains("http error 403") || lower.contains("403: forbidden") || lower.contains("forbidden")
    {
        return DownloadErrorCode::Forbidden;
    }

    if lower.contains("live stream") {
        return DownloadErrorCode::LiveUnsupported;
    }

    if lower.contains("video unavailable")
        || lower.contains("this video is unavailable")
        || lower.contains("playlist does not exist")
        || lower.contains("has been blocked")
        || lower.contains("404")
    {
        return DownloadErrorCode::VideoUnavailable;
    }

    if lower.contains("timed out")
        || lower.contains("timeout")
        || lower.contains("name resolution")
        || lower.contains("unreachable")
        || lower.contains("connection reset")
        || lower.contains("connection aborted")
        || lower.contains("temporary failure")
    {
        return DownloadErrorCode::NetworkError;
    }

    DownloadErrorCode::Unknown
}

/// Errors worth re-extracting with a fresh yt-dlp process (and next client):
/// a new attempt negotiates new media URLs, unlike yt-dlp fragment retries.
pub fn is_retryable_download_error(code: DownloadErrorCode) -> bool {
    matches!(
        code,
        DownloadErrorCode::Forbidden
            | DownloadErrorCode::NetworkError
            | DownloadErrorCode::FormatUnavailable
            | DownloadErrorCode::Unknown
    )
}

pub fn stderr_tail(output: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

pub fn parse_progress_line(line: &str) -> Option<(f64, u64, u64)> {
    if let Some(rest) = line.strip_prefix("download-progress:") {
        let parts: Vec<&str> = rest.split('|').collect();
        if parts.len() == 3 {
            let percent_str = parts[0].trim().trim_end_matches('%').trim();
            let progress = percent_str.parse::<f64>().unwrap_or(0.0) / 100.0;
            let downloaded_bytes = parts[1].trim().parse::<u64>().unwrap_or(0);
            let total_bytes = parts[2].trim().parse::<u64>().unwrap_or(0);
            return Some((progress, downloaded_bytes, total_bytes));
        }
    }
    None
}

pub fn validate_task_id(id: &str) -> Result<&str, ServiceError> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err(ServiceError::Validation("Task ID cannot be empty".to_string()));
    }

    if trimmed.contains("..") || trimmed.contains('/') || trimmed.contains('\\') || trimmed.starts_with('-') {
        return Err(ServiceError::Validation("Invalid task ID format".to_string()));
    }

    Ok(trimmed)
}

pub fn locate_staged_mp3(staging_task_dir: &Path, last_filepath: &str) -> Option<PathBuf> {
    if !last_filepath.is_empty() {
        let candidate = PathBuf::from(last_filepath);
        if let Ok(verified) = verify_regular_file_inside(staging_task_dir, &candidate) {
            return Some(verified);
        }
    }

    if let Ok(entries) = fs::read_dir(staging_task_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "mp3") {
                if let Ok(verified) = verify_regular_file_inside(staging_task_dir, &path) {
                    return Some(verified);
                }
            }
        }
    }

    let song_id = extract_song_id(last_filepath);
    let id_pattern = format!("[{song_id}]");
    if let Ok(entries) = fs::read_dir(staging_task_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if name.contains(&id_pattern) && name.ends_with(".mp3") {
                if let Ok(verified) = verify_regular_file_inside(staging_task_dir, &path) {
                    return Some(verified);
                }
            }
        }
    }

    None
}
