use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use application::agent_update::ports::{AgentReleases, KnownRelease, ReleaseQuestion};
use application::shared::ports::Clock;
use domain::LatestVersionSource;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

use super::{PublishedAgentReleases, RECENT_MS};

#[derive(Default)]
struct HandClock(AtomicU64);

impl Clock for HandClock {
    fn now_rfc3339(&self) -> String {
        String::new()
    }

    fn unix_millis(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

type Asked = Arc<Mutex<Vec<String>>>;

/// Answers what the three places answer, and notes what was asked.
async fn world() -> (PublishedAgentReleases, Arc<HandClock>, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = format!("http://{}", listener.local_addr().expect("address"));
    let asked = Asked::default();
    let noted = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = vec![0; 4096];
            let read = stream.read(&mut request).await.expect("read");
            let request = String::from_utf8_lossy(&request[..read]).into_owned();
            let path = request.split(' ').nth(1).expect("path").to_owned();
            let body = match path.as_str() {
                "/cask/claude-code.json" => r#"{"version":"2.1.360,abc"}"#,
                "/formula/gemini-cli.json" => r#"{"versions":{"stable":"0.53.1"}}"#,
                "/@openai/codex/latest" => r#"{"version":"0.166.0"}"#,
                _ => "",
            };
            noted.lock().await.push(path);
            let status = if body.is_empty() { "404 Not Found" } else { "200 OK" };
            let length = body.len();
            let answer = format!(
                "HTTP/1.1 {status}\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}"
            );
            stream.write_all(answer.as_bytes()).await.expect("write");
        }
    });
    let clock = Arc::new(HandClock::default());
    let own: Arc<dyn Clock> = Arc::clone(&clock) as Arc<dyn Clock>;
    (PublishedAgentReleases::at(&address, &address, own).expect("releases"), clock, asked)
}

fn homebrew(cask: bool, name: &str) -> ReleaseQuestion {
    let source = LatestVersionSource::Homebrew { cask, name: name.to_owned() };
    ReleaseQuestion { executable: String::new(), source }
}

fn versions(answers: Vec<KnownRelease>) -> Vec<Option<String>> {
    answers.into_iter().map(|own| own.version).collect()
}

#[tokio::test]
async fn each_place_is_asked_in_its_way() {
    let (releases, _, _) = world().await;
    let codex = LatestVersionSource::Npm("@openai/codex");
    let questions = [
        homebrew(true, "claude-code"),
        homebrew(false, "gemini-cli"),
        ReleaseQuestion { executable: String::new(), source: codex },
        homebrew(true, "of-a-tap"),
    ];
    let told = versions(releases.latest(&questions, false).await);
    let version = |own: &str| Some(own.to_owned());
    assert_eq!(told, [version("2.1.360"), version("0.53.1"), version("0.166.0"), None]);
}

#[tokio::test]
async fn an_answer_serves_for_a_while() {
    let (releases, clock, asked) = world().await;
    let question = [homebrew(true, "claude-code")];
    for (now, fresh, times) in
        [(0, false, 1), (1, false, 1), (2, true, 2), (RECENT_MS + 2, false, 3)]
    {
        clock.0.store(now, Ordering::Relaxed);
        releases.latest(&question, fresh).await;
        assert_eq!(asked.lock().await.len(), times);
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_cli_that_knows_is_asked() {
    use std::os::unix::fs::PermissionsExt;

    let (releases, _, _) = world().await;
    let folder = tempfile::tempdir().expect("folder");
    let program = folder.path().join("cli");
    let script = "#!/bin/sh\n[ \"$1\" = about ] && echo '{\"latestVersion\":\"2026.12.27-1a\"}'\n";
    std::fs::write(&program, script).expect("script");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("mode");
    let ask = |field| ReleaseQuestion {
        executable: program.display().to_string(),
        source: LatestVersionSource::Program { args: &["about"], field },
    };
    let told = versions(releases.latest(&[ask("latestVersion"), ask("other")], false).await);
    assert_eq!(told, [Some("2026.12.27-1a".to_owned()), None]);
}

#[cfg(unix)]
#[tokio::test]
async fn a_cli_written_while_other_programs_start_is_still_asked() {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicBool, Ordering};

    let stop = Arc::new(AtomicBool::new(false));
    let spawners: Vec<_> = (0..8)
        .map(|_| {
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    let _ = std::process::Command::new("/bin/true").status();
                }
            })
        })
        .collect();

    let (releases, _, _) = world().await;
    let script = "#!/bin/sh\n[ \"$1\" = about ] && echo '{\"latestVersion\":\"2026.12.27-1a\"}'\n";
    for _ in 0..80 {
        let folder = tempfile::tempdir().expect("folder");
        let program = folder.path().join("cli");
        std::fs::write(&program, script).expect("script");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("mode");
        let question = ReleaseQuestion {
            executable: program.display().to_string(),
            source: LatestVersionSource::Program { args: &["about"], field: "latestVersion" },
        };
        let told = versions(releases.latest(&[question], false).await);
        assert_eq!(told, [Some("2026.12.27-1a".to_owned())]);
    }
    stop.store(true, Ordering::Relaxed);
    for spawner in spawners {
        spawner.join().expect("spawner");
    }
}
