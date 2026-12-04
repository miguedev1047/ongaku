use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::helpers::{created_time, extract_song_id, is_audio_file, normalize_path};

pub(crate) fn discover_audio(library: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(library)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_file() && is_audio_file(&entry.path()) {
            files.push(entry.path());
        } else if kind.is_dir() {
            for child in fs::read_dir(entry.path())? {
                let child = child?;
                let path = child.path();
                if child.file_type()?.is_file() && is_audio_file(&path) {
                    files.push(path);
                }
            }
        }
    }
    files.sort_by(|a, b| {
        b.components()
            .count()
            .cmp(&a.components().count())
            .then_with(|| a.cmp(b))
    });
    Ok(files)
}

pub(super) struct DiscoveredFile {
    pub id: String,
    pub path: PathBuf,
    pub file_name: String,
    pub file_size: u64,
    pub mtime: i64,
    pub created_at: i64,
}

pub(super) fn discover_songs(library: &Path) -> io::Result<Vec<DiscoveredFile>> {
    discover_audio(library)?
        .into_iter()
        .map(|path| {
            let path = normalize_path(&path);
            let name = path.file_name().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Missing discovered audio file name",
                )
            })?;
            let file_name = name.to_string_lossy().into_owned();
            let meta = fs::metadata(&path)?;
            let file_size = meta.len();
            let mtime = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis() as i64)
                .unwrap_or(0);
            let created_at = created_time(Ok(meta)) as i64;

            let mut id = extract_song_id(&file_name);
            if id.is_empty() {
                id = mtime.to_string();
            }

            Ok(DiscoveredFile {
                id,
                path,
                file_name,
                file_size,
                mtime,
                created_at,
            })
        })
        .collect()
}
