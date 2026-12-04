use axum::{
    body::{to_bytes, Body},
    extract::Request,
    http::{header::CONTENT_TYPE, StatusCode},
    response::IntoResponse,
};

use super::song_cover::{serve_song_cover, SongCoverApi};
use crate::helpers::prepare_song_path;

#[tokio::test]
async fn serves_song_photo_at_the_existing_cover_url() {
    let library = std::env::temp_dir().join(format!("ongaku-cover-test-{}", std::process::id()));
    std::fs::create_dir(&library).unwrap();
    let audio = prepare_song_path(&library, "Song [test_id].mp3".as_ref()).unwrap();
    std::fs::write(&audio, b"audio").unwrap();
    std::fs::write(
        audio.parent().unwrap().join("photos-test_id/test_id.webp"),
        b"webp payload",
    )
    .unwrap();

    let response = serve_song_cover(
        SongCoverApi {
            path: audio.to_string_lossy().into_owned(),
            id: "test_id".into(),
        },
        Request::new(Body::empty()),
        &library,
    )
    .await
    .unwrap()
    .into_response();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[CONTENT_TYPE], "image/webp");
    assert_eq!(
        to_bytes(response.into_body(), 1024).await.unwrap(),
        &b"webp payload"[..]
    );
    std::fs::remove_dir_all(library).unwrap();
}
