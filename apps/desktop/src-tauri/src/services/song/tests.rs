use super::helpers::validate_song_id;
use crate::services::errors::ServiceError;

#[test]
fn test_validate_song_id() {
    assert_eq!(validate_song_id("valid_id-123").unwrap(), "valid_id-123");
    assert!(matches!(
        validate_song_id(""),
        Err(ServiceError::Validation(_))
    ));
    assert!(matches!(
        validate_song_id("   "),
        Err(ServiceError::Validation(_))
    ));
    assert!(matches!(
        validate_song_id("../traversal"),
        Err(ServiceError::Validation(_))
    ));
    assert!(matches!(
        validate_song_id("-flag"),
        Err(ServiceError::Validation(_))
    ));
}

#[test]
fn legacy_migration_preserves_playlist_references_and_updates_the_audio_path() {
    let library = std::env::temp_dir().join(format!("ongaku-layout-test-{}", std::process::id()));
    std::fs::create_dir(&library).unwrap();
    let original = library.join("Track [song123].mp3");
    std::fs::write(&original, b"audio").unwrap();

    let mut conn = rusqlite::Connection::open_in_memory().unwrap();
    crate::db::schema::init_schema(&conn).unwrap();
    crate::db::sync::sync_library_from(&mut conn, &library).unwrap();
    crate::db::queries::create_playlist_in_db(&conn, "Favorites").unwrap();
    crate::db::queries::add_song_to_playlist(&conn, "Favorites", "song123").unwrap();

    for _ in 0..2 {
        super::legacy_layout::sync_legacy_song_layout_at(
            &mut conn,
            &library,
            &library.join("old-cache"),
        )
        .unwrap();
    }

    let tracks = crate::db::queries::get_playlist_songs(&conn, "Favorites").unwrap();
    let expected = library.join("Track [song123]").join("Track [song123].mp3");
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].id, "song123");
    assert_eq!(
        std::path::Path::new(&tracks[0].path)
            .canonicalize()
            .unwrap(),
        expected.canonicalize().unwrap()
    );
    assert_eq!(std::fs::read(&expected).unwrap(), b"audio");
    assert!(expected.parent().unwrap().join("photos-song123").is_dir());
    assert!(!original.exists());
    std::fs::remove_dir_all(library).unwrap();
}

#[test]
fn sync_keeps_audio_with_a_windows_normalized_folder_name() {
    let library = std::env::temp_dir().join(format!(
        "ongaku-portable-layout-test-{}",
        std::process::id()
    ));
    std::fs::create_dir(&library).unwrap();
    let audio =
        crate::helpers::prepare_song_path(&library, "Track [song123] .mp3".as_ref()).unwrap();
    assert_eq!(
        audio.parent().unwrap().file_name().unwrap(),
        "Track [song123]"
    );
    std::fs::write(&audio, b"audio").unwrap();

    let mut conn = rusqlite::Connection::open_in_memory().unwrap();
    crate::db::schema::init_schema(&conn).unwrap();
    let first = crate::db::sync::sync_library_from(&mut conn, &library).unwrap();
    let second = crate::db::sync::sync_library_from(&mut conn, &library).unwrap();
    assert_eq!(first.added_or_updated, 1);
    assert_eq!(second.added_or_updated, 0);
    assert_eq!(second.deleted_songs, 0);
    std::fs::remove_dir_all(library).unwrap();
}

#[test]
fn legacy_migration_conflict_preserves_both_files_and_the_indexed_path() {
    let library = std::env::temp_dir().join(format!(
        "ongaku-layout-conflict-test-{}",
        std::process::id()
    ));
    std::fs::create_dir(&library).unwrap();
    let file_name = "Track [song123].mp3";
    let original = library.join(file_name);
    std::fs::write(&original, b"original").unwrap();

    let mut conn = rusqlite::Connection::open_in_memory().unwrap();
    crate::db::schema::init_schema(&conn).unwrap();
    crate::db::sync::sync_library_from(&mut conn, &library).unwrap();
    let destination = crate::helpers::prepare_song_path(&library, file_name.as_ref()).unwrap();
    std::fs::write(&destination, b"different audio").unwrap();

    assert!(matches!(
        super::legacy_layout::sync_legacy_song_layout_at(
            &mut conn,
            &library,
            &library.join("old-cache")
        ),
        Err(ServiceError::Conflict(_))
    ));
    let path: String = conn
        .query_row("SELECT path FROM songs WHERE id = 'song123'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(
        std::path::Path::new(&path).canonicalize().unwrap(),
        original.canonicalize().unwrap()
    );
    assert_eq!(std::fs::read(original).unwrap(), b"original");
    assert_eq!(std::fs::read(destination).unwrap(), b"different audio");
    std::fs::remove_dir_all(library).unwrap();
}

#[test]
fn existing_migration_marker_adopts_schema_two_without_moving_files() {
    use super::layout_version::{ensure_library_schema_at, LEGACY_MIGRATION_KEY, VERSION_KEY};

    let root = std::env::temp_dir().join(format!("ongaku-schema-adoption-{}", std::process::id()));
    let library = root.join("library");
    let config = root.join("config");
    std::fs::create_dir_all(&library).unwrap();

    let audio = library.join("Track [song123].mp3");
    std::fs::write(&audio, b"audio").unwrap();
    let mut conn = rusqlite::Connection::open_in_memory().unwrap();
    crate::db::schema::init_schema(&conn).unwrap();
    crate::db::queries::set_config(&conn, LEGACY_MIGRATION_KEY, "done").unwrap();

    ensure_library_schema_at(&mut conn, &library, &root.join("cache/pictures"), &config).unwrap();

    assert!(audio.is_file());
    assert_eq!(
        crate::db::queries::get_config(&conn, VERSION_KEY)
            .unwrap()
            .as_deref(),
        Some("2")
    );
    let schema: serde_json::Value =
        serde_json::from_slice(&std::fs::read(config.join("library-schema.json")).unwrap())
            .unwrap();
    assert_eq!(schema["version"], 2);

    std::fs::remove_dir_all(root).unwrap();
}
