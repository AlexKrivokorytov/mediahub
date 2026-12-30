//! YouTube search and audio download through `yt-dlp`. No API key is needed.

use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, PartialEq, Serialize)]
pub struct Video {
    id: String,
    title: String,
    channel: String,
    duration_sec: Option<u64>,
}

fn run(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("yt-dlp")
        .args(args)
        .output()
        .map_err(|error| format!("Cannot start yt-dlp, is it installed? {error}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        let message = String::from_utf8_lossy(&output.stderr);
        Err(message
            .lines()
            .last()
            .unwrap_or("yt-dlp failed")
            .to_string())
    }
}

pub fn search(query: &str) -> Result<Vec<Video>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Enter a search query".into());
    }
    let target = format!("ytsearch10:{query}");
    parse_search(&run(&[
        "--flat-playlist",
        "--dump-single-json",
        "--no-warnings",
        &target,
    ])?)
}

fn parse_search(json: &[u8]) -> Result<Vec<Video>, String> {
    let data: Value = serde_json::from_slice(json)
        .map_err(|error| format!("Unexpected yt-dlp output: {error}"))?;
    let entries = data["entries"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    Ok(entries
        .iter()
        .filter_map(|entry| {
            let id = entry["id"].as_str().filter(|id| is_video_id(id))?;
            Some(Video {
                id: id.to_string(),
                title: entry["title"].as_str().unwrap_or("Untitled").to_string(),
                channel: entry["channel"]
                    .as_str()
                    .or_else(|| entry["uploader"].as_str())
                    .unwrap_or("Unknown channel")
                    .to_string(),
                duration_sec: entry["duration"].as_f64().map(|seconds| seconds as u64),
            })
        })
        .collect())
}

/// The id ends up in a command line and a file name, so only the YouTube alphabet is allowed.
fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Saves the audio track as a temporary MP3 file (needs `ffmpeg`).
pub fn download_audio(video_id: &str) -> Result<PathBuf, String> {
    if !is_video_id(video_id) {
        return Err("Invalid video id".into());
    }
    let file = std::env::temp_dir().join(format!("mediahub_{video_id}.mp3"));
    let template = file.with_extension("%(ext)s");
    let url = format!("https://www.youtube.com/watch?v={video_id}");
    run(&[
        "-f",
        "bestaudio",
        "-x",
        "--audio-format",
        "mp3",
        "--no-playlist",
        "-o",
        &template.to_string_lossy(),
        &url,
    ])?;
    if file.exists() {
        Ok(file)
    } else {
        Err("yt-dlp did not produce an audio file".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_results_and_skips_unsafe_ids() {
        let json = br#"{"entries": [
            {"id": "dQw4w9WgXcQ", "title": "Song", "uploader": "Band", "duration": 212.0},
            {"id": "../../etc", "title": "Bad"}
        ]}"#;

        assert_eq!(
            parse_search(json).unwrap(),
            [Video {
                id: "dQw4w9WgXcQ".into(),
                title: "Song".into(),
                channel: "Band".into(),
                duration_sec: Some(212),
            }]
        );
    }

    #[test]
    fn rejects_invalid_input_before_starting_yt_dlp() {
        assert!(search("  ").is_err());
        assert!(download_audio("--exec=calc").is_err());
    }
}
