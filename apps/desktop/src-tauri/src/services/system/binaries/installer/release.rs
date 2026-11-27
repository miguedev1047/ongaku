use reqwest::Client;
use serde::Deserialize;

use super::super::manifest::normalize_digest;
use super::super::paths::BinaryKind;
use crate::services::errors::ServiceError;

const MAX_API_RESPONSE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_YTDLP_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FFMPEG_BYTES: u64 = 320 * 1024 * 1024;
const SAFE_SEGMENT_MAX: usize = 128;

#[derive(Debug, Deserialize)]
struct ReleasePayload {
    tag_name: String,
    assets: Vec<ReleaseAssetPayload>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAssetPayload {
    name: String,
    digest: Option<String>,
    browser_download_url: String,
    size: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct SelectedAsset {
    pub version: String,
    pub name: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

pub async fn fetch_release(
    client: &Client,
    kind: BinaryKind,
) -> Result<SelectedAsset, ServiceError> {
    let (owner, repo) = kind.repo();
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases/latest");
    let response = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|_| {
            ServiceError::Execution(format!("Failed to fetch {} release metadata", kind.label()))
        })?;

    if !response.status().is_success() {
        return Err(ServiceError::Execution(format!(
            "GitHub returned HTTP {} for {}",
            response.status(),
            kind.label()
        )));
    }

    if response.content_length().unwrap_or(0) > MAX_API_RESPONSE_BYTES {
        return Err(ServiceError::Execution(
            "GitHub release metadata is too large".to_string(),
        ));
    }

    let bytes = response.bytes().await.map_err(|_| {
        ServiceError::Execution("Failed to read GitHub release metadata".to_string())
    })?;

    if bytes.len() as u64 > MAX_API_RESPONSE_BYTES {
        return Err(ServiceError::Execution(
            "GitHub release metadata is too large".to_string(),
        ));
    }

    parse_release_payload(&bytes, kind)
}

pub fn parse_release_payload(
    bytes: &[u8],
    kind: BinaryKind,
) -> Result<SelectedAsset, ServiceError> {
    let (owner, repo) = kind.repo();
    let payload: ReleasePayload = serde_json::from_slice(bytes)
        .map_err(|_| ServiceError::Validation("GitHub release metadata is invalid".to_string()))?;

    if !is_safe_segment(&payload.tag_name) || payload.tag_name == "latest" {
        return Err(ServiceError::Validation(
            "GitHub release tag is not trusted".to_string(),
        ));
    }

    let expected = kind.expected_asset()?;
    let matches: Vec<&ReleaseAssetPayload> = payload
        .assets
        .iter()
        .filter(|asset| asset.name == expected)
        .collect();

    if matches.len() != 1 {
        return Err(ServiceError::Validation(format!(
            "Expected exactly one {} asset for {}",
            expected,
            kind.label()
        )));
    }

    let asset = matches[0];
    let digest = asset
        .digest
        .as_deref()
        .and_then(normalize_digest)
        .ok_or_else(|| {
            ServiceError::Validation(format!(
                "GitHub did not provide a SHA-256 digest for {}",
                asset.name
            ))
        })?;

    let size = asset.size.filter(|size| *size > 0).ok_or_else(|| {
        ServiceError::Validation(format!(
            "GitHub did not provide a valid size for {}",
            asset.name
        ))
    })?;

    if size > max_bytes(kind) {
        return Err(ServiceError::Validation(format!(
            "{} exceeds the size limit",
            asset.name
        )));
    }

    if !is_official_asset_url(
        &asset.browser_download_url,
        owner,
        repo,
        &payload.tag_name,
        &asset.name,
    ) {
        return Err(ServiceError::Validation(format!(
            "{} does not point to the official release",
            asset.name
        )));
    }

    Ok(SelectedAsset {
        version: payload.tag_name,
        name: asset.name.clone(),
        url: asset.browser_download_url.clone(),
        sha256: digest,
        size,
    })
}

pub fn is_official_asset_url(raw: &str, owner: &str, repo: &str, tag: &str, name: &str) -> bool {
    if !is_safe_segment(tag) || !is_safe_segment(name) {
        return false;
    }

    let Ok(url) = url::Url::parse(raw) else {
        return false;
    };

    let expected_path = format!("/{owner}/{repo}/releases/download/{tag}/{name}");

    url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.path() == expected_path
}

fn is_safe_segment(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= SAFE_SEGMENT_MAX
        && !value.contains("..")
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

pub(super) fn max_bytes(kind: BinaryKind) -> u64 {
    match kind {
        BinaryKind::YtDlp => MAX_YTDLP_BYTES,
        BinaryKind::Ffmpeg => MAX_FFMPEG_BYTES,
    }
}
