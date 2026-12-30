use crate::player::PlayerHandle;
use crate::youtube::{self, Video};
use std::process::Command;
use tauri::async_runtime::spawn_blocking;
use tauri::State;

/// Runs blocking work (processes, downloads) away from the UI thread.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    spawn_blocking(work)
        .await
        .map_err(|error| format!("Task failed: {error}"))?
}

#[tauri::command]
pub async fn search_youtube(query: String) -> Result<Vec<Video>, String> {
    blocking(move || youtube::search(&query)).await
}

#[tauri::command]
pub async fn play_youtube_track(
    video_id: String,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    let player = player.inner().clone();
    blocking(move || {
        let file = youtube::download_audio(&video_id)?;
        let result = player.play(file.to_string_lossy().into_owned());
        // The player keeps the audio in memory, so the file is no longer needed.
        let _ = std::fs::remove_file(file);
        result
    })
    .await
}

#[tauri::command]
pub async fn play_url(url: String, player: State<'_, PlayerHandle>) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Enter a link that starts with http:// or https://".into());
    }
    let player = player.inner().clone();
    blocking(move || player.play(url)).await
}

#[tauri::command]
pub fn pause(player: State<'_, PlayerHandle>) -> Result<(), String> {
    player.pause()
}

#[tauri::command]
pub fn resume(player: State<'_, PlayerHandle>) -> Result<(), String> {
    player.resume()
}

#[tauri::command]
pub fn set_volume(volume: f32, player: State<'_, PlayerHandle>) -> Result<(), String> {
    player.set_volume(volume)
}

#[derive(serde::Serialize)]
pub struct ToolStatus {
    yt_dlp: bool,
    ffmpeg: bool,
}

/// Reports whether the external tools used for YouTube are installed.
#[tauri::command]
pub async fn tool_status() -> Result<ToolStatus, String> {
    fn runs(program: &str, flag: &str) -> bool {
        Command::new(program)
            .arg(flag)
            .output()
            .is_ok_and(|output| output.status.success())
    }
    blocking(|| {
        Ok(ToolStatus {
            yt_dlp: runs("yt-dlp", "--version"),
            ffmpeg: runs("ffmpeg", "-version"),
        })
    })
    .await
}
