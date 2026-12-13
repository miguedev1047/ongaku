use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct YoutubeSearchResult {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub url: String,
}

/// Typed failure for URL/playlist resolution. Mirrors the download error
/// pattern: the frontend renders a localized message per `code`; `message`
/// keeps the technical yt-dlp detail for logs only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum YoutubeResolveErrorCode {
    VideoUnavailable,
    PrivateOrRestricted,
    Forbidden,
    NetworkError,
    InvalidUrl,
    EmptyResults,
    BinariesUnavailable,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct YoutubeResolveError {
    pub code: YoutubeResolveErrorCode,
    pub message: String,
}

impl YoutubeResolveError {
    pub fn new(code: YoutubeResolveErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for YoutubeResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for YoutubeResolveError {}
