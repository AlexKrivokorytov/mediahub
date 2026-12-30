//! Audio output lives on its own thread because `rodio`'s stream cannot be moved between threads.

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::io::Cursor;
use std::sync::mpsc::{channel, Sender};
use std::thread;

enum Command {
    Play(String, Sender<Result<(), String>>),
    Pause,
    Resume,
    SetVolume(f32),
}

#[derive(Clone)]
pub struct PlayerHandle {
    commands: Sender<Command>,
}

impl PlayerHandle {
    /// Loads a file path or URL and starts playing it. Blocks until it is loaded.
    pub fn play(&self, source: String) -> Result<(), String> {
        let (reply, result) = channel();
        self.send(Command::Play(source, reply))?;
        result.recv().map_err(|error| error.to_string())?
    }

    pub fn pause(&self) -> Result<(), String> {
        self.send(Command::Pause)
    }

    pub fn resume(&self) -> Result<(), String> {
        self.send(Command::Resume)
    }

    pub fn set_volume(&self, volume: f32) -> Result<(), String> {
        if !(0.0..=1.0).contains(&volume) {
            return Err("Volume must be between 0 and 1".into());
        }
        self.send(Command::SetVolume(volume))
    }

    fn send(&self, command: Command) -> Result<(), String> {
        self.commands
            .send(command)
            .map_err(|_| "The audio thread has stopped".to_string())
    }
}

fn load(source: &str, output: &OutputStreamHandle, volume: f32) -> Result<Sink, String> {
    let bytes = if source.starts_with("http://") || source.starts_with("https://") {
        reqwest::blocking::get(source)
            .and_then(|response| response.error_for_status())
            .and_then(|response| response.bytes())
            .map_err(|error| format!("Download failed: {error}"))?
            .to_vec()
    } else {
        std::fs::read(source).map_err(|error| format!("Cannot read audio: {error}"))?
    };
    let audio = Decoder::new(Cursor::new(bytes))
        .map_err(|error| format!("Unsupported audio format: {error}"))?;
    let sink = Sink::try_new(output).map_err(|error| error.to_string())?;
    sink.set_volume(volume);
    sink.append(audio);
    Ok(sink)
}

pub fn start_audio_engine() -> PlayerHandle {
    let (commands, receiver) = channel();

    thread::spawn(move || {
        let output = OutputStream::try_default();
        let mut sink: Option<Sink> = None;
        let mut volume = 0.5;

        for command in receiver {
            match command {
                Command::Play(source, reply) => {
                    let result = match &output {
                        Ok((_stream, handle)) => load(&source, handle, volume).map(|next| {
                            sink = Some(next);
                        }),
                        Err(error) => Err(format!("No audio output: {error}")),
                    };
                    let _ = reply.send(result);
                }
                Command::Pause => {
                    if let Some(sink) = &sink {
                        sink.pause();
                    }
                }
                Command::Resume => {
                    if let Some(sink) = &sink {
                        sink.play();
                    }
                }
                Command::SetVolume(next) => {
                    volume = next;
                    if let Some(sink) = &sink {
                        sink.set_volume(volume);
                    }
                }
            }
        }
    });

    PlayerHandle { commands }
}
