use tauri::State;
use serde::{Deserialize, Serialize};
use crate::services::database::{Database, UserCredentials};
use crate::services::oauth::{self, OAuthMemory};
use crate::services::logging::FunctionGuard;
use crate::services::audit::AuditLog;
use crate::models::validators::{ValidateInput, SpotifyAuthCodeRequest};
use crate::models::errors::AppError;

const AUTH_URL: &str = "https://accounts.spotify.com/authorize";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";

#[derive(Serialize, Deserialize)]
pub struct SpotifyAuthRequest {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

pub type SpotifyAuthMemory = OAuthMemory;

fn build_auth_url(client_id: &str, redirect_uri: &str, state: &str, code_challenge: &str) -> String {
    let scope = [
        "user-read-email",
        "user-read-private",
        "playlist-read-private",
        "user-library-read",
    ].join(" ");
    let params = vec![
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
        ("scope", &scope),
        ("state", state),
        ("code_challenge_method", "S256"),
        ("code_challenge", code_challenge),
    ];
    let query = serde_urlencoded::to_string(&params).unwrap();
    format!("{}?{}", AUTH_URL, query)
}

// Returns an authorization URL (PKCE). Frontend may open it in a browser.
#[tauri::command]
pub async fn spotify_authenticate(
    request: SpotifyAuthRequest,
    db: State<'_, Database>,
    mem: State<'_, OAuthMemory>,
) -> Result<String, String> {
    // If no client id provided, try using backend-stored credentials
    let client_id = if request.client_id.trim().is_empty() {
        let creds = db
            .get_credentials("spotify_client")
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Spotify client credentials not set on backend".to_string())?;
        creds.access_token
    } else {
        // Save client credentials in DB (temporary, until token exchange completes)
        db.save_credentials(UserCredentials {
            service: "spotify_client".into(),
            access_token: request.client_id.clone(),
            refresh_token: Some(request.client_secret.clone()),
            expires_at: None,
        })
        .await
        .map_err(|e| e.to_string())?;
        request.client_id
    };

    // Generate PKCE challenge
    let (pkce_challenge, pkce_verifier) = oauth::generate_pkce();
    let state = oauth::generate_state();

    // Store verifier and redirect in memory
    oauth::store_pkce_memory(&mem, pkce_verifier, request.redirect_uri.clone());

    // Return URL to open in browser
    let url = build_auth_url(&client_id, &request.redirect_uri, &state, &pkce_challenge);
    Ok(url)
}

// Starts OAuth using server-stored client credentials and an optional redirect URI.
#[tauri::command]
pub async fn spotify_begin_auth(
    db: State<'_, Database>,
    mem: State<'_, OAuthMemory>,
    redirect_uri: Option<String>,
) -> Result<String, String> {
    // ✅ Automatic entry/exit logging with RAII pattern
    let _guard = FunctionGuard::new("spotify_begin_auth");

    let creds = db
        .get_credentials("spotify_client")
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Spotify client credentials not set on backend".to_string())?;
    let client_id = creds.access_token;
    let redirect = redirect_uri.unwrap_or_else(|| "http://127.0.0.1:3000".to_string());

    let (pkce_challenge, pkce_verifier) = oauth::generate_pkce();
    let state = oauth::generate_state();
    
    oauth::store_pkce_memory(&mem, pkce_verifier, redirect.clone());
    
    let url = build_auth_url(&client_id, &redirect, &state, &pkce_challenge);
    Ok(url)
}

#[tauri::command]
pub async fn spotify_complete_auth(
    code: String,
    db: State<'_, Database>,
    mem: State<'_, OAuthMemory>,
) -> Result<String, String> {
    let _guard = FunctionGuard::new("spotify_complete_auth");

    // ✅ Validate incoming OAuth code
    let auth_code = SpotifyAuthCodeRequest { code };
    auth_code.validate().map_err(|e| {
        AuditLog::auth_failure("spotify", "validation_failed").log();
        e.to_string()
    })?;

    tracing::info!(
        event = "spotify_auth_complete_started",
        code_len = auth_code.code.len()
    );

    // Load stored client creds
    let creds = db
        .get_credentials("spotify_client")
        .await
        .map_err(|e| {
            tracing::error!("Failed to get spotify credentials: {}", e);
            AuditLog::auth_failure("spotify", "credentials_not_found").log();
            "Spotify client credentials not set".to_string()
        })?
        .ok_or_else(|| {
            AuditLog::auth_failure("spotify", "credentials_not_found").log();
            "Spotify client credentials not set".to_string()
        })?;
    let client_id = creds.access_token;

    // Load verifier + redirect from memory
    let verifier = oauth::consume_pkce_verifier(&mem)?;
    let redirect_uri = oauth::consume_redirect_uri(&mem)?;

    // Exchange code for token
    let token_response = oauth::exchange_oauth_code(
        TOKEN_URL,
        auth_code.code,
        client_id,
        verifier,
        redirect_uri,
    )
    .await
    .map_err(|e| {
        AuditLog::auth_failure("spotify", "token_exchange_failed").log();
        e
    })?;

    // Store tokens in database
    oauth::store_tokens(&db, "spotify", token_response).await?;

    tracing::info!(event = "spotify_auth_complete_success", service = "spotify");
    AuditLog::auth_success("spotify").log();
    
    Ok("Spotify authenticated".into())
}

/// Helper to safely extract playlist names from Spotify API response
fn extract_playlist_name(item: &serde_json::Value) -> Option<String> {
    item.get("name")?.as_str().map(|s| s.to_string())
}

#[tauri::command]
pub async fn spotify_get_playlists(db: State<'_, Database>) -> Result<Vec<String>, String> {
    let client_id = db
        .get_credentials("spotify_client")
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Spotify client not configured".to_string())?
        .access_token;

    let token = oauth::ensure_access_token(&db, "spotify", TOKEN_URL, client_id).await?;
    let client = reqwest::Client::new();
    
    let resp = client
        .get("https://api.spotify.com/v1/me/playlists?limit=20")
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("Spotify API error: {e}"))?;

    if !resp.status().is_success() {
        if resp.status().as_u16() == 401 {
            return Err("Spotify unauthorized. Re-authenticate.".into());
        }
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Spotify API error: status={status}, body={body}"));
    }

    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let names = json
        .get("items")
        .and_then(|v| v.as_array())
        .unwrap_or(&vec![])
        .iter()
        .filter_map(extract_playlist_name)
        .collect();
    Ok(names)
}

/// Helper to safely extract track info from Spotify API response
fn extract_track_info(item: &serde_json::Value) -> Option<String> {
    let track = item.get("track")?;
    let name = track.get("name")?.as_str().unwrap_or("Unknown");
    let artists = track
        .get("artists")
        .and_then(|v| v.as_array())
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!("{} - {}", name, artists))
}

#[tauri::command]
pub async fn spotify_get_tracks(db: State<'_, Database>) -> Result<Vec<String>, String> {
    let client_id = db
        .get_credentials("spotify_client")
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Spotify client not configured".to_string())?
        .access_token;

    let token = oauth::ensure_access_token(&db, "spotify", TOKEN_URL, client_id).await?;
    let client = reqwest::Client::new();
    
    let resp = client
        .get("https://api.spotify.com/v1/me/tracks?limit=20")
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("Spotify API error: {e}"))?;

    if !resp.status().is_success() {
        if resp.status().as_u16() == 401 {
            return Err("Spotify unauthorized. Re-authenticate.".into());
        }
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Spotify API error: status={status}, body={body}"));
    }

    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let tracks = json
        .get("items")
        .and_then(|v| v.as_array())
        .unwrap_or(&vec![])
        .iter()
        .filter_map(extract_track_info)
        .collect();
    Ok(tracks)
}


