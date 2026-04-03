use serde::{Deserialize, Serialize};

/// YouTube video search result from YouTube Data API v3
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeVideo {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration_sec: Option<u64>,
    pub thumbnail_url: Option<String>,
}

/// YouTube search response structure (simplified for IPC)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeSearchResult {
    pub videos: Vec<YoutubeVideo>,
    pub next_page_token: Option<String>,
}

/// Request to search YouTube
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchYoutubeRequest {
    pub query: String,
    pub max_results: Option<u32>,
}

/// Request to play a YouTube track
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayYoutubeTrackRequest {
    pub video_id: String,
}

/// Response from playing a YouTube track
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayYoutubeTrackResponse {
    pub video_id: String,
    pub title: String,
    pub status: String, // "playing", "error", etc.
}
