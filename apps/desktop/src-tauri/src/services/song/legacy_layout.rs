use std::{fs, path::Path};

use rusqlite::Connection;

use crate::db::sync;
use crate::helpers::{
    canonicalize_path, ensure_default_song_cover, extract_song_id, prepare_song_path,
    resolve_song_id, song_layout_id, song_photo_path,
};
use crate::services::errors::ServiceError;

// Temporary startup migration for libraries older than schema 2.
pub(super) fn sync_legacy_song_layout_at(
    conn: &mut Connection,
    library: &Path,
    legacy_covers: &Path,
) -> Result<(), ServiceError> {
    fs::create_dir_all(library)?;
    let library = canonicalize_path(library)?;
    let legacy_covers = fs::symlink_metadata(legacy_covers)
        .ok()
        .filter(|meta| meta.file_type().is_dir())
        .map(|_| legacy_covers);
    for original in sync::discovery::discover_audio(&library)? {
        let name = original.file_name().ok_or_else(|| {
            ServiceError::Validation("Missing song file name during migration".into())
        })?;
        let destination = prepare_song_path(&library, Path::new(name))?;
        if original != destination && destination.exists() {
            return Err(ServiceError::Conflict(format!(
                "A song already exists at {}",
                destination.display()
            )));
        }
        let photo = song_photo_path(&library, &destination).ok_or_else(|| {
            ServiceError::Validation("Could not resolve migrated song artwork path".into())
        })?;

        let old_id = extract_song_id(&name.to_string_lossy());
        let photo_id = song_layout_id(&destination)?;
        if original.parent() != Some(library.as_path()) {
            if let Some(parent) = original.parent().filter(|parent| {
                fs::symlink_metadata(parent.join("photo"))
                    .is_ok_and(|meta| meta.file_type().is_dir())
            }) {
                move_cover(
                    &parent
                        .join("photo")
                        .join(Path::new(name).with_extension("webp")),
                    &photo,
                )?;
            }
        }
        if let Some(legacy_covers) =
            legacy_covers.filter(|_| !old_id.is_empty() && resolve_song_id(&old_id))
        {
            let cache = legacy_covers.join(format!("{old_id}.webp"));
            if photo.is_file() && cache.is_file() {
                // Preserve a second cached image when a song already has a default photo.
                move_cover(
                    &cache,
                    &photo.with_file_name(format!("legacy-{photo_id}.webp")),
                )?;
            } else {
                move_cover(&cache, &photo)?;
            }
        }

        if original != destination {
            fs::rename(&original, &destination)?;
            if let Some(parent) = original.parent().filter(|parent| *parent != library) {
                let _ = fs::remove_dir(parent.join("photo"));
                let _ = fs::remove_dir(parent);
            }
        }
        if let Err(err) = ensure_default_song_cover(&library, &destination) {
            eprintln!(
                "[ONGAKU]: Could not extract artwork for {}: {err}",
                destination.display()
            );
        }
    }

    sync::sync_library_from(conn, &library)?;
    Ok(())
}

fn move_cover(source: &Path, target: &Path) -> Result<(), ServiceError> {
    match fs::symlink_metadata(source) {
        Ok(meta) if meta.file_type().is_file() => {}
        Ok(_) => return Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err.into()),
    }
    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.file_type().is_file() && fs::read(source)? == fs::read(target)? {
            fs::remove_file(source)?;
        } else {
            return Err(ServiceError::Conflict(format!(
                "Conflicting legacy cover at {}",
                source.display()
            )));
        }
    } else {
        fs::rename(source, target)?;
    }
    Ok(())
}
