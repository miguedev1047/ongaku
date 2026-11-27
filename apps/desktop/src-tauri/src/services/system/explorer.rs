use std::fs;
use std::path::Path;

use crate::helpers::canonicalize_path;
use crate::services::errors::ServiceError;

pub async fn select_directory() -> Result<Option<String>, ServiceError> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Select new storage location for Ongaku")
        .pick_folder()
        .await;

    Ok(picked.map(|handle| handle.path().to_string_lossy().to_string()))
}

pub async fn open_folder(path: &str) -> Result<(), ServiceError> {
    let p = Path::new(path);
    let sym_meta = fs::symlink_metadata(p)
        .map_err(|_| ServiceError::NotFound(format!("Path does not exist: {path}")))?;
    if sym_meta.file_type().is_symlink() {
        return Err(ServiceError::Validation(
            "Refusing to open symlinked path".to_string(),
        ));
    }
    if !sym_meta.file_type().is_dir() {
        return Err(ServiceError::Validation(
            "Path is not a directory".to_string(),
        ));
    }

    let canonical_target = canonicalize_path(p)
        .map_err(|e| ServiceError::Validation(format!("Invalid directory path: {e}")))?;
    let canonical_app_dir = canonicalize_path(&crate::helpers::get_app_dir()).map_err(|e| {
        ServiceError::Execution(format!("Failed to resolve application directory: {e}"))
    })?;

    if !canonical_target.starts_with(&canonical_app_dir) {
        return Err(ServiceError::Validation(
            "Refusing to open directory outside Ongaku application storage".to_string(),
        ));
    }

    #[cfg(target_os = "linux")]
    if std::env::var_os("APPIMAGE").is_some() || std::env::var_os("APPDIR").is_some() {
        return open_appimage_folder(&canonical_target);
    }

    tauri_plugin_opener::open_path(&canonical_target, None::<&str>)
        .map_err(|e| ServiceError::Execution(format!("Failed to open folder: {e}")))
}

#[cfg(target_os = "linux")]
fn open_appimage_folder(path: &Path) -> Result<(), ServiceError> {
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(path);

    if let Ok(original) = std::env::var("APPIMAGE_ORIGINAL_LD_LIBRARY_PATH") {
        cmd.env("LD_LIBRARY_PATH", original);
    } else {
        cmd.env_remove("LD_LIBRARY_PATH");
    }
    cmd.env_remove("LD_PRELOAD");
    cmd.env_remove("GIO_MODULE_DIR");
    cmd.env_remove("GIO_EXTRA_MODULES");
    if let Ok(original) = std::env::var("APPIMAGE_ORIGINAL_XDG_DATA_DIRS") {
        cmd.env("XDG_DATA_DIRS", original);
    }

    cmd.spawn()
        .map_err(|e| ServiceError::Execution(format!("Failed to open folder: {e}")))?;
    Ok(())
}

pub async fn open_backgrounds_folder() -> Result<(), ServiceError> {
    let dir = crate::helpers::get_backgrounds_dir();
    fs::create_dir_all(&dir).map_err(ServiceError::Io)?;
    open_folder(&dir.to_string_lossy()).await
}
