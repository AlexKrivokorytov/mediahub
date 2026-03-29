#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod services;
mod models;

use services::database::Database;
use services::player::{start_audio_engine, PlayerHandle};
use services::oauth::OAuthMemory;

#[tokio::main]
async fn main() {
    // Initialize tracing for structured logging
    use std::fs;
    use tracing_subscriber::fmt::format::FmtSpan;

    // Create logs directory if it doesn't exist
    let _ = fs::create_dir("logs");

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .with_thread_ids(true)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("logs/app.log")
                .expect("Failed to open log file")
        )
        .init();

    tracing::info!(event = "app_startup", version = "0.1.0");

    let _ = dotenvy::dotenv();
    let db = Database::new().await.expect("Failed to initialize database");
    // Load credentials from environment if present and persist to DB
    if let Ok(client_id) = std::env::var("SPOTIFY_CLIENT_ID") {
        let secret = std::env::var("SPOTIFY_CLIENT_SECRET").ok();
        let creds = services::database::UserCredentials {
            service: "spotify_client".into(),
            access_token: client_id,
            refresh_token: secret,
            expires_at: None,
        };
        let _ = db.save_credentials(creds).await;
    }
    if let Ok(tok) = std::env::var("SHIKIMORI_TOKEN") {
        let creds = services::database::UserCredentials {
            service: "shikimori".into(),
            access_token: tok,
            refresh_token: None,
            expires_at: None,
        };
        let _ = db.save_credentials(creds).await;
    }
    let player: PlayerHandle = start_audio_engine();
    let oauth_mem = OAuthMemory::default();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(db)
        .manage(player)
        .manage(oauth_mem)
        .invoke_handler(tauri::generate_handler![
            commands::config::get_config_status,
            commands::spotify::spotify_authenticate,
            commands::spotify::spotify_begin_auth,
            commands::spotify::spotify_complete_auth,
            commands::spotify::spotify_get_playlists,
            commands::spotify::spotify_get_tracks,
            commands::shikimori::shikimori_authenticate,
            commands::shikimori::shikimori_get_anime_list,
            commands::player::play_track,
            commands::player::pause_track,
            commands::player::set_volume
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
