use tauri::State;
use crate::services::database::Database;

/// Configuration status report
/// Returns which integrations are currently authenticated
#[derive(serde::Serialize)]
pub struct ConfigStatus {
    pub spotify_client: bool,
    pub shikimori: bool,
}

/// Get the current configuration status
/// Checks which services have valid credentials stored
#[tauri::command]
pub async fn get_config_status(db: State<'_, Database>) -> Result<ConfigStatus, String> {
    let has_spotify_client = db
        .get_credentials("spotify_client")
        .await
        .map_err(|e| e.to_string())?
        .is_some();
    
    let has_shikimori = db
        .get_credentials("shikimori")
        .await
        .map_err(|e| e.to_string())?
        .is_some();
    
    Ok(ConfigStatus {
        spotify_client: has_spotify_client,
        shikimori: has_shikimori,
    })
}
