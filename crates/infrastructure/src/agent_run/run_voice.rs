//! [`RunVoice`].

use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use domain::{AgentOutputChange, AgentRequestAnswer};
use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;
use tokio::sync::mpsc;

use crate::agent::{AgentDialogue, WorkEnd};

/// What this side of a run says to its program, and how the program said that it ended.
pub(super) struct RunVoice(Mutex<Speaking>);

/// What this side already said, on its way to the program.
pub(super) struct SpokenLines(mpsc::UnboundedReceiver<String>);

impl SpokenLines {
    /// Sends the lines in the background: a program that is busy writing does not read, and nobody
    /// waits for it.
    pub(super) fn go_to(mut self, mut input: ChildStdin) {
        tokio::spawn(async move {
            while let Some(line) = self.0.recv().await {
                let sent = input.write_all(format!("{line}\n").as_bytes()).await;
                if sent.is_err() || input.flush().await.is_err() {
                    break;
                }
            }
        });
    }
}

struct Speaking {
    dialogue: Box<dyn AgentDialogue>,
    /// Lines on their way to the program. Its input closes when this goes away.
    lines: Option<mpsc::UnboundedSender<String>>,
    over: Option<(WorkEnd, Instant)>,
}

impl RunVoice {
    /// Begins the conversation. What it says waits until the program is there.
    pub(super) fn begin(mut dialogue: Box<dyn AgentDialogue>) -> (Self, SpokenLines) {
        let opening = dialogue.open();
        let (lines, waiting) = mpsc::unbounded_channel();
        let own = Speaking { dialogue, lines: Some(lines), over: None };
        own.say(opening);
        (Self(Mutex::new(own)), SpokenLines(waiting))
    }

    /// Takes a line of the program in, and answers what needs no person.
    pub(super) fn hear(&self, raw: &str, shown: &str) -> Vec<AgentOutputChange> {
        let mut own = self.speaking();
        let heard = own.dialogue.hear(raw, shown);
        own.say(heard.say);
        if let Some(end) = heard.over {
            own.over.get_or_insert((end, Instant::now()));
            own.lines = None;
        }
        drop(own);
        heard.changes
    }

    /// Tells the program what a person answered.
    pub(super) fn answer(&self, item_id: &str, answer: &AgentRequestAnswer) {
        let mut own = self.speaking();
        let lines = own.dialogue.answer(item_id, answer);
        own.say(lines);
    }

    /// The program wrote its last line.
    pub(super) fn end(&self) -> Vec<AgentOutputChange> {
        self.speaking().dialogue.end()
    }

    /// How the work ended and when, if the program told.
    pub(super) fn over(&self) -> Option<(WorkEnd, Instant)> {
        self.speaking().over
    }

    fn speaking(&self) -> std::sync::MutexGuard<'_, Speaking> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Speaking {
    fn say(&self, lines: Vec<String>) {
        if let Some(out) = &self.lines {
            for line in lines {
                let _ = out.send(line);
            }
        }
    }
}
