use std::path::Path;
use std::time::Duration;

use reqwest::Client;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use super::super::manifest::{constant_time_equal, sha256_file};
use super::super::paths::BinaryKind;
use super::release::{max_bytes, SelectedAsset};
use crate::services::errors::ServiceError;

const GITHUB_API_TIMEOUT: Duration = Duration::from_secs(30);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

pub fn client() -> Result<Client, ServiceError> {
    Client::builder()
        .user_agent(format!("ongaku/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(GITHUB_API_TIMEOUT)
        .build()
        .map_err(|_| ServiceError::Execution("Failed to build the download client".to_string()))
}

pub async fn download_verified(
    client: &Client,
    asset: &SelectedAsset,
    destination: &Path,
    kind: BinaryKind,
) -> Result<(), ServiceError> {
    let result = download_and_hash(client, asset, destination, kind).await;

    if result.is_err() {
        let _ = tokio::fs::remove_file(destination).await;
    }

    result?;

    let actual_size = tokio::fs::metadata(destination)
        .await
        .map_err(ServiceError::Io)?
        .len();

    if actual_size != asset.size {
        let _ = tokio::fs::remove_file(destination).await;
        return Err(ServiceError::Validation(
            "Downloaded binary size does not match the release asset".to_string(),
        ));
    }

    verify_file_digest(destination, &asset.sha256).await
}

pub async fn verify_file_digest(path: &Path, expected: &str) -> Result<(), ServiceError> {
    let path = path.to_path_buf();
    let expected = expected.to_string();
    let hash_path = path.clone();
    let actual = tokio::task::spawn_blocking(move || sha256_file(&hash_path))
        .await
        .map_err(|_| ServiceError::Execution("Checksum task failed".to_string()))??;

    if constant_time_equal(&actual, &expected) {
        return Ok(());
    }

    let _ = tokio::fs::remove_file(path).await;
    Err(ServiceError::Validation(
        "Downloaded binary checksum mismatch".to_string(),
    ))
}

async fn download_and_hash(
    client: &Client,
    asset: &SelectedAsset,
    destination: &Path,
    kind: BinaryKind,
) -> Result<(), ServiceError> {
    let mut response = client
        .get(&asset.url)
        .send()
        .await
        .map_err(|_| ServiceError::Execution("Binary download failed".to_string()))?;

    if !response.status().is_success() {
        return Err(ServiceError::Execution(format!(
            "Binary download returned HTTP {}",
            response.status()
        )));
    }

    if response.content_length().unwrap_or(0) > max_bytes(kind) {
        return Err(ServiceError::Validation(
            "Binary download exceeds the size limit".to_string(),
        ));
    }

    let mut file = tokio::fs::File::create(destination)
        .await
        .map_err(ServiceError::Io)?;
    let mut hasher = Sha256::new();
    let mut total = 0u64;

    let stream = async {
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| ServiceError::Execution("Binary download failed".to_string()))?
        {
            total += chunk.len() as u64;
            if total > max_bytes(kind) {
                return Err(ServiceError::Validation(
                    "Binary download exceeds the size limit".to_string(),
                ));
            }

            hasher.update(&chunk);
            file.write_all(&chunk).await.map_err(ServiceError::Io)?;
        }

        file.flush().await.map_err(ServiceError::Io)?;
        file.sync_all().await.map_err(ServiceError::Io)?;
        Ok::<_, ServiceError>(())
    };

    tokio::time::timeout(DOWNLOAD_TIMEOUT, stream)
        .await
        .map_err(|_| ServiceError::Execution("Binary download timed out".to_string()))??;

    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    if !constant_time_equal(&actual, &asset.sha256) {
        return Err(ServiceError::Validation(
            "Downloaded binary checksum mismatch".to_string(),
        ));
    }

    Ok(())
}
