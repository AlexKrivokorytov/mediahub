use std::fs;
use std::io::Cursor;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use rodio::{Decoder, OutputStream, Sink};

pub enum PlayerCmd {
    PlayUrl(String, f32),
    Pause,
    SetVolume(f32),
}

#[derive(Clone)]
pub struct PlayerHandle {
    tx: Sender<PlayerCmd>,
}

impl PlayerHandle {
    pub fn play_url(&self, url: String, volume: f32) -> Result<(), String> {
        self.tx
            .send(PlayerCmd::PlayUrl(url, volume))
            .map_err(|e| e.to_string())
    }

    pub fn pause(&self) -> Result<(), String> {
        self.tx.send(PlayerCmd::Pause).map_err(|e| e.to_string())
    }

    pub fn set_volume(&self, v: f32) -> Result<(), String> {
        self.tx
            .send(PlayerCmd::SetVolume(v))
            .map_err(|e| e.to_string())
    }
}

pub fn start_audio_engine() -> PlayerHandle {
    let (tx, rx): (Sender<PlayerCmd>, Receiver<PlayerCmd>) = channel();

    thread::spawn(move || {
        let (_stream, handle) = match OutputStream::try_default() {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("[audio] Output stream error: {}", e);
                return;
            }
        };

        let mut sink: Option<Sink> = None;

        while let Ok(cmd) = rx.recv() {
            match cmd {
                PlayerCmd::PlayUrl(source, next_volume) => {
                    let volume = next_volume.clamp(0.0, 1.0);
                    let audio_bytes = if source.starts_with("http://")
                        || source.starts_with("https://")
                    {
                        reqwest::blocking::get(&source)
                            .and_then(|r| r.error_for_status())
                            .and_then(|r| r.bytes().map_err(|e| e.into()))
                            .map(|bytes| bytes.to_vec())
                            .map_err(|e| format!("download error: {}", e))
                    } else {
                        fs::read(&source).map_err(|e| format!("file read error: {}", e))
                    };

                    match audio_bytes {
                        Ok(bytes) => {
                            let cursor = Cursor::new(bytes);
                            match Decoder::new(cursor) {
                                Ok(decoded) => {
                                    let next_sink =
                                        Sink::try_new(&handle).unwrap_or_else(|_| Sink::new_idle().0);
                                    next_sink.set_volume(volume);
                                    next_sink.append(decoded);
                                    next_sink.play();
                                    sink = Some(next_sink);
                                }
                                Err(e) => eprintln!("[audio] Decoder error: {}", e),
                            }
                        }
                        Err(e) => eprintln!("[audio] Source error: {}", e),
                    }
                }
                PlayerCmd::Pause => {
                    if let Some(ref current_sink) = sink {
                        current_sink.pause();
                    }
                }
                PlayerCmd::SetVolume(next_volume) => {
                    let volume = next_volume.clamp(0.0, 1.0);
                    if let Some(ref current_sink) = sink {
                        current_sink.set_volume(volume);
                    }
                }
            }
        }
    });

    PlayerHandle { tx }
}
