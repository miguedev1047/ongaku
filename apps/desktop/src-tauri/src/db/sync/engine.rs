use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use rayon::prelude::*;
use rusqlite::{params, Connection};

use super::discovery::discover_songs;
use crate::helpers::{
    canonicalize_path, extract_song_metadata, extract_song_name, get_library_dir, normalize_path,
};
use crate::services::errors::ServiceError;

#[derive(Debug, Clone)]
pub struct SyncStats {
    pub added_or_updated: usize,
    pub deleted_songs: usize,
    pub deleted_playlists: usize,
    pub elapsed_ms: u128,
}

struct ParsedSong {
    id: String,
    path: String,
    file_name: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration: Option<f64>,
    file_size: i64,
    mtime: i64,
    created_at: i64,
}

pub fn sync_library(conn: &mut Connection) -> Result<SyncStats, ServiceError> {
    sync_library_from(conn, &get_library_dir())
}

pub(crate) fn sync_library_from(
    conn: &mut Connection,
    library: &Path,
) -> Result<SyncStats, ServiceError> {
    let start_time = Instant::now();
    let library_dir = normalize_path(library);

    if !library_dir.exists() {
        fs::create_dir_all(&library_dir)?;
        return Ok(SyncStats {
            added_or_updated: 0,
            deleted_songs: 0,
            deleted_playlists: 0,
            elapsed_ms: start_time.elapsed().as_millis(),
        });
    }

    let library_dir = canonicalize_path(&library_dir)?;
    let mut ids_on_disk = HashSet::new();
    let mut discovered_files = discover_songs(&library_dir)?;

    let mut existing_songs: HashMap<String, (String, i64, i64)> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT id, path, mtime, file_size FROM songs")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            let p: String = row.get(1)?;
            let m: i64 = row.get(2)?;
            let s: i64 = row.get(3)?;
            Ok((id, (p, m, s)))
        })?;
        for r in rows.flatten() {
            existing_songs.insert(r.0, r.1);
        }
    }

    // Keep the indexed file when both layouts contain the same song ID.
    discovered_files.sort_by_key(|file| {
        !existing_songs
            .get(&file.id)
            .is_some_and(|(path, _, _)| Path::new(path) == file.path)
    });

    let mut files_to_parse = Vec::new();
    let mut paths_to_relocate: Vec<(String, String, String)> = Vec::new();

    for file in discovered_files {
        if !ids_on_disk.insert(file.id.clone()) {
            continue;
        }
        let path_str = file.path.to_string_lossy().to_string();
        if let Some((saved_path, saved_mtime, saved_size)) = existing_songs.get(&file.id) {
            if *saved_mtime == file.mtime && *saved_size == file.file_size as i64 {
                if *saved_path != path_str {
                    paths_to_relocate.push((file.id, path_str, file.file_name));
                }
                continue;
            }
        }
        files_to_parse.push(file);
    }

    let songs_to_delete: Vec<String> = existing_songs
        .keys()
        .filter(|id| !ids_on_disk.contains(*id))
        .cloned()
        .collect();

    let parsed_songs: Vec<ParsedSong> = files_to_parse
        .into_par_iter()
        .map(|file| {
            let metadata = extract_song_metadata(&file.path);
            let title = extract_song_name(&file.file_name);
            let path_str = file.path.to_string_lossy().to_string();

            ParsedSong {
                id: file.id,
                path: path_str,
                file_name: file.file_name,
                title,
                artist: metadata.artist,
                album: metadata.album,
                duration: metadata.duration,
                file_size: file.file_size as i64,
                mtime: file.mtime,
                created_at: file.created_at,
            }
        })
        .collect();

    let added_count = parsed_songs.len() + paths_to_relocate.len();
    let deleted_songs_count = songs_to_delete.len();

    let tx = conn.transaction()?;

    for song_id in &songs_to_delete {
        tx.execute("DELETE FROM songs WHERE id = ?1", params![song_id])?;
    }

    for (song_id, new_path, new_file_name) in paths_to_relocate {
        tx.execute(
            "UPDATE songs SET path = ?1, file_name = ?2 WHERE id = ?3",
            params![new_path, new_file_name, song_id],
        )?;
    }

    for song in parsed_songs {
        tx.execute(
            "INSERT INTO songs (id, path, file_name, title, artist, album, duration, file_size, mtime, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
                 path = excluded.path,
                 file_name = excluded.file_name,
                 title = excluded.title,
                 artist = excluded.artist,
                 album = excluded.album,
                 duration = excluded.duration,
                 file_size = excluded.file_size,
                 mtime = excluded.mtime",
            params![
                song.id,
                song.path,
                song.file_name,
                song.title,
                song.artist,
                song.album,
                song.duration,
                song.file_size,
                song.mtime,
                song.created_at
            ],
        )?;
    }

    tx.commit()?;

    Ok(SyncStats {
        added_or_updated: added_count,
        deleted_songs: deleted_songs_count,
        deleted_playlists: 0,
        elapsed_ms: start_time.elapsed().as_millis(),
    })
}
