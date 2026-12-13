use std::{fs, path::PathBuf, process::Stdio};
use tokio::process::Command;

use crate::audio::lib::types::AudioPlayerError;
use crate::helpers::{
    extract_canonical_video_id, get_bin_dir, get_streaming_cache_dir, prepare_secure_dir,
    verify_regular_file_inside,
};

pub fn find_cached_file(video_id: &str) -> Option<PathBuf> {
    let clean_id = extract_canonical_video_id(video_id).ok()?;
    let cache_dir = get_streaming_cache_dir();
    let direct_mp3 = cache_dir.join(format!("{clean_id}.mp3"));
    if let Ok(verified) = verify_regular_file_inside(&cache_dir, &direct_mp3) {
        if let Ok(meta) = verified.metadata() {
            if meta.len() > 1024 {
                return Some(verified);
            }
        }
    }

    if let Ok(entries) = fs::read_dir(&cache_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(stem) = path.file_stem() {
                if stem == clean_id.as_str() {
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    if ["mp3", "m4a", "flac", "wav", "ogg"].contains(&ext) {
                        if let Ok(verified) = verify_regular_file_inside(&cache_dir, &path) {
                            if let Ok(meta) = verified.metadata() {
                                if meta.len() > 1024 {
                                    return Some(verified);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

pub async fn download_stream_audio(
    clean_id: &str,
    on_spawn: impl FnOnce(u32),
) -> Result<PathBuf, AudioPlayerError> {
    let libraries = crate::services::system::ensure_binaries()
        .await
        .map_err(|err| AudioPlayerError::Internal(err.to_string()))?;
    let ytdlp_path = libraries.youtube;

    let bin_dir = get_bin_dir();
    let cache_dir =
        prepare_secure_dir(&get_streaming_cache_dir()).map_err(AudioPlayerError::Internal)?;
    let video_url = format!("https://www.youtube.com/watch?v={clean_id}");
    let output_template = cache_dir.join(format!("{clean_id}.%(ext)s"));

    let mut cmd = Command::new(&ytdlp_path);
    cmd.args([
        "--ignore-config",
        "--use-extractors",
        crate::constants::ALLOWED_YTDLP_EXTRACTORS,
        "--ffmpeg-location",
        bin_dir.to_string_lossy().as_ref(),
        "--encoding",
        "utf-8",
        // tv_embedded was the most reliable client in live tests (the
        // android/ios/mweb clients no longer return downloadable formats,
        // and android_vr URLs are rejected with HTTP 403).
        "--extractor-args",
        "youtube:player_client=tv_embedded",
        "-x",
        "--audio-format",
        "mp3",
        "--no-playlist",
        "--no-warnings",
        "--max-filesize",
        "1G",
        "--socket-timeout",
        "30",
        "--retries",
        "3",
        "-o",
        output_template.to_string_lossy().as_ref(),
        "--",
        &video_url,
    ]);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);

    let child = cmd
        .spawn()
        .map_err(|e| AudioPlayerError::Internal(format!("Failed to spawn yt-dlp: {e}")))?;

    if let Some(pid) = child.id() {
        on_spawn(pid);
    }

    // wait_with_output drains stdout/stderr so the child never blocks on a
    // full pipe; the stderr tail is kept for logs/diagnostics.
    let output = child
        .wait_with_output()
        .await
        .map_err(|e| AudioPlayerError::Internal(format!("Failed waiting for yt-dlp: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .rev()
            .take(3)
            .collect();
        let detail = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
        eprintln!(
            "[ONGAKU STREAMING] yt-dlp failed video={clean_id} status={}\n{detail}",
            output.status
        );
        return Err(AudioPlayerError::Internal(format!(
            "Failed to extract streaming audio from YouTube: {detail}"
        )));
    }

    find_cached_file(clean_id).ok_or_else(|| {
        AudioPlayerError::NotFound("Downloaded streaming audio file could not be found".to_string())
    })
}
