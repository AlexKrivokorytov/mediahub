/// Configuration status report
/// Returns which integrations are currently authenticated
#[derive(serde::Serialize)]
pub struct ConfigStatus {
    pub spotify_client: bool,
    pub shikimori: bool,
}

/// Get the current configuration status (placeholder)
/// This will be populated during Phase 4 (Anime) and Phase 3 (Music) implementation
#[tauri::command]
pub async fn get_config_status() -> Result<ConfigStatus, String> {
    Ok(ConfigStatus {
        spotify_client: false,
        shikimori: false,
    })
}
