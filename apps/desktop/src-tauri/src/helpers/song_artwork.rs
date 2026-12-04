use std::{
    fs, io,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{encode_webp, extract_cover, song_photo_path};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub fn ensure_default_song_cover(library: &Path, audio: &Path) -> io::Result<bool> {
    let Some(photo) = song_photo_path(library, audio) else {
        return Ok(false);
    };
    match fs::symlink_metadata(&photo) {
        Ok(meta) if meta.file_type().is_file() => return Ok(true),
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid song artwork path",
            ))
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }

    let Some(embedded) = extract_cover(audio) else {
        return Ok(false);
    };
    let webp = encode_webp(&embedded)
        .map_err(|status| io::Error::new(io::ErrorKind::InvalidData, status.to_string()))?;
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temporary = photo.with_extension(format!("{}.{sequence}.tmp", std::process::id()));
    let result = fs::write(&temporary, webp).and_then(|()| fs::rename(&temporary, &photo));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map(|()| true)
}
