use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

use super::helpers::{is_retryable_download_error, validate_task_id};
use super::models::{DownloadError, DownloadErrorCode, DownloadProgress};
use super::runner::{prepare_attempt_dir, run_download_attempt};
use crate::helpers::{get_app_dir, get_bin_dir, get_staging_dir, prepare_secure_dir, prepare_song_path};
use crate::services::system::ensure_binaries;
use crate::services::youtube::helpers::{clean_youtube_url, validate_youtube_url};

/// Client sequence per download. `None` uses yt-dlp defaults; the fallbacks
/// matter because some clients' media URLs are rejected with HTTP 403 while
/// others (and a fresh extraction) succeed for the same video.
const CLIENT_ATTEMPTS: [Option<&str>; 3] = [None, Some("tv_embedded"), Some("visionos")];

fn cleanup_staging(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

fn emit_download_done(app: &AppHandle, id: &str) {
    let _ = app.emit(
        "download:progress",
        DownloadProgress {
            id: id.to_string(),
            progress: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            done: true,
        },
    );
}

fn append_failure_log(id: &str, attempt: usize, client: Option<&str>, err: &DownloadError) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    eprintln!(
        "[ONGAKU DOWNLOAD] attempt {} client={} code={:?} id={id}\n{}",
        attempt + 1,
        client.unwrap_or("default"),
        err.code,
        err.message
    );

    let log_dir = get_app_dir().join("logs");
    if fs::create_dir_all(&log_dir).is_ok() {
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_dir.join("download-errors.log"))
        {
            let _ = writeln!(
                file,
                "[{timestamp}] id={id} attempt={} client={} code={:?}\n{}\n---",
                attempt + 1,
                client.unwrap_or("default"),
                err.code,
                err.message
            );
        }
    }
}

pub async fn download_song_from_url<F>(
    id: &str,
    url: &str,
    target_dir: &Path,
    app: AppHandle,
    mut on_spawn: F,
) -> Result<PathBuf, DownloadError>
where
    F: FnMut(u32),
{
    let safe_id = validate_task_id(id)
        .map_err(|err| DownloadError::new(DownloadErrorCode::InternalError, err.to_string()))?;
    let validated_url = validate_youtube_url(url)
        .map_err(|err| DownloadError::new(DownloadErrorCode::InvalidUrl, err.to_string()))?;

    let libraries = ensure_binaries()
        .await
        .map_err(|err| DownloadError::new(DownloadErrorCode::BinariesUnavailable, err.to_string()))?;
    let bin_dir = get_bin_dir();

    let staging_base = prepare_secure_dir(&get_staging_dir())
        .map_err(|err| DownloadError::new(DownloadErrorCode::StorageError, err))?;
    let staging_task_dir = prepare_secure_dir(&staging_base.join(safe_id))
        .map_err(|err| DownloadError::new(DownloadErrorCode::StorageError, err))?;

    let clean_url = clean_youtube_url(&validated_url);

    let mut last_error: Option<DownloadError> = None;
    let mut downloaded: Option<PathBuf> = None;

    for (attempt, client) in CLIENT_ATTEMPTS.iter().enumerate() {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_secs(2 * attempt as u64)).await;
        }

        let attempt_dir = match prepare_attempt_dir(&staging_task_dir, attempt) {
            Ok(dir) => dir,
            Err(err) => {
                last_error = Some(err);
                break;
            }
        };

        match run_download_attempt(
            &libraries.youtube,
            &bin_dir,
            &clean_url,
            &attempt_dir,
            *client,
            id,
            &app,
            |pid| on_spawn(pid),
        )
        .await
        {
            Ok(path) => {
                downloaded = Some(path);
                break;
            }
            Err(err) => {
                append_failure_log(id, attempt, *client, &err);
                let retryable = is_retryable_download_error(err.code);
                last_error = Some(err);
                if !retryable {
                    break;
                }
            }
        }
    }

    let src_file = match downloaded {
        Some(path) => path,
        None => {
            cleanup_staging(&staging_task_dir);
            emit_download_done(&app, id);
            return Err(last_error.unwrap_or_else(|| {
                DownloadError::new(DownloadErrorCode::Unknown, "yt-dlp download failed")
            }));
        }
    };

    let file_name = match src_file.file_name() {
        Some(name) => name.to_os_string(),
        None => {
            cleanup_staging(&staging_task_dir);
            return Err(DownloadError::new(
                DownloadErrorCode::StorageError,
                "Invalid file name from downloaded file",
            ));
        }
    };

    let dest_file = prepare_song_path(target_dir, Path::new(&file_name)).map_err(|err| {
        cleanup_staging(&staging_task_dir);
        DownloadError::new(DownloadErrorCode::StorageError, err.to_string())
    })?;

    if fs::rename(&src_file, &dest_file).is_err() {
        if let Err(copy_err) = fs::copy(&src_file, &dest_file) {
            cleanup_staging(&staging_task_dir);
            return Err(DownloadError::new(
                DownloadErrorCode::StorageError,
                format!("Failed to move file to playlist: {copy_err}"),
            ));
        }
        let _ = fs::remove_file(&src_file);
    }

    cleanup_staging(&staging_task_dir);

    let _ = app.emit(
        "download:progress",
        DownloadProgress {
            id: id.to_string(),
            progress: 1.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            done: true,
        },
    );

    Ok(dest_file)
}
