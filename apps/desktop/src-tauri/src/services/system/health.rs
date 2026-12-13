use std::path::Path;

use super::binaries::get_binaries_info;
use super::models::{DirectoryHealth, SystemHealthInfo};
use crate::constants::SERVER_HOST;
use crate::helpers::{get_app_paths, get_db_path};
use crate::services::errors::ServiceError;

pub fn detect_package_type() -> String {
    #[cfg(target_os = "windows")]
    {
        "exe".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        "dmg".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("APPIMAGE").is_some() || std::env::var_os("APPDIR").is_some() {
            "appimage".to_string()
        } else {
            "deb".to_string()
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "unknown".to_string()
    }
}

/// Total size of regular files under `path` (symlinks are not followed).
pub fn dir_size_bytes(path: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(metadata) = std::fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if metadata.file_type().is_dir() {
                stack.push(entry.path());
            } else if metadata.is_file() {
                total += metadata.len();
            }
        }
    }

    total
}

pub fn check_dir_writable(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    let test_file = path.join(".health_check_write_test");
    if std::fs::write(&test_file, b"ok").is_ok() {
        let _ = std::fs::remove_file(test_file);
        true
    } else {
        false
    }
}

pub fn get_system_health(server_port: u16) -> Result<SystemHealthInfo, ServiceError> {
    let app_paths = get_app_paths();
    let db_path = get_db_path();
    let binaries = get_binaries_info();

    let directories = vec![
        DirectoryHealth {
            id: "library".to_string(),
            name: "Library".to_string(),
            path: app_paths.library_dir.to_string_lossy().to_string(),
            exists: app_paths.library_dir.exists(),
            writable: check_dir_writable(&app_paths.library_dir),
            size_bytes: dir_size_bytes(&app_paths.library_dir),
        },
        DirectoryHealth {
            id: "cache".to_string(),
            name: "Cache".to_string(),
            path: app_paths.cache_dir.to_string_lossy().to_string(),
            exists: app_paths.cache_dir.exists(),
            writable: check_dir_writable(&app_paths.cache_dir),
            size_bytes: dir_size_bytes(&app_paths.cache_dir),
        },
        DirectoryHealth {
            id: "database".to_string(),
            name: "Database (SQLite)".to_string(),
            path: app_paths.db_dir.to_string_lossy().to_string(),
            exists: app_paths.db_dir.exists(),
            writable: check_dir_writable(&app_paths.db_dir),
            size_bytes: dir_size_bytes(&app_paths.db_dir),
        },
        DirectoryHealth {
            id: "binaries".to_string(),
            name: "Binaries & Tools".to_string(),
            path: app_paths.bin_dir.to_string_lossy().to_string(),
            exists: app_paths.bin_dir.exists(),
            writable: check_dir_writable(&app_paths.bin_dir),
            size_bytes: dir_size_bytes(&app_paths.bin_dir),
        },
        DirectoryHealth {
            id: "staging".to_string(),
            name: "Download Staging".to_string(),
            path: crate::helpers::get_staging_dir()
                .to_string_lossy()
                .to_string(),
            exists: crate::helpers::get_staging_dir().exists(),
            writable: check_dir_writable(&crate::helpers::get_staging_dir()),
            size_bytes: dir_size_bytes(&crate::helpers::get_staging_dir()),
        },
    ];

    let server_healthy = server_port > 0;
    let package_type = detect_package_type();
    let ytdlp_installed = binaries.ytdlp_installed;
    let ffmpeg_installed = binaries.ffmpeg_installed;
    let binaries_installed = binaries.is_installed;

    Ok(SystemHealthInfo {
        server_healthy,
        server_port,
        server_host: SERVER_HOST.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        binaries_installed,
        ytdlp_installed,
        ffmpeg_installed,
        bin_dir: app_paths.bin_dir.to_string_lossy().to_string(),
        music_dir: app_paths.library_dir.to_string_lossy().to_string(),
        db_path: db_path.to_string_lossy().to_string(),
        db_exists: db_path.is_file(),
        directories,
        package_type,
    })
}
