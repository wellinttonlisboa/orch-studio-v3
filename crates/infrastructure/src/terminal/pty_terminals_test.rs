use std::time::Duration;

use application::terminal::ports::{TerminalEvent, TerminalFeed, Terminals};
use domain::{TerminalPlace, TerminalState};

use super::PtyTerminals;

/// Waits until the terminal wrote a text.
async fn until(feed: &mut TerminalFeed, text: &str) {
    let wait = async {
        while !String::from_utf8_lossy(&feed.past).contains(text) {
            if let TerminalEvent::Output(bytes) = feed.live.recv().await.expect("event") {
                feed.past.extend(bytes);
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(10), wait).await.expect(text);
}

async fn state(terminals: &PtyTerminals) -> TerminalState {
    terminals.list().await.expect("list").remove(0).state
}

async fn becomes(terminals: &PtyTerminals, expected: TerminalState) {
    let mut last = state(terminals).await;
    for _ in 0..100 {
        if last == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        last = state(terminals).await;
    }
    assert_eq!(last, expected);
}

#[tokio::test]
async fn a_terminal_tells_what_works_in_it_and_keeps_what_it_wrote() {
    let dir = tempfile::tempdir().expect("folder");
    let terminals = PtyTerminals::new();
    let folder = dir.path().to_str().expect("path");
    let session = terminals.open(TerminalPlace::Home, Some(folder), None, &[]).await.expect("open");
    let mut feed = terminals.follow(&session.id).await.expect("follow");
    becomes(&terminals, TerminalState::Idle).await;

    terminals.write(&session.id, b"touch here; echo o\"\"ne; sleep 30\n").await.expect("write");
    until(&mut feed, "one").await;
    assert!(dir.path().join("here").exists());
    becomes(&terminals, TerminalState::Running("sleep 30".to_owned())).await;

    terminals.write(&session.id, b"\x03").await.expect("stop");
    becomes(&terminals, TerminalState::Idle).await;
    terminals.write(&session.id, b"exit 3\n").await.expect("write");
    becomes(&terminals, TerminalState::Ended(Some(3))).await;

    // Who comes later still reads it.
    let again = terminals.follow(&session.id).await.expect("follow");
    assert!(String::from_utf8_lossy(&again.past).contains("one"));
    terminals.close(&session.id).await.expect("close");
    assert!(terminals.list().await.expect("list").is_empty());
    let gone = terminals.write(&session.id, b"x").await.expect_err("gone");
    assert!(gone.to_string().contains("terminal.not_found"), "{gone}");
}

#[tokio::test]
async fn closing_a_terminal_stops_its_program() {
    let dir = tempfile::tempdir().expect("folder");
    let terminals = PtyTerminals::new();
    let folder = dir.path().to_str().expect("path");
    let session = terminals.open(TerminalPlace::Home, Some(folder), None, &[]).await.expect("open");
    let program = b"sh -c 'echo $$ > pid; exec sleep 60'\n";
    terminals.write(&session.id, program).await.expect("write");
    let pid = loop {
        let pid = std::fs::read_to_string(dir.path().join("pid")).unwrap_or_default();
        if pid.ends_with('\n') {
            break pid.trim().to_owned();
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    terminals.close(&session.id).await.expect("close");
    for _ in 0..100 {
        let alive = std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid]).output();
        let alive = String::from_utf8(alive.expect("ps").stdout).expect("text");
        if alive.trim().is_empty() || alive.starts_with('Z') {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the program still works");
}

#[tokio::test]
async fn a_login_shell_starts_in_the_folder_it_was_given() {
    let dir = tempfile::tempdir().expect("folder");
    let terminals = PtyTerminals::new();
    let folder = dir.path().to_str().expect("path");
    let session = terminals.open(TerminalPlace::Home, Some(folder), None, &[]).await.expect("open");
    let mut feed = terminals.follow(&session.id).await.expect("follow");
    terminals.write(&session.id, b"pwd\n").await.expect("write");
    until(&mut feed, folder).await;
    terminals.close(&session.id).await.expect("close");
}

#[tokio::test]
async fn a_folder_that_is_gone_is_told() {
    let gone = PtyTerminals::new().open(TerminalPlace::Home, Some("/not/here"), None, &[]).await;
    assert!(gone.expect_err("gone").to_string().contains("project.not_a_folder"));
}
