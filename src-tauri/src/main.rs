#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod services;
mod models;

use services::player::{start_audio_engine, PlayerHandle};
use services::oauth::OAuthMemory;
use services::database::get_migrations;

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

    // Ensure yt-dlp is on PATH for Windows
    #[cfg(target_os = "windows")]
    {
        use std::env;
        if env::var("OS").map(|o| o == "Windows_NT").unwrap_or(false) 
            || cfg!(target_os = "windows") 
        {
            let home = env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
            let python_scripts = format!(
                "{}\\AppData\\Local\\Python\\pythoncore-3.14-64\\Scripts",
                home
            );
            
            let current_path = env::var("PATH").unwrap_or_default();
            if !current_path.contains(&python_scripts) {
                env::set_var("PATH", format!("{};{}", python_scripts, current_path));
                tracing::info!(event = "python_scripts_added_to_path", path = %python_scripts);
            } else {
                tracing::info!(event = "python_scripts_already_on_path");
            }
        }
    }

    // Load .env from multiple possible locations to handle different working directory scenarios
    // When tauri dev runs, the working directory might be src-tauri or the workspace root
    use std::path::Path;
    
    let env_paths = [
        "../.env",           // src-tauri/ -> workspace root
        "../../.env",        // src-tauri/src/ -> ... (unlikely)
        "../../../.env",     // src-tauri/target/... -> workspace root
        ".env",              // already in workspace root
    ];
    
    for path_str in &env_paths {
        if Path::new(path_str).exists() {
            match dotenvy::from_filename(path_str) {
                Ok(path) => {
                    tracing::info!(event = "env_loaded", path = ?path);
                    break;
                }
                Err(e) => {
                    tracing::warn!(event = "env_load_failed", path = path_str, error = %e);
                }
            }
        }
    }
    
    // Verify required env vars are available
    if let Ok(key) = std::env::var("YOUTUBE_API_KEY") {
        if !key.is_empty() {
            tracing::info!(event = "env_var_loaded", key = "YOUTUBE_API_KEY", len = key.len());
        } else {
            tracing::warn!(event = "env_var_empty", key = "YOUTUBE_API_KEY");
        }
    } else {
        tracing::warn!(event = "env_var_missing", key = "YOUTUBE_API_KEY");
    }
    
    let player: PlayerHandle = start_audio_engine();
    let oauth_mem = OAuthMemory::default();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_sql::Builder::default()
                .add_migrations("sqlite:media_hub.db", get_migrations())
                .build()
        )
        .manage(player)
        .manage(oauth_mem)
        .invoke_handler(tauri::generate_handler![
            commands::config::get_config_status,
            commands::shikimori::shikimori_authenticate,
            commands::shikimori::shikimori_get_anime_list,
            commands::music::search_youtube,
            commands::music::play_youtube_track,
            commands::player::play_track,
            commands::player::pause_track,
            commands::player::set_volume
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
