use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::{
    canonicalize_path, extract_song_id, extract_song_name, get_library_dir, is_audio_file,
    resolve_song_id,
};

pub fn prepare_song_path(library: &Path, file_name: &Path) -> io::Result<PathBuf> {
    if !matches!(file_name.components().next(), Some(Component::Normal(_)))
        || file_name.components().count() != 1
        || !is_audio_file(file_name)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid song file name",
        ));
    }

    let folder_name = song_folder_name(file_name)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid song folder name"))?;

    let library = canonicalize_path(library)?;
    let folder = library.join(folder_name);
    create_song_directory(&folder)?;
    create_song_directory(&folder.join(format!("photos-{}", song_layout_id(file_name)?)))?;
    let destination = folder.join(file_name);
    match fs::symlink_metadata(&destination) {
        Ok(meta) if !meta.file_type().is_file() => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid audio destination",
        )),
        Ok(_) => Ok(destination),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(destination),
        Err(err) => Err(err),
    }
}

pub fn song_layout_id(audio: &Path) -> io::Result<String> {
    let name = audio
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid song file name"))?;
    let id = extract_song_id(name);
    if !id.is_empty() && id.len() <= 80 && resolve_song_id(&id) {
        return Ok(id);
    }

    // Imported legacy files may lack a filesystem-safe ID.
    use sha2::{Digest, Sha256};
    Ok(format!("local-{:x}", Sha256::digest(id.as_bytes())))
}

fn song_folder_name(audio: &Path) -> Option<OsString> {
    let id = song_layout_id(audio).ok()?;
    let file_name = audio.file_name()?.to_str()?;
    let mut title = String::new();
    for c in extract_song_name(file_name).chars() {
        if title.len() + c.len_utf8() > 96 {
            break;
        }
        title.push(
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            },
        );
    }
    let title = title.trim_matches([' ', '.']);
    let title = if title.is_empty() || title.contains('.') && is_windows_device_name(title) {
        "Song"
    } else {
        title
    };
    Some(format!("{title} [{id}]").into())
}

fn is_windows_device_name(title: &str) -> bool {
    let base = title
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    matches!(base.trim_end(), "CON" | "PRN" | "AUX" | "NUL")
        || (base.starts_with("COM") || base.starts_with("LPT"))
            && base.chars().count() == 4
            && base.ends_with(|c: char| matches!(c, '1'..='9' | '¹' | '²' | '³'))
}

fn create_song_directory(path: &Path) -> io::Result<()> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(path)?.file_type().is_dir() {
                Ok(())
            } else {
                Err(err)
            }
        }
        Err(err) => Err(err),
    }
}

pub fn song_photo_path(library: &Path, audio: &Path) -> Option<PathBuf> {
    let folder = audio.parent()?;
    if folder.parent()? != library {
        return None;
    }
    let id = song_layout_id(audio).ok()?;
    let photo = folder.join(format!("photos-{id}"));
    if !fs::symlink_metadata(&photo).ok()?.file_type().is_dir() {
        return None;
    }
    Some(photo.join(format!("{id}.webp")))
}

pub fn remove_library_audio(audio: &Path) -> io::Result<()> {
    let library = canonicalize_path(&get_library_dir())?;
    let relative = audio.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Missing library audio file name",
        )
    })?;
    let parent = audio.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Missing library audio directory",
        )
    })?;
    let folder = match canonicalize_path(parent) {
        Ok(folder) => folder,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    let package = folder.parent() == Some(library.as_path())
        && folder.file_name() == song_folder_name(audio).as_deref();
    if folder != library && !folder.starts_with(&library) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Audio is outside the library",
        ));
    }

    if package {
        for entry in fs::read_dir(&folder)? {
            let entry = entry?;
            if entry.file_name() != relative && is_audio_file(&entry.path()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Song folder contains another audio file",
                ));
            }
        }
    }

    match fs::remove_file(folder.join(relative)) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }

    if package {
        fs::remove_dir_all(folder)?;
    }
    Ok(())
}
