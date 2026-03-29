use tauri::State;
use crate::services::player::PlayerHandle;
use crate::models::validators::{TrackUrlRequest, ValidateInput, validate_volume};

#[tauri::command]
pub async fn play_track(track_url: String, volume: Option<f32>, player: State<'_, PlayerHandle>) -> Result<String, String> {
    // ✅ Validate track URL
    let url_req = TrackUrlRequest {
        url: track_url.clone(),
    };
    url_req.validate().map_err(|e| e.to_string())?;

    let vol = volume.unwrap_or(0.5);
    
    // ✅ Validate volume
    validate_volume(vol).map_err(|e| e.to_string())?;

    tracing::info!(
        event = "play_track",
        url_len = track_url.len(),
        volume = vol
    );

    player.play_url(track_url, vol)?;
    Ok("Track playing".to_string())
}

#[tauri::command]
pub async fn pause_track(player: State<'_, PlayerHandle>) -> Result<String, String> {
    tracing::info!(event = "pause_track");
    player.pause()?;
    Ok("Track paused".to_string())
}

#[tauri::command]
pub async fn set_volume(volume: f32, player: State<'_, PlayerHandle>) -> Result<String, String> {
    // ✅ Validate volume
    validate_volume(volume).map_err(|e| e.to_string())?;

    tracing::info!(event = "set_volume", volume = volume);
    player.set_volume(volume)?;
    Ok(format!("Volume set to {}", volume))
}


