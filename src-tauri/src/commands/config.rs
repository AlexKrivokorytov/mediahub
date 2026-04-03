/// Configuration status report
/// Returns which integrations are currently authenticated
#[derive(serde::Serialize)]
pub struct ConfigStatus {
    pub youtube_api: bool,
    pub shikimori: bool,
}

/// Get the current configuration status (placeholder)
/// This will be populated during Phase 4 (Anime) and Phase 3 (Music) implementation
#[tauri::command]
pub async fn get_config_status() -> Result<ConfigStatus, String> {
    let youtube_api = std::env::var("YOUTUBE_API_KEY")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);
    let shikimori = std::env::var("SHIKIMORI_TOKEN")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);

    Ok(ConfigStatus {
        youtube_api,
        shikimori,
    })
}
