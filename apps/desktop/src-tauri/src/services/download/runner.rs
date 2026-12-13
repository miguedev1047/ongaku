use std::path::{Path, PathBuf};
use std::process::Stdio;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::helpers::{
    classify_ytdlp_error, locate_staged_mp3, parse_progress_line, stderr_tail,
};
use super::models::{DownloadError, DownloadErrorCode, DownloadProgress};
use crate::constants::ALLOWED_YTDLP_EXTRACTORS;
use crate::helpers::prepare_secure_dir;

/// Runs a single yt-dlp download attempt into `staging_dir`.
///
/// A fresh process per attempt matters: on HTTP 403 the media URLs served by
/// YouTube are rejected, and re-running yt-dlp re-extracts new URLs (fragment
/// retries reuse the rejected ones). Returns the located mp3 inside staging.
pub async fn run_download_attempt<F>(
    ytdlp_path: &Path,
    bin_dir: &Path,
    clean_url: &str,
    staging_dir: &Path,
    player_client: Option<&str>,
    id: &str,
    app: &AppHandle,
    on_spawn: F,
) -> Result<PathBuf, DownloadError>
where
    F: FnOnce(u32),
{
    let output_template = format!(
        "{}/%(title)s [%(id)s].%(ext)s",
        staging_dir.to_string_lossy().replace('\\', "/")
    );

    let mut args: Vec<String> = vec![
        "--ignore-config".to_string(),
        "--use-extractors".to_string(),
        ALLOWED_YTDLP_EXTRACTORS.to_string(),
        "--ffmpeg-location".to_string(),
        bin_dir.to_string_lossy().to_string(),
        "--encoding".to_string(),
        "utf-8".to_string(),
    ];

    if let Some(client) = player_client {
        args.push("--extractor-args".to_string());
        args.push(format!("youtube:player_client={client}"));
    }

    args.extend(
        [
            "-x",
            "--audio-format",
            "mp3",
            "--embed-metadata",
            "--embed-thumbnail",
            "--no-playlist",
            "--no-warnings",
            "--max-filesize",
            "1G",
            "--socket-timeout",
            "30",
            "--retries",
            "3",
            "--progress",
            "--progress-template",
            "download-progress:%(progress._percent_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s",
            "--print",
            "after_move:filepath",
            "--newline",
            "-o",
            &output_template,
            "--",
            clean_url,
        ]
        .iter()
        .map(|arg| arg.to_string()),
    );

    let mut cmd = Command::new(ytdlp_path);
    cmd.args(&args);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);

    let mut child = cmd.spawn().map_err(|err| {
        let _ = std::fs::remove_dir_all(staging_dir);
        let message = format!("Failed to execute yt-dlp: {err}");
        eprintln!("[ONGAKU DOWNLOAD] {message}");
        DownloadError::new(DownloadErrorCode::InternalError, message)
    })?;

    if let Some(pid) = child.id() {
        on_spawn(pid);
    }

    // Drain stderr in parallel so yt-dlp never blocks on a full pipe and its
    // real error (if any) can be classified and logged.
    let stderr_task = child.stderr.take().map(|stderr| {
        tokio::spawn(async move {
            let mut lines: Vec<String> = Vec::new();
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                lines.push(line);
                if lines.len() > 40 {
                    lines.remove(0);
                }
            }
            lines.join("\n")
        })
    });

    let stdout = child.stdout.take().ok_or_else(|| {
        let _ = std::fs::remove_dir_all(staging_dir);
        DownloadError::new(
            DownloadErrorCode::InternalError,
            "Failed to capture stdout of yt-dlp",
        )
    })?;

    let mut reader = BufReader::new(stdout).lines();
    let mut last_filepath = String::new();

    while let Ok(Some(line)) = reader.next_line().await {
        let trimmed = line.trim();
        if let Some((progress, downloaded_bytes, total_bytes)) = parse_progress_line(trimmed) {
            let _ = app.emit(
                "download:progress",
                DownloadProgress {
                    id: id.to_string(),
                    progress,
                    downloaded_bytes,
                    total_bytes,
                    done: false,
                },
            );
        } else if !trimmed.is_empty()
            && !trimmed.starts_with('[')
            && !trimmed.starts_with("WARNING")
            && !trimmed.starts_with("ERROR")
        {
            last_filepath = trimmed.to_string();
        }
    }

    let status = child.wait().await.map_err(|err| {
        let _ = std::fs::remove_dir_all(staging_dir);
        DownloadError::new(
            DownloadErrorCode::InternalError,
            format!("yt-dlp process error: {err}"),
        )
    })?;

    let raw_stderr = match stderr_task {
        Some(handle) => handle.await.unwrap_or_default(),
        None => String::new(),
    };

    if !status.success() {
        let _ = std::fs::remove_dir_all(staging_dir);
        let code = classify_ytdlp_error(&raw_stderr);
        let tail = stderr_tail(&raw_stderr, 10);
        let message = if tail.is_empty() {
            format!("yt-dlp exited with status {status} and produced no stderr output")
        } else {
            tail
        };
        eprintln!(
            "[ONGAKU DOWNLOAD] yt-dlp failed id={id} client={} code={code:?} status={status}\n{message}",
            player_client.unwrap_or("default")
        );
        return Err(DownloadError::new(code, message));
    }

    locate_staged_mp3(staging_dir, &last_filepath).ok_or_else(|| {
        let _ = std::fs::remove_dir_all(staging_dir);
        DownloadError::new(
            DownloadErrorCode::StorageError,
            "Downloaded mp3 was not found in staging directory",
        )
    })
}

pub fn prepare_attempt_dir(parent: &Path, attempt: usize) -> Result<PathBuf, DownloadError> {
    prepare_secure_dir(&parent.join(format!("attempt-{attempt}")))
        .map_err(|err| DownloadError::new(DownloadErrorCode::StorageError, err))
}
