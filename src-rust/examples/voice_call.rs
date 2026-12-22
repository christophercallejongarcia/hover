//! Opt-in live check of a Gemini Live 1 call through Hover's own voice
//! engine, with no window, microphone or speakers. Every call is a real one
//! with your Google key and counts against its quota.
//!
//! HOVER_DATA_DIR=/tmp/hover-voice cargo run --example voice_call -- say "What is the capital of France?"
//! HOVER_DATA_DIR=/tmp/hover-voice cargo run --example voice_call -- clip question.wav say "And of Spain?"
//! HOVER_DATA_DIR=/tmp/hover-voice cargo run --example voice_call -- --calls 3 say "Hello"
//!
//! With HOVER_DATA_DIR set, keys come only from the file HOVER_ENV_FILE
//! names, for example HOVER_ENV_FILE="$HOME/.env".
//!
//! `say` submits the words as one typed turn of the call. `clip` streams a
//! 16 kHz mono 16-bit WAV as microphone audio at real speed, so the provider
//! has to hear and transcribe it. On a Mac,
//! `say -o question.wav --data-format=LEI16@16000 "..."` writes such a file.
//! Each turn waits for the spoken reply. `--calls N` places the same call N
//! times in a row. The run fails when a turn gets no reply.
//!
//! Claude Code is the agent, in YOLO mode. Only the hand-off to Claude Code
//! may run. Every other tool the model asks for is refused and printed. An
//! approval card is declined unless HOVER_AGENT_APPROVE=1. `voice.log` in
//! the data folder keeps what each call did.
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use reflexdesk::{
    engine::{Network, Runtime},
    model::Mode,
    platform::Native,
    settings::{Keys, Prefs, Speech, Vessel},
    voice::Voice,
};
use serde_json::Value;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::sync::mpsc;
use uuid::Uuid;

/// 20 ms of 16 kHz mono 16-bit audio, the packet the widget sends.
const PACKET: usize = 640;
const QUIET: Duration = Duration::from_secs(45);
const TURN_LIMIT: Duration = Duration::from_secs(420);

enum Turn {
    Say(String),
    Clip(Vec<u8>),
}

fn samples(path: &str) -> Result<Vec<u8>> {
    let file = std::fs::read(path).with_context(|| format!("Could not read {path}"))?;
    ensure!(
        file.len() > 12 && &file[..4] == b"RIFF" && &file[8..12] == b"WAVE",
        "{path} is not a WAV file"
    );
    let (mut at, mut format, mut data) = (12, None, None);
    while at + 8 <= file.len() {
        let size = u32::from_le_bytes(file[at + 4..at + 8].try_into()?) as usize;
        let body = file.get(at + 8..(at + 8 + size).min(file.len()));
        match &file[at..at + 4] {
            b"fmt " => format = body,
            b"data" => data = body,
            _ => {}
        }
        at += 8 + size + size % 2;
    }
    let format = format.filter(|f| f.len() >= 16).context("No format")?;
    let field = |from: usize| u16::from_le_bytes([format[from], format[from + 1]]);
    let rate = u32::from_le_bytes(format[4..8].try_into()?);
    ensure!(
        field(0) == 1 && field(2) == 1 && rate == 16000 && field(14) == 16,
        "{path} must be 16 kHz mono 16-bit PCM"
    );
    Ok(data.context("No audio data")?.to_vec())
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut calls = 1;
    let mut turns = vec![];
    while let Some(word) = args.next() {
        let mut value = || args.next().with_context(|| format!("{word} needs a value"));
        match word.as_str() {
            "--calls" => calls = value()?.parse().context("--calls needs a number")?,
            "say" => turns.push(Turn::Say(value()?)),
            "clip" => turns.push(Turn::Clip(samples(&value()?)?)),
            _ => bail!("Use --calls N, say \"words\" or clip file.wav"),
        }
    }
    ensure!(!turns.is_empty(), "Pass say \"words\" or clip file.wav");
    let dir = std::path::PathBuf::from(
        std::env::var_os("HOVER_DATA_DIR").context("Set HOVER_DATA_DIR to a scratch folder")?,
    );
    let start = Instant::now();
    let stamp = move || format!("{:>6} ms ", start.elapsed().as_millis());
    let (events, mut inbox) = mpsc::unbounded_channel::<Value>();
    let rt = Arc::new(Runtime::new(
        dir.clone(),
        Arc::new(Native),
        Keys::load(false),
        Prefs {
            vessel: Vessel::Claude,
            voice: Speech::Gemini,
            chrome_profile: std::env::var("HOVER_CHROME_PROFILE").unwrap_or_default(),
            onboarded: true,
            screen: false,
            workspace: false,
            embedding: false,
            ..Default::default()
        },
        Arc::new(Network),
        Arc::new(move |kind, data| match kind {
            "voice" => {
                let _ = events.send(data);
            }
            "step" => println!(
                "{} step      {} {}",
                stamp(),
                data["message"].as_str().unwrap_or_default(),
                data["reason"].as_str().unwrap_or_default()
            ),
            "review" => println!(
                "{} CARD      {} · {}",
                stamp(),
                data["label"].as_str().unwrap_or_default(),
                data["context"].as_str().unwrap_or_default()
            ),
            _ => {}
        }),
    )?);
    rt.select_mode(Mode::Yolo, false)?;
    let approve = std::env::var_os("HOVER_AGENT_APPROVE").is_some_and(|v| v == "1");
    let cards = {
        let rt = rt.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(200)).await;
                if let Some(card) = rt.card() {
                    let _ = rt.respond(&card.nonce, approve);
                }
            }
        })
    };
    // Tools the model has asked for that have not reported back yet.
    let running = Arc::new(AtomicUsize::new(0));
    let asked = running.clone();
    let voice = Voice::restricted(move |name, _| {
        asked.fetch_add(1, Ordering::SeqCst);
        let allowed = name == reflexdesk::tools::AGENT_TOOL.0;
        println!(
            "{} tool      {name} {}",
            stamp(),
            if allowed { "runs" } else { "refused" }
        );
        allowed
    });
    let mut silent = 0;
    for call in 1..=calls {
        let id = Uuid::new_v4();
        let dialled = Instant::now();
        voice
            .open_for(rt.clone(), Speech::Gemini, id)
            .await
            .with_context(|| format!("Call {call} did not start"))?;
        println!(
            "{} call {call}    ready after {} ms",
            stamp(),
            dialled.elapsed().as_millis()
        );
        let id = id.to_string();
        for turn in &turns {
            while inbox.try_recv().is_ok() {}
            let mut packets = match turn {
                Turn::Say(words) => {
                    voice.input(&id, "text", words)?;
                    println!("{} typed     {words}", stamp());
                    [0u8; 0].chunks(PACKET)
                }
                Turn::Clip(audio) => {
                    println!("{} speaking  {} ms of audio", stamp(), audio.len() / 32);
                    audio.chunks(PACKET)
                }
            };
            let spoken = matches!(turn, Turn::Clip(_));
            let mut pace = tokio::time::interval(Duration::from_millis(20));
            let (mut heard, mut reply, mut chunks) = (String::new(), String::new(), 0);
            let began = Instant::now();
            let mut last = Instant::now();
            let answered = loop {
                let waiting = running.load(Ordering::SeqCst) > 0;
                if began.elapsed() > TURN_LIMIT || (!waiting && last.elapsed() > QUIET) {
                    break false;
                }
                tokio::select! {
                    // A microphone keeps sending room noise after the last
                    // word. Silence here lets the provider end the turn.
                    // Like the widget, stop once the reply plays.
                    _ = pace.tick(), if spoken && chunks == 0 => {
                        let packet = packets.next().map(<[u8]>::to_vec).unwrap_or_else(|| vec![0; PACKET]);
                        voice.input(&id, "audio", &STANDARD.encode(packet))?;
                    }
                    event = inbox.recv() => {
                        let event = event.context("Voice events stopped")?;
                        last = Instant::now();
                        match event["type"].as_str() {
                            Some("text") => {
                                let words = event["text"].as_str().unwrap_or_default();
                                if event["role"] == "user" { heard.push_str(words) } else { reply.push_str(words) }
                            }
                            Some("audio") => chunks += 1,
                            Some("tool") => {
                                running.fetch_sub(1, Ordering::SeqCst);
                                println!("{} tool      {} {}", stamp(), event["name"].as_str().unwrap_or_default(),
                                    if event["ok"] == true { "returned" } else { "failed" });
                            }
                            Some("turn") if chunks > 0 && running.load(Ordering::SeqCst) == 0 => break true,
                            Some("ended") => {
                                println!("{} ended     {}", stamp(), event["message"].as_str().unwrap_or_default());
                                break false
                            }
                            _ => {}
                        }
                    }
                    _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                }
            };
            if spoken {
                println!("{} heard     {}", stamp(), heard.trim());
            }
            if answered {
                println!(
                    "{} reply     {} · {chunks} audio chunks",
                    stamp(),
                    reply.trim()
                );
            } else {
                silent += 1;
                println!(
                    "{} NO REPLY  after {} s",
                    stamp(),
                    began.elapsed().as_secs()
                );
                break;
            }
        }
        voice.close_id(&id);
        // The engine reports the end of a call it still owned.
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
    cards.abort();
    println!("log: {}", dir.join("voice.log").display());
    ensure!(
        silent == 0,
        "{silent} of {calls} calls had a turn without a reply"
    );
    Ok(())
}
