//! A short local record of what a voice call did, in `voice.log` next to
//! the settings. It keeps transport facts only: service, timings, counts,
//! close codes and Hover's own messages. Never transcripts, audio, tool
//! arguments, provider error text or credentials.
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::Instant,
};

const FILE: &str = "voice.log";
const KEEP: u64 = 256 * 1024;

pub(crate) fn note(dir: &Path, call: &str, line: &str) {
    let path = dir.join(FILE);
    if fs::metadata(&path).is_ok_and(|m| m.len() > KEEP) {
        let _ = fs::rename(&path, dir.join(format!("{FILE}.1")));
    }
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    let stamp = now
        .format(time::macros::format_description!(
            "[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]"
        ))
        .unwrap_or_default();
    let call = call.get(..8).unwrap_or(call);
    let line: String = line.chars().filter(|c| !c.is_control()).take(400).collect();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{stamp} {call} {line}");
    }
}

/// Per-turn counters for a Gemini Live call. A turn with input audio and
/// no reply is the failure a person cannot see from the outside.
pub(crate) struct Turn {
    started: Instant,
    pub(crate) sent: u32,
    heard: bool,
    first_reply: Option<u128>,
    pub(crate) replies: u32,
}
impl Turn {
    pub(crate) fn new() -> Self {
        Self {
            started: Instant::now(),
            sent: 0,
            heard: false,
            first_reply: None,
            replies: 0,
        }
    }
    pub(crate) fn heard(&mut self) {
        self.heard = true
    }
    pub(crate) fn reply(&mut self) {
        self.replies += 1;
        self.first_reply
            .get_or_insert_with(|| self.started.elapsed().as_millis());
    }
    pub(crate) fn summary(&mut self, end: &str) -> String {
        let line = format!(
            "{end}: mic packets {} · speech transcribed {} · reply audio {} chunks{}",
            self.sent,
            if self.heard { "yes" } else { "no" },
            self.replies,
            self.first_reply
                .map(|ms| format!(" · first after {ms} ms"))
                .unwrap_or_default()
        );
        *self = Self::new();
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_log_keeps_one_line_per_event_and_rotates() {
        let dir = tempfile::tempdir().unwrap();
        note(dir.path(), "0123456789abcdef", "open gemini\nforged line");
        let text = fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(text.contains(" 01234567 open geminiforged line"));
        fs::write(dir.path().join(FILE), vec![b'x'; KEEP as usize + 1]).unwrap();
        note(dir.path(), "id", "after rotation");
        assert!(dir.path().join("voice.log.1").exists());
        let fresh = fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(fresh.ends_with("id after rotation\n"));
    }
    #[test]
    fn a_turn_summary_shows_whether_anything_came_back() {
        let mut turn = Turn::new();
        turn.sent = 12;
        assert_eq!(
            turn.summary("turn end"),
            "turn end: mic packets 12 · speech transcribed no · reply audio 0 chunks"
        );
        turn.heard();
        turn.reply();
        assert!(turn
            .summary("turn")
            .contains("speech transcribed yes · reply audio 1 chunks · first after"));
        assert_eq!(turn.sent, 0);
    }
}
