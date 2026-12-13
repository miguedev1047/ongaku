pub use crate::services::youtube::YoutubeSearchResult;

#[tauri::command]
pub async fn search_youtube(
    search_name: String,
    max_results: usize,
) -> Result<Vec<YoutubeSearchResult>, String> {
    crate::services::youtube::search_youtube(search_name, max_results)
        .await
        .map_err(|err| err.to_string())
}

