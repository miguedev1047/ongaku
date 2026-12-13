use dirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPaths {
    pub app_dir: PathBuf,
    pub library_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub cache_pictures_dir: PathBuf,
    pub cache_thumbs_dir: PathBuf,
    pub bin_dir: PathBuf,
    pub config_dir: PathBuf,
    pub db_dir: PathBuf,
    pub backgrounds_dir: PathBuf,
}

static APP_DIR_OVERRIDE: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();

pub fn normalize_path(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();

    #[cfg(windows)]
    {
        let cleaned = raw.replace('/', "\\");
        if let Some(unc) = cleaned.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{}", unc));
        }
        if let Some(stripped) = cleaned.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
        PathBuf::from(cleaned)
    }

    #[cfg(not(windows))]
    {
        let _ = raw;
        path.to_path_buf()
    }
}

pub fn canonicalize_path(path: &Path) -> std::io::Result<PathBuf> {
    path.canonicalize().map(|p| normalize_path(&p))
}

fn is_in_temp_dir(path: &Path) -> bool {
    let temp = std::env::temp_dir();
    let temp = temp.canonicalize().unwrap_or(temp);
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    path.starts_with(&temp)
}

fn get_override_lock() -> &'static RwLock<Option<PathBuf>> {
    APP_DIR_OVERRIDE.get_or_init(|| {
        if let Some(config_base) = dirs::config_dir() {
            let pointer_file = config_base.join("ongaku").join("location.txt");
            if let Ok(saved_path) = fs::read_to_string(&pointer_file) {
                let trimmed = saved_path.trim();
                if !trimmed.is_empty() {
                    let p = normalize_path(Path::new(trimmed));
                    if p.exists() && !is_in_temp_dir(&p) {
                        return RwLock::new(Some(p));
                    }
                    if is_in_temp_dir(&p) {
                        // Stale pointer leaked by a test run (tests point the
                        // app dir at temp directories): never let the real
                        // app adopt it.
                        let _ = fs::remove_file(&pointer_file);
                    }
                }
            }
        }
        RwLock::new(None)
    })
}

pub fn get_app_dir() -> PathBuf {
    if let Ok(guard) = get_override_lock().read() {
        if let Some(ref custom) = *guard {
            return normalize_path(custom);
        }
    }
    let path = dirs::audio_dir()
        .or_else(dirs::data_local_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    normalize_path(&path.join("ongaku"))
}

pub fn set_app_dir(new_path: PathBuf) -> Result<(), std::io::Error> {
    let normalized = normalize_path(&new_path);
    // Never persist temp-directory overrides (test isolation): the in-memory
    // override still applies for the current process.
    if !is_in_temp_dir(&normalized) {
        if let Some(config_base) = dirs::config_dir() {
            let dir = config_base.join("ongaku");
            let _ = fs::create_dir_all(&dir);
            let pointer_file = dir.join("location.txt");
            fs::write(&pointer_file, normalized.to_string_lossy().as_bytes())?;
        }
    }
    if let Ok(mut guard) = get_override_lock().write() {
        *guard = Some(normalized);
    }
    let _ = ensure_paths_config();
    Ok(())
}

pub fn get_db_dir() -> PathBuf {
    get_app_dir().join("db")
}

pub fn get_db_path() -> PathBuf {
    get_db_dir().join("ongaku.db")
}

pub fn get_library_dir() -> PathBuf {
    get_app_dir().join("library")
}

pub fn get_playlist_dir() -> PathBuf {
    get_library_dir()
}

pub fn get_cache_dir() -> PathBuf {
    get_app_dir().join("cache")
}

pub fn get_staging_dir() -> PathBuf {
    get_cache_dir().join("staging")
}

pub fn get_cache_pictures_dir() -> PathBuf {
    get_cache_dir().join("pictures")
}

pub fn get_cache_thumbs_dir() -> PathBuf {
    let dir = get_cache_dir().join("thumbs");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn get_streaming_cache_dir() -> PathBuf {
    let dir = get_cache_dir().join("streaming");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub const STREAMING_CACHE_MAX_BYTES: u64 = 512 * 1024 * 1024;
pub const STREAMING_CACHE_MAX_FILES: usize = 200;

/// Keeps the most recent cached audio files within the given caps and always
/// drops incomplete downloads (`.part`). Returns how many files were removed.
pub fn prune_streaming_cache_dir(max_bytes: u64, max_files: usize) -> std::io::Result<usize> {
    let streaming_dir = get_streaming_cache_dir();
    if !streaming_dir.exists() {
        return Ok(0);
    }

    let mut removed = 0usize;
    let mut files: Vec<(std::time::SystemTime, PathBuf, u64)> = Vec::new();

    for entry in fs::read_dir(&streaming_dir)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            continue;
        }
        if path.extension().is_some_and(|ext| ext == "part") {
            fs::remove_file(&path)?;
            removed += 1;
            continue;
        }
        let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
        files.push((modified, path, metadata.len()));
    }

    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let mut kept_bytes = 0u64;
    let mut kept_files = 0usize;
    for (_, path, len) in files {
        if kept_files >= max_files || kept_bytes + len > max_bytes {
            fs::remove_file(&path)?;
            removed += 1;
        } else {
            kept_files += 1;
            kept_bytes += len;
        }
    }

    Ok(removed)
}

pub fn spawn_streaming_cache_pruner() -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("ongaku-streaming-pruner".to_string())
        .spawn(|| {
            let _ =
                prune_streaming_cache_dir(STREAMING_CACHE_MAX_BYTES, STREAMING_CACHE_MAX_FILES);
        })
        .unwrap_or_else(|_| {
            std::thread::spawn(|| {
                let _ = prune_streaming_cache_dir(
                    STREAMING_CACHE_MAX_BYTES,
                    STREAMING_CACHE_MAX_FILES,
                );
            })
        })
}

pub fn get_bin_dir() -> PathBuf {
    get_app_dir().join("bin")
}

pub fn get_config_dir() -> PathBuf {
    get_app_dir().join("config")
}

pub fn get_backgrounds_dir() -> PathBuf {
    get_app_dir().join("backgrounds")
}

pub fn get_paths_config_path() -> PathBuf {
    get_config_dir().join("paths.json")
}

pub fn get_app_paths() -> AppPaths {
    AppPaths {
        app_dir: get_app_dir(),
        library_dir: get_library_dir(),
        cache_dir: get_cache_dir(),
        cache_pictures_dir: get_cache_pictures_dir(),
        cache_thumbs_dir: get_cache_thumbs_dir(),
        bin_dir: get_bin_dir(),
        config_dir: get_config_dir(),
        db_dir: get_db_dir(),
        backgrounds_dir: get_backgrounds_dir(),
    }
}

pub fn ensure_paths_config() -> std::io::Result<AppPaths> {
    let config_dir = get_config_dir();
    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)?;
    }

    let paths_file = get_paths_config_path();
    let paths = get_app_paths();

    let json_content = serde_json::to_string_pretty(&paths).map_err(std::io::Error::other)?;
    fs::write(&paths_file, json_content)?;

    Ok(paths)
}
