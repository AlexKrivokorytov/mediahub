use serde::{Deserialize, Serialize};
use crate::models::validators::{ValidateInput, ShikimoriAuthTokenRequest};

#[derive(Serialize, Deserialize)]
pub struct ShikimoriAuthRequest {
	pub access_token: String,
}

#[derive(Serialize, Deserialize)]
pub struct AnimeEntry {
	pub id: i32,
	pub title: String,
	pub episodes_watched: i32,
	pub total_episodes: i32,
	pub status: String,
	pub rating: Option<f32>,
}

/// Authenticate with Shikimori (placeholder - will be reimplemented in Phase 4)
/// Phase 4 will use Jikan API instead of Shikimori API
#[tauri::command]
pub async fn shikimori_authenticate(
	request: ShikimoriAuthRequest,
) -> Result<String, String> {
	// ✅ Validate incoming token format
	let token_req = ShikimoriAuthTokenRequest {
		access_token: request.access_token.clone(),
	};
	token_req.validate().map_err(|e| e.to_string())?;

	tracing::info!(
		event = "shikimori_authenticate_started",
		token_len = request.access_token.len()
	);

	// Phase 4 will implement actual credential storage via tauri-plugin-sql
	tracing::info!(event = "shikimori_authenticate_success", service = "shikimori");
	Ok("Shikimori connected successfully".to_string())
}

/// Get anime list from Shikimori (placeholder - will be reimplemented in Phase 4)
/// Phase 4 will use Jikan API instead of Shikimori API
#[tauri::command]
pub async fn shikimori_get_anime_list() -> Result<Vec<AnimeEntry>, String> {
	// Phase 4 will implement actual API calls via Jikan
	Ok(vec![])
}



