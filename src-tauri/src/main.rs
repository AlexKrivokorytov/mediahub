#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod player;
mod youtube;

fn main() {
    tauri::Builder::default()
        .manage(player::start_audio_engine())
        .invoke_handler(tauri::generate_handler![
            commands::search_youtube,
            commands::play_youtube_track,
            commands::play_url,
            commands::pause,
            commands::resume,
            commands::set_volume,
            commands::tool_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
