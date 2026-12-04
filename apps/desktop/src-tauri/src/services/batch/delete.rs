use std::path::Path;

use super::models::{BatchActionResponse, BatchDeleteSongItem};
use crate::helpers::{extract_song_id, validate_name};
use crate::services::{errors::ServiceError, song};

pub fn batch_delete_songs(
    conn: &rusqlite::Connection,
    items: Vec<BatchDeleteSongItem>,
    playlist_name: Option<String>,
) -> Result<BatchActionResponse, ServiceError> {
    let playlist_name = playlist_name
        .as_deref()
        .map(validate_name)
        .transpose()
        .map_err(ServiceError::Validation)?;
    let mut success_count = 0;
    let mut failed_items = Vec::new();

    for item in items {
        let song_id = item.id.or_else(|| {
            Path::new(&item.path)
                .file_name()
                .and_then(|name| name.to_str())
                .map(extract_song_id)
        });

        let result = song_id.map(|id| match &playlist_name {
            Some(playlist) => song::remove_song_from_playlist(conn, playlist, &id),
            None => song::delete_song_from_library(conn, &id),
        });

        if matches!(result, Some(Ok(response)) if response.code == "SUCCESS") {
            success_count += 1;
        } else {
            failed_items.push(item.path);
        }
    }

    Ok(BatchActionResponse {
        success_count,
        failed_count: failed_items.len(),
        failed_items,
    })
}
