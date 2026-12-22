//! Opt-in live check of the Claude Code agent with a disposable Hover
//! profile. It runs your local `claude` CLI with your own Claude Code setup.
//!
//! HOVER_DATA_DIR=/tmp/hover-agent cargo run --example claude_agent -- typed "Ask Claude Code to list my open pull requests"
//! HOVER_DATA_DIR=/tmp/hover-agent cargo run --example claude_agent -- voice "Open the example.org home page in Chrome"
//!
//! `typed` goes through the typed request route. `voice` calls the same
//! `delegate_to_claude_code` tool a Gemini voice session uses. Set
//! HOVER_CHROME_PROFILE to a Chrome profile folder to pin browser work.
//! Runs in YOLO mode. An approval card is printed and declined, which ends
//! the task, unless HOVER_AGENT_APPROVE=1.
use anyhow::{Context, Result};
use reflexdesk::{
    engine::{Network, Runtime},
    model::{Mode, Origin},
    platform::Native,
    settings::{Keys, Prefs, Vessel},
};
use serde_json::json;
use std::{sync::Arc, time::Instant};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let how = args.first().map(String::as_str).unwrap_or_default();
    let request = args
        .get(1)
        .context("Pass typed|voice and a request")?
        .clone();
    let dir =
        std::env::var_os("HOVER_DATA_DIR").context("Set HOVER_DATA_DIR to a scratch folder")?;
    let start = Instant::now();
    let rt = Arc::new(Runtime::new(
        dir.into(),
        Arc::new(Native),
        Keys::load(false),
        Prefs {
            vessel: Vessel::Claude,
            chrome_profile: std::env::var("HOVER_CHROME_PROFILE").unwrap_or_default(),
            ..Default::default()
        },
        Arc::new(Network),
        Arc::new(move |kind, data| match kind {
            "step" => println!(
                "{:>6} ms  {:<9} {} {}",
                start.elapsed().as_millis(),
                data["phase"].as_str().unwrap_or_default(),
                data["message"].as_str().unwrap_or_default(),
                data["reason"].as_str().unwrap_or_default()
            ),
            "review" => println!(
                "{:>6} ms  CARD      {} · {}\n{}",
                start.elapsed().as_millis(),
                data["label"].as_str().unwrap_or_default(),
                data["context"].as_str().unwrap_or_default(),
                data["details"].as_str().unwrap_or_default()
            ),
            _ => {}
        }),
    )?);
    rt.select_mode(Mode::Yolo, false)?;
    let approve = std::env::var_os("HOVER_AGENT_APPROVE").is_some_and(|v| v == "1");
    let answer = {
        let rt = rt.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                if let Some(card) = rt.card() {
                    let _ = rt.respond(&card.nonce, approve);
                }
            }
        })
    };
    let result = match how {
        "typed" => rt.run("live".into(), request, Origin::Local).await,
        "voice" => {
            reflexdesk::bridge::client_tool(&rt, "delegate_to_claude_code", json!({"task":request}))
                .await
        }
        _ => anyhow::bail!("Choose typed or voice"),
    };
    answer.abort();
    match result {
        Ok(value) => println!(
            "{:>6} ms  RESULT    {}\n{}",
            start.elapsed().as_millis(),
            value["via"],
            value["answer"].as_str().unwrap_or(&value.to_string())
        ),
        Err(error) => println!("{:>6} ms  STOPPED   {error}", start.elapsed().as_millis()),
    }
    Ok(())
}
