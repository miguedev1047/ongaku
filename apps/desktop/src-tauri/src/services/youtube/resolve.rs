use tokio::process::Command;

use super::helpers::{
    resolve_youtube_thumbnail, run_ytdlp, validate_youtube_duration, validate_youtube_url,
};
use super::validate_playlist_size;
use super::models::{
    YoutubeResolveError, YoutubeResolveErrorCode, YoutubeSearchResult,
};
use crate::services::errors::ServiceError;

fn stderr_tail(output: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

fn map_ytdlp_error(err: &str) -> YoutubeResolveError {
    let lower = err.to_lowercase();
    let tail = stderr_tail(err, 3);

    let (code, message) = if lower.contains("private video")
        || lower.contains("private playlist")
        || lower.contains("sign in to confirm")
    {
        (
            YoutubeResolveErrorCode::PrivateOrRestricted,
            "The requested media is private or restricted".to_string(),
        )
    } else if lower.contains("http error 403") || lower.contains("403: forbidden") {
        (
            YoutubeResolveErrorCode::Forbidden,
            "YouTube temporarily blocked this request (403)".to_string(),
        )
    } else if lower.contains("video unavailable")
        || lower.contains("this video is unavailable")
        || lower.contains("playlist does not exist")
        || lower.contains("404")
    {
        (
            YoutubeResolveErrorCode::VideoUnavailable,
            "The requested audio, video or playlist is unavailable or was not found".to_string(),
        )
    } else if lower.contains("temporary failure in name resolution")
        || lower.contains("unreachable")
        || lower.contains("connection")
        || lower.contains("timed out")
        || lower.contains("timeout")
    {
        (
            YoutubeResolveErrorCode::NetworkError,
            "Network connection failed. Please check your internet connection.".to_string(),
        )
    } else {
        (
            YoutubeResolveErrorCode::Unknown,
            format!("Failed to resolve media: {tail}"),
        )
    };

    YoutubeResolveError::new(code, message)
}

fn map_run_error(err: ServiceError) -> YoutubeResolveError {
    let message = err.to_string();
    let code = if message.to_lowercase().contains("timed out") {
        YoutubeResolveErrorCode::NetworkError
    } else {
        YoutubeResolveErrorCode::Unknown
    };
    YoutubeResolveError::new(code, message)
}

fn log_resolve_error(url: &str, err: &YoutubeResolveError) {
    eprintln!("[ONGAKU RESOLVE] url={url} code={:?}\n{}", err.code, err.message);
}

fn parse_single_item(json: &serde_json::Value, fallback_url: &str) -> Option<YoutubeSearchResult> {
    let id = json.get("id").and_then(|v| v.as_str())?.to_string();
    if id.is_empty() {
        return None;
    }

    let title = json
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown Title")
        .to_string();
    if title == "[Private video]" || title == "[Deleted video]" {
        return None;
    }

    let channel = json
        .get("uploader")
        .and_then(|v| v.as_str())
        .or_else(|| json.get("channel").and_then(|v| v.as_str()))
        .unwrap_or("Unknown")
        .to_string();

    let duration = json.get("duration").and_then(|v| v.as_f64());
    let thumb = json.get("thumbnail").and_then(|v| v.as_str()).or_else(|| {
        json.get("thumbnails")
            .and_then(|t| t.as_array())
            .and_then(|arr| arr.last())
            .and_then(|obj| obj.get("url").and_then(|u| u.as_str()))
    });
    let thumbnail = resolve_youtube_thumbnail(thumb, &id);

    let resolved_url = json
        .get("webpage_url")
        .or_else(|| json.get("url"))
        .and_then(|v| v.as_str())
        .map(|u| {
            if u.starts_with("http://") || u.starts_with("https://") {
                u.to_string()
            } else {
                format!("https://www.youtube.com/watch?v={id}")
            }
        })
        .unwrap_or_else(|| {
            if !fallback_url.is_empty() {
                fallback_url.to_string()
            } else {
                format!("https://www.youtube.com/watch?v={id}")
            }
        });

    Some(YoutubeSearchResult {
        id,
        title,
        channel,
        duration: validate_youtube_duration(duration),
        thumbnail,
        url: resolved_url,
    })
}

async fn validated_url_and_binary(
    url: &str,
) -> Result<(String, std::path::PathBuf), YoutubeResolveError> {
    let valid_url = validate_youtube_url(url).map_err(|err| {
        YoutubeResolveError::new(YoutubeResolveErrorCode::InvalidUrl, err.to_string())
    })?;

    let libraries = crate::services::system::ensure_binaries()
        .await
        .map_err(|err| {
            YoutubeResolveError::new(
                YoutubeResolveErrorCode::BinariesUnavailable,
                err.to_string(),
            )
        })?;

    Ok((valid_url, libraries.youtube))
}

pub async fn resolve_url_info(
    url: &str,
) -> Result<YoutubeSearchResult, YoutubeResolveError> {
    let (valid_url, ytdlp_path) = validated_url_and_binary(url)
        .await
        .inspect_err(|err| log_resolve_error(url, err))?;

    let mut cmd = Command::new(&ytdlp_path);
    cmd.args([
        "--ignore-config",
        "--use-extractors",
        crate::constants::ALLOWED_YTDLP_EXTRACTORS,
        "--dump-json",
        "--no-warnings",
        "--no-playlist",
        "--",
        &valid_url,
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);

    let output = run_ytdlp(cmd).await.map_err(|err| {
        let mapped = map_run_error(err);
        log_resolve_error(url, &mapped);
        mapped
    })?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let mapped = map_ytdlp_error(&err);
        log_resolve_error(url, &mapped);
        return Err(mapped);
    }

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout_str).map_err(|err| {
        let mapped = YoutubeResolveError::new(
            YoutubeResolveErrorCode::Unknown,
            format!("Failed to parse metadata response: {err}"),
        );
        log_resolve_error(url, &mapped);
        mapped
    })?;

    parse_single_item(&json, &valid_url).ok_or_else(|| {
        let err = YoutubeResolveError::new(
            YoutubeResolveErrorCode::VideoUnavailable,
            "Failed to extract item metadata",
        );
        log_resolve_error(url, &err);
        err
    })
}

pub async fn resolve_playlist_info(
    url: &str,
) -> Result<Vec<YoutubeSearchResult>, YoutubeResolveError> {
    let (valid_url, ytdlp_path) = validated_url_and_binary(url)
        .await
        .inspect_err(|err| log_resolve_error(url, err))?;

    // No forced player_client: android/web no longer return formats for a
    // single video ("Requested format is not available"), which made this
    // endpoint return nothing for plain watch URLs. Defaults resolve both
    // single videos and playlists.
    let mut cmd = Command::new(&ytdlp_path);
    cmd.args([
        "--ignore-config",
        "--use-extractors",
        crate::constants::ALLOWED_YTDLP_EXTRACTORS,
        "--flat-playlist",
        "-J",
        "--no-warnings",
        "--",
        &valid_url,
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);

    let output = run_ytdlp(cmd).await.map_err(|err| {
        let mapped = map_run_error(err);
        log_resolve_error(url, &mapped);
        mapped
    })?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let mapped = map_ytdlp_error(&err);
        log_resolve_error(url, &mapped);
        return Err(mapped);
    }

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout_str).map_err(|err| {
        let mapped = YoutubeResolveError::new(
            YoutubeResolveErrorCode::Unknown,
            format!("Failed to parse playlist response: {err}"),
        );
        log_resolve_error(url, &mapped);
        mapped
    })?;

    let mut results = Vec::new();

    if let Some(entries) = json.get("entries").and_then(|v| v.as_array()) {
        validate_playlist_size(entries.len()).map_err(|err| {
            let mapped =
                YoutubeResolveError::new(YoutubeResolveErrorCode::Unknown, err.to_string());
            log_resolve_error(url, &mapped);
            mapped
        })?;
        for entry in entries {
            if let Some(item) = parse_single_item(entry, "") {
                results.push(item);
            }
        }
    } else if let Some(single) = parse_single_item(&json, &valid_url) {
        results.push(single);
    }

    if results.is_empty() {
        let err = YoutubeResolveError::new(
            YoutubeResolveErrorCode::EmptyResults,
            "URL is empty or contains no downloadable tracks",
        );
        log_resolve_error(url, &err);
        return Err(err);
    }

    Ok(results)
}
