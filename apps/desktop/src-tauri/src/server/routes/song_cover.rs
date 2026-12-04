use axum::{
    body::Body,
    extract::{Query, Request},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::helpers::{
    canonicalize_path, ensure_default_song_cover, extract_song_id, get_library_dir, resolve_inside,
    song_photo_path, verify_regular_file_inside, ResolveError,
};

#[derive(Debug, Deserialize)]
pub struct SongCoverApi {
    pub(crate) path: String,
    pub(crate) id: String,
}

fn resolve_song_path(
    library: &std::path::Path,
    params: &SongCoverApi,
) -> Result<std::path::PathBuf, StatusCode> {
    resolve_inside(library, &params.path).map_err(|err| match err {
        ResolveError::NotFound => StatusCode::NOT_FOUND,
        ResolveError::OutsideRoot => StatusCode::FORBIDDEN,
    })
}

use axum::http::header::{HeaderValue, CACHE_CONTROL};

pub async fn get_song_cover(
    Query(params): Query<SongCoverApi>,
    req: Request<Body>,
) -> Result<impl IntoResponse, StatusCode> {
    serve_song_cover(params, req, &get_library_dir()).await
}

pub(crate) async fn serve_song_cover(
    params: SongCoverApi,
    req: Request<Body>,
    library: &std::path::Path,
) -> Result<impl IntoResponse, StatusCode> {
    if params.id.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let song_path = resolve_song_path(library, &params)?;
    let library = canonicalize_path(library).map_err(|_| StatusCode::NOT_FOUND)?;
    if song_path
        .file_name()
        .and_then(|name| name.to_str())
        .map(extract_song_id)
        .as_deref()
        != Some(&params.id)
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let cached = song_photo_path(&library, &song_path).ok_or(StatusCode::NOT_FOUND)?;
    match verify_regular_file_inside(&library, &cached) {
        Ok(_) | Err(ResolveError::NotFound) => {}
        Err(ResolveError::OutsideRoot) => return Err(StatusCode::FORBIDDEN),
    }

    if !cached.is_file() {
        let generated = tauri::async_runtime::spawn_blocking(move || {
            ensure_default_song_cover(&library, &song_path)
        })
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        if !generated {
            return Err(StatusCode::NOT_FOUND);
        }
    }

    let response = ServeFile::new(cached)
        .oneshot(req)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut res = response.into_response();
    res.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));

    Ok(res)
}
