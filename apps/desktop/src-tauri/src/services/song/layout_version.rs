use std::{fs, io::Write, path::Path};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::legacy_layout::sync_legacy_song_layout_at;
use crate::db::{queries, sync::discovery::discover_audio};
use crate::helpers::{get_app_dir, get_config_dir, get_library_dir};
use crate::services::errors::ServiceError;

pub(super) const VERSION_KEY: &str = "library_schema_version";
pub(super) const LEGACY_MIGRATION_KEY: &str = "song_folder_layout_v1";
const CURRENT_VERSION: u32 = 2;

#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
struct LibrarySchema {
    version: u32,
}

pub(crate) fn ensure_library_schema(conn: &mut Connection) -> Result<(), ServiceError> {
    let legacy_covers = get_app_dir().join("cache/pictures");
    ensure_library_schema_at(conn, &get_library_dir(), &legacy_covers, &get_config_dir())
}

pub(super) fn ensure_library_schema_at(
    conn: &mut Connection,
    library: &Path,
    legacy_covers: &Path,
    config: &Path,
) -> Result<(), ServiceError> {
    let stored = queries::get_config(conn, VERSION_KEY)?;
    let version = stored
        .as_deref()
        .map(str::parse::<u32>)
        .transpose()
        .map_err(|_| ServiceError::Validation("Invalid library schema version in SQLite".into()))?;

    if version.is_some_and(|version| version > CURRENT_VERSION) {
        return Err(ServiceError::Validation(
            "The library was created by a newer version of Ongaku".into(),
        ));
    }

    if version != Some(CURRENT_VERSION) {
        let already_migrated = version.is_none()
            && queries::get_config(conn, LEGACY_MIGRATION_KEY)?.as_deref() == Some("done");
        if !already_migrated {
            fs::create_dir_all(library)?;
            if !discover_audio(library)?.is_empty() {
                sync_legacy_song_layout_at(conn, library, legacy_covers)?;
            }
        }

        queries::set_config(conn, VERSION_KEY, &CURRENT_VERSION.to_string())?;
    }

    if fs::symlink_metadata(legacy_covers).is_ok_and(|meta| meta.file_type().is_dir()) {
        let _ = fs::remove_dir(legacy_covers);
    }
    write_version_json(config)?;
    Ok(())
}

fn write_version_json(config: &Path) -> std::io::Result<()> {
    let path = config.join("library-schema.json");
    let schema = LibrarySchema {
        version: CURRENT_VERSION,
    };

    if fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        == Some(schema)
    {
        return Ok(());
    }

    fs::create_dir_all(config)?;
    let bytes = serde_json::to_vec_pretty(&schema).map_err(std::io::Error::other)?;
    let temporary = config.join(format!(".library-schema-{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
