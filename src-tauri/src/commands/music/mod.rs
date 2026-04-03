use serde_json;
use crate::models::youtube::{SearchYoutubeRequest, YoutubeSearchResult, YoutubeVideo, PlayYoutubeTrackRequest, PlayYoutubeTrackResponse};
use crate::services::player::PlayerHandle;
use tauri::State;
use std::process::Command;
use std::io::Read;
use std::fs;

/// Search YouTube for videos matching a query
/// 
/// Uses YouTube Data API v3 to search for videos.
/// Requires YOUTUBE_API_KEY environment variable.
#[tauri::command]
pub async fn search_youtube(
    request: SearchYoutubeRequest,
) -> Result<YoutubeSearchResult, String> {
    let api_key = std::env::var("YOUTUBE_API_KEY")
        .map_err(|e| {
            tracing::error!(event = "youtube_api_key_missing", error = %e);
            format!("YOUTUBE_API_KEY not set: {e}")
        })?;
    
    if api_key.is_empty() {
        return Err("YOUTUBE_API_KEY is empty".to_string());
    }
    
    let max_results = request.max_results.unwrap_or(10).min(50);
    
    tracing::info!(
        event = "youtube_search_started",
        query = %request.query,
        max_results = max_results
    );
    
    let client = reqwest::Client::new();
    let url = "https://www.googleapis.com/youtube/v3/search";
    
    let response = client
        .get(url)
        .query(&[
            ("part", "snippet"),
            ("q", &request.query),
            ("type", "video"),
            ("maxResults", &max_results.to_string()),
            ("key", &api_key),
        ])
        .send()
        .await
        .map_err(|e| format!("YouTube API request failed: {e}"))?;
    
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        tracing::error!(status = %status, "YouTube API error");
        return Err(format!("YouTube API error: status={status}, body={body}"));
    }
    
    let data: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse YouTube response: {e}"))?;
    
    let mut videos = Vec::new();
    
    if let Some(items) = data.get("items").and_then(|v| v.as_array()) {
        for item in items {
            if let Some(video_id) = item
                .get("id")
                .and_then(|id| id.get("videoId"))
                .and_then(|id| id.as_str())
            {
                let title = item
                    .get("snippet")
                    .and_then(|s| s.get("title"))
                    .and_then(|t| t.as_str())
                    .unwrap_or("Unknown")
                    .to_string();
                
                let channel = item
                    .get("snippet")
                    .and_then(|s| s.get("channelTitle"))
                    .and_then(|t| t.as_str())
                    .unwrap_or("Unknown")
                    .to_string();
                
                let thumbnail_url = item
                    .get("snippet")
                    .and_then(|s| s.get("thumbnails"))
                    .and_then(|t| t.get("default"))
                    .and_then(|d| d.get("url"))
                    .and_then(|u| u.as_str())
                    .map(String::from);
                
                videos.push(YoutubeVideo {
                    id: video_id.to_string(),
                    title,
                    channel,
                    duration_sec: None, // Phase 3 extension: fetch via contentDetails
                    thumbnail_url,
                });
            }
        }
    }
    
    let next_page_token = data
        .get("nextPageToken")
        .and_then(|t| t.as_str())
        .map(String::from);
    
    tracing::info!(
        event = "youtube_search_completed",
        count = videos.len()
    );
    
    Ok(YoutubeSearchResult {
        videos,
        next_page_token,
    })
}

/// Play a YouTube video using yt-dlp for audio extraction
/// 
/// Uses yt-dlp command-line tool to extract audio and pipe through the player.
/// Saves audio to a temporary MP3 file, then plays it through PlayerHandle.
#[tauri::command]
pub async fn play_youtube_track(
    request: PlayYoutubeTrackRequest,
    player: State<'_, PlayerHandle>,
) -> Result<PlayYoutubeTrackResponse, String> {
    let video_id = request.video_id;
    let url = format!("https://www.youtube.com/watch?v={}", video_id);
    
    tracing::info!(event = "youtube_play_started", video_id = %video_id);
    
    // Run yt-dlp on a blocking thread to extract audio
    let temp_file_path = tokio::task::spawn_blocking({
        let video_id_clone = video_id.clone();
        let url_clone = url.clone();
        move || {
            // Create temp file for audio
            let temp_dir = std::env::temp_dir();
            let temp_file = temp_dir.join(format!("yt_{}.mp3", video_id_clone));
            
            tracing::debug!(event = "creating_temp_file", path = ?temp_file);
            
            // Try with yt-dlp from PATH first
            let mut cmd = Command::new("yt-dlp");
            let mut process = cmd
                .args(&[
                    "-f", "bestaudio",
                    "-x",                      // extract audio only
                    "--audio-format", "mp3",   // convert to mp3
                    "--audio-quality", "128K", // quality
                    "-o", temp_file.to_string_lossy().as_ref(),  // output to temp file
                    &url_clone,
                ])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn();
            
            // If that fails on Windows, try full path
            if process.is_err() {
                #[cfg(target_os = "windows")]
                {
                    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
                    let yt_dlp_path = format!(
                        "{}\\AppData\\Local\\Python\\pythoncore-3.14-64\\Scripts\\yt-dlp.exe",
                        home
                    );
                    
                    tracing::debug!(event = "trying_full_path_yt_dlp", path = %yt_dlp_path);
                    
                    let mut fallback_cmd = Command::new(&yt_dlp_path);
                    process = fallback_cmd
                        .args(&[
                            "-f", "bestaudio",
                            "-x",
                            "--audio-format", "mp3",
                            "--audio-quality", "128K",
                            "-o", temp_file.to_string_lossy().as_ref(),
                            &url_clone,
                        ])
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::piped())
                        .spawn();
                }
            }
            
            let mut process = process.map_err(|e| {
                tracing::error!(event = "yt_dlp_spawn_failed", error = %e);
                format!("yt-dlp not found: {e}")
            })?;
            
            // Capture stderr for debugging
            let stderr_output = if let Some(stderr) = process.stderr.take() {
                let mut err_str = String::new();
                let _ = std::io::Read::read_to_string(&mut std::io::BufReader::new(stderr), &mut err_str);
                err_str
            } else {
                String::new()
            };
            
            // Wait for process to complete
            let status = process.wait().map_err(|e| {
                tracing::error!(event = "yt_dlp_wait_failed", error = %e);
                format!("yt-dlp process wait failed: {e}")
            })?;
            
            if !status.success() {
                tracing::error!(
                    event = "yt_dlp_failed",
                    code = ?status.code(),
                    stderr = %stderr_output
                );
                return Err(format!(
                    "yt-dlp failed with status {}: {}",
                    status.code().unwrap_or(-1),
                    stderr_output
                ));
            }
            
            // Verify file was created
            if !temp_file.exists() {
                tracing::error!(event = "yt_dlp_no_output_file", path = ?temp_file);
                return Err("yt-dlp did not create output file".to_string());
            }
            
            let file_size = fs::metadata(&temp_file)
                .map(|m| m.len())
                .unwrap_or(0);
            
            if file_size == 0 {
                tracing::error!(event = "yt_dlp_empty_file", path = ?temp_file);
                return Err("yt-dlp created empty file".to_string());
            }
            
            tracing::info!(
                event = "youtube_audio_extracted",
                file_size = file_size,
                path = ?temp_file
            );
            
            Ok(temp_file)
        }
    })
    .await
    .map_err(|e| format!("Task failed: {e}"))?;
    
    let temp_file_path = temp_file_path?;
    
    // Convert path to string for player
    let file_path_str = temp_file_path
        .to_str()
        .ok_or("Invalid temp file path")?
        .to_string();
    
    // Play the audio through the player
    player.play_url(file_path_str, 0.7).map_err(|e| {
        tracing::error!(event = "player_error", error = %e);
        let _ = fs::remove_file(&temp_file_path);
        e
    })?;
    
    tracing::info!(event = "youtube_play_success", video_id = %video_id);
    
    Ok(PlayYoutubeTrackResponse {
        video_id,
        title: "YouTube Track".to_string(),
        status: "playing".to_string(),
    })
}

