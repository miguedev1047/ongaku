use std::{
    collections::HashSet,
    fs,
    path::PathBuf,
    process::Stdio,
    sync::{LazyLock, Mutex},
    time::Duration,
};
use tokio::process::Command;

use crate::audio::lib::types::AudioPlayerError;
use crate::helpers::{
    extract_canonical_video_id, get_bin_dir, get_streaming_cache_dir, prepare_secure_dir,
    verify_regular_file_inside,
};

const CACHED_EXTENSIONS: [&str; 7] = ["mp3", "m4a", "mp4", "flac", "wav", "ogg", "webm"];

static INFLIGHT_DOWNLOADS: LazyLock<Mutex<HashSet<String>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));

struct InflightGuard(String);

impl Drop for InflightGuard {
    fn drop(&mut self) {
        if let Ok(mut set) = INFLIGHT_DOWNLOADS.lock() {
            set.remove(&self.0);
        }
    }
}

/// Serializes downloads of the same video (e.g. prefetch racing a user play)
/// so two yt-dlp processes never write the same cache file at once. Callers
/// that wait re-check the cache after acquiring the guard.
async fn acquire_inflight_guard(clean_id: &str) -> InflightGuard {
    loop {
        {
            let mut set = INFLIGHT_DOWNLOADS
                .lock()
                .expect("inflight downloads lock must not be poisoned");
            if set.insert(clean_id.to_string()) {
                return InflightGuard(clean_id.to_string());
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

pub fn find_cached_file(video_id: &str) -> Option<PathBuf> {
    let clean_id = extract_canonical_video_id(video_id).ok()?;
    let cache_dir = get_streaming_cache_dir();

    for ext in CACHED_EXTENSIONS {
        let candidate = cache_dir.join(format!("{clean_id}.{ext}"));
        if let Ok(verified) = verify_regular_file_inside(&cache_dir, &candidate) {
            if verified.metadata().is_ok_and(|meta| meta.len() > 1024) {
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
                    if CACHED_EXTENSIONS.contains(&ext) {
                        if let Ok(verified) = verify_regular_file_inside(&cache_dir, &path) {
                            if verified.metadata().is_ok_and(|meta| meta.len() > 1024) {
                                return Some(verified);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

async fn run_stream_download<F: FnMut(u32)>(
    ytdlp_path: &std::path::Path,
    bin_dir: &std::path::Path,
    cache_dir: &std::path::Path,
    clean_id: &str,
    video_url: &str,
    convert_to_mp3: bool,
    on_spawn: &mut F,
) -> Result<PathBuf, AudioPlayerError> {
    let output_template = cache_dir.join(format!("{clean_id}.%(ext)s"));

    let mut args: Vec<String> = vec![
        "--ignore-config".to_string(),
        "--use-extractors".to_string(),
        crate::constants::ALLOWED_YTDLP_EXTRACTORS.to_string(),
        "--ffmpeg-location".to_string(),
        bin_dir.to_string_lossy().to_string(),
        "--encoding".to_string(),
        "utf-8".to_string(),
        // tv_embedded was the most reliable client in live tests (the
        // android/ios/mweb clients no longer return downloadable formats,
        // and android_vr URLs are rejected with HTTP 403).
        "--extractor-args".to_string(),
        "youtube:player_client=tv_embedded".to_string(),
    ];

    if convert_to_mp3 {
        args.extend(
            ["-x", "--audio-format", "mp3"]
                .iter()
                .map(|arg| arg.to_string()),
        );
    } else {
        // Skip the ffmpeg conversion entirely: play the original m4a/mp4
        // audio. Webm/opus is excluded because rodio cannot decode it in
        // the current feature set (verified by probe).
        args.push("-f".to_string());
        args.push("bestaudio[ext=m4a]/bestaudio[ext=mp4]".to_string());
    }

    args.extend(
        [
            "--no-playlist",
            "--no-warnings",
            "--max-filesize",
            "1G",
            "--socket-timeout",
            "30",
            "--retries",
            "3",
            "-o",
            &output_template.to_string_lossy(),
            "--",
            video_url,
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
            "[ONGAKU STREAMING] yt-dlp failed video={clean_id} convert={convert_to_mp3} status={}\n{detail}",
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

pub async fn download_stream_audio(
    clean_id: &str,
    mut on_spawn: impl FnMut(u32),
) -> Result<PathBuf, AudioPlayerError> {
    let _inflight = acquire_inflight_guard(clean_id).await;

    // The download we waited on (prefetch) may have produced the file.
    if let Some(cached) = find_cached_file(clean_id) {
        return Ok(cached);
    }

    let libraries = crate::services::system::ensure_binaries()
        .await
        .map_err(|err| AudioPlayerError::Internal(err.to_string()))?;
    let ytdlp_path = libraries.youtube;

    let bin_dir = get_bin_dir();
    let cache_dir =
        prepare_secure_dir(&get_streaming_cache_dir()).map_err(AudioPlayerError::Internal)?;
    let video_url = format!("https://www.youtube.com/watch?v={clean_id}");

    match run_stream_download(
        &ytdlp_path,
        &bin_dir,
        &cache_dir,
        clean_id,
        &video_url,
        false,
        &mut on_spawn,
    )
    .await
    {
        Ok(path) => Ok(path),
        Err(direct_err) => {
            eprintln!(
                "[ONGAKU STREAMING] direct audio failed video={clean_id}: {direct_err}; retrying with mp3 conversion"
            );
            run_stream_download(
                &ytdlp_path,
                &bin_dir,
                &cache_dir,
                clean_id,
                &video_url,
                true,
                &mut on_spawn,
            )
            .await
        }
    }
}
