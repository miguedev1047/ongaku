use std::{fs::remove_file, path::Path};

use rusqlite::OptionalExtension;

use super::helpers::validate_song_id;
use super::models::SongActionResponse;
use crate::helpers::{
    extract_song_id, get_cache_pictures_dir, remove_library_audio, resolve_inside, validate_name,
};
use crate::services::errors::ServiceError;

pub fn remove_song_from_playlist(
    conn: &rusqlite::Connection,
    playlist_name: &str,
    song_id: &str,
) -> Result<SongActionResponse, ServiceError> {
    let safe_playlist_name = validate_name(playlist_name).map_err(ServiceError::Validation)?;
    let safe_song_id = validate_song_id(song_id)?;

    let tx = conn.unchecked_transaction()?;
    let deleted_path = crate::db::queries::remove_song_from_playlist_with_ref_check(
        &tx,
        &safe_playlist_name,
        &safe_song_id,
    )?;
    if let Some(path) = deleted_path {
        if let Some(response) = remove_audio(Path::new(&path))? {
            return Ok(response);
        }
        remove_legacy_cover(&safe_song_id);
    }
    tx.commit()?;

    Ok(SongActionResponse {
        code: "SUCCESS".into(),
        message: "Song removed from playlist successfully".into(),
    })
}

pub fn delete_song_from_library(
    conn: &rusqlite::Connection,
    song_id: &str,
) -> Result<SongActionResponse, ServiceError> {
    let safe_song_id = validate_song_id(song_id)?;

    let tx = conn.unchecked_transaction()?;
    let song_path: Option<String> = tx
        .query_row(
            "SELECT path FROM songs WHERE id = ?1",
            rusqlite::params![safe_song_id],
            |row| row.get(0),
        )
        .optional()?;

    if let Some(path) = song_path {
        if let Some(response) = remove_audio(Path::new(&path))? {
            return Ok(response);
        }
    }
    crate::db::queries::delete_song_from_library(&tx, &safe_song_id)?;
    tx.commit()?;
    remove_legacy_cover(&safe_song_id);

    Ok(SongActionResponse {
        code: "SUCCESS".into(),
        message: "Song deleted from library successfully".into(),
    })
}

fn remove_audio(path: &Path) -> Result<Option<SongActionResponse>, ServiceError> {
    match remove_library_audio(path) {
        Ok(()) => Ok(None),
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
            Ok(Some(SongActionResponse {
                code: "LOCKED".into(),
                message: "Could not remove the song folder. Close any app using it and retry."
                    .into(),
            }))
        }
        Err(err) => Err(err.into()),
    }
}

fn remove_legacy_cover(song_id: &str) {
    if let Ok(path) = resolve_inside(&get_cache_pictures_dir(), &format!("{song_id}.webp")) {
        let _ = remove_file(path);
    }
}

pub fn delete_song(
    conn: &rusqlite::Connection,
    path: Option<&str>,
    id: Option<&str>,
) -> Result<SongActionResponse, ServiceError> {
    let song_id = id.map(String::from).or_else(|| {
        path.and_then(|p| Path::new(p).file_name())
            .and_then(|n| n.to_str())
            .map(extract_song_id)
    });

    match song_id {
        Some(target_id) if !target_id.is_empty() => delete_song_from_library(conn, &target_id),
        _ => Ok(SongActionResponse {
            code: "ERROR".into(),
            message: "Song ID required to delete song".into(),
        }),
    }
}
