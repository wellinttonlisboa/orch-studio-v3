//! [`Glab`].

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use application::merge_request::ports::HostCli;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{CodeHost, HostPerson};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::time::timeout;
use tracing::warn;

use super::call::{Answer, Call, MAX_BYTES};
use super::rest_rows::User;
use crate::system::find_program;

const LIMIT: Duration = Duration::from_secs(30);
/// How long who is signed in is remembered.
const SIGNED_IN: Duration = Duration::from_mins(5);
/// The same for nobody, who may sign in at any time.
const SIGNED_OUT: Duration = Duration::from_secs(15);
/// `glab` would send these to any server it is asked about. Without them it uses the sign-in that
/// it keeps for each one.
const TOKENS: [&str; 4] = ["GITLAB_TOKEN", "GITLAB_ACCESS_TOKEN", "OAUTH_TOKEN", "CI_JOB_TOKEN"];
const UNREACHABLE: &str = "merge_request.unreachable";
const KEY_REFUSED: &str = "merge_request.key_refused";
const TOO_LONG: &str = "merge_request.answer_too_long";

/// Who was signed in to a server, and when that was asked.
#[derive(Clone)]
struct Seen {
    person: Option<HostPerson>,
    at: Instant,
}

/// The official command line of GitLab. The app never sees the credential that it keeps.
#[derive(Default)]
pub struct Glab {
    /// Name of the program, for the tests.
    program: Option<String>,
    known: Mutex<HashMap<String, Seen>>,
}

impl Glab {
    #[cfg(test)]
    pub(super) fn at(program: &str) -> Self {
        Self { program: Some(program.to_owned()), known: Mutex::default() }
    }

    fn remembered(&self, host: &CodeHost) -> Option<Seen> {
        let seen = self.known.lock().ok()?.get(&host.to_string()).cloned()?;
        let limit = if seen.person.is_some() { SIGNED_IN } else { SIGNED_OUT };
        (seen.at.elapsed() < limit).then_some(seen)
    }

    pub(super) async fn send(&self, host: &CodeHost, call: &Call) -> Result<Answer, PortError> {
        let refused = |code| PortError::Refused { code, subject: host.name().to_owned() };
        let answer = timeout(LIMIT, self.run(host, call)).await.unwrap_or_else(|_| {
            warn!(host = host.name(), "glab took too long");
            Err(refused(UNREACHABLE))
        })?;
        if answer.status == 401
            && let Ok(mut known) = self.known.lock()
        {
            known.remove(&host.to_string());
        }
        Ok(answer)
    }

    async fn run(&self, host: &CodeHost, call: &Call) -> Result<Answer, PortError> {
        let refused = |code| PortError::Refused { code, subject: host.name().to_owned() };
        let failed = |error: std::io::Error| PortError::Io(format!("glab: {error}"));
        let program = match &self.program {
            Some(own) => own.into(),
            None => find_program("glab").await.ok_or_else(|| refused(KEY_REFUSED))?,
        };
        let (method, page, body) = match call {
            Call::Query(body) => ("POST", "graphql", Some(body)),
            Call::Get(page) => ("GET", page.as_str(), None),
            Call::Post(page, body) => ("POST", page.as_str(), Some(body)),
        };
        let mut command = Command::new(program);
        command.args(["api", page, "--hostname", host.name(), "--method", method, "--include"]);
        if body.is_some() {
            command.args(["--header", "Content-Type: application/json", "--input", "-"]);
        }
        for token in TOKENS {
            command.env_remove(token);
        }
        let mut child = command
            // Not in a project: `glab` would read the one that is there.
            .current_dir(std::env::temp_dir())
            .env("NO_COLOR", "1")
            .env("GLAB_CHECK_UPDATE", "false")
            .stdin(if body.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(failed)?;
        let input = body.map(ToString::to_string).unwrap_or_default();
        let writer = child.stdin.take();
        let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
        let write = async {
            if let Some(mut own) = writer {
                // One that ended early tells why in what it wrote.
                let _ = own.write_all(input.as_bytes()).await;
            }
        };
        let read = |own: Option<Box<dyn tokio::io::AsyncRead + Send + Unpin>>| async move {
            let mut all = Vec::new();
            if let Some(own) = own {
                own.take(MAX_BYTES as u64 + 1).read_to_end(&mut all).await?;
            }
            Ok::<_, std::io::Error>(all)
        };
        let ((), out, err) = tokio::join!(
            write,
            read(stdout.map(|own| Box::new(own) as _)),
            read(stderr.map(|own| Box::new(own) as _))
        );
        let (out, err) = (out.map_err(failed)?, err.map_err(failed)?);
        if out.len() > MAX_BYTES {
            return Err(refused(TOO_LONG));
        }
        child.wait().await.map_err(failed)?;
        if let Some(answer) = read_answer(&out) {
            return Ok(answer);
        }
        let said = String::from_utf8_lossy(&err).to_lowercase();
        let signed_out =
            ["401", "unauthorized", "authenticat"].iter().any(|own| said.contains(own));
        // What it said may have an address with a credential.
        warn!(host = host.name(), signed_out, "glab gave no answer");
        Err(refused(if signed_out { KEY_REFUSED } else { UNREACHABLE }))
    }
}

/// Takes apart the status, the headers, and the content that `--include` shows.
fn read_answer(out: &[u8]) -> Option<Answer> {
    let first = out.split(|byte| *byte == b'\n').next()?;
    let first = std::str::from_utf8(first).ok()?;
    let status = first.strip_prefix("HTTP/")?.split(' ').nth(1)?.trim().parse().ok()?;
    let ends =
        |mark: &[u8]| out.windows(mark.len()).position(|own| own == mark).map(|at| at + mark.len());
    let start = [ends(b"\r\n\r\n"), ends(b"\n\n"), ends(b"\n\r\n")];
    let start = start.into_iter().flatten().min().unwrap_or(out.len());
    Some(Answer { status, body: out[start..].to_vec() })
}

#[async_trait]
impl HostCli for Glab {
    async fn is_installed(&self) -> bool {
        self.program.is_some() || find_program("glab").await.is_some()
    }

    async fn person(&self, host: &CodeHost) -> Option<HostPerson> {
        if let Some(own) = self.remembered(host) {
            return own.person;
        }
        let person = match self.send(host, &Call::Get("user".to_owned())).await {
            Ok(Answer { status: 200, body }) => serde_json::from_slice::<User>(&body).ok(),
            _ => None,
        };
        let person = person.map(HostPerson::from);
        if let Ok(mut known) = self.known.lock() {
            let seen = Seen { person: person.clone(), at: Instant::now() };
            known.insert(host.to_string(), seen);
        }
        person
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_what_comes_after_the_headers() {
        for text in [
            "HTTP/2.0 200 OK\nA: b\n\n{\n\n}",
            "HTTP/2.0 200 OK\r\nA: b\r\n\r\n{\n\n}",
            "HTTP/2.0 200 OK\nA: b\r\n\r\n{\n\n}",
        ] {
            let own = read_answer(text.as_bytes()).expect(text);
            assert_eq!((own.status, own.body.as_slice()), (200, &b"{\n\n}"[..]));
        }
        assert!(read_answer(b"").is_none());
        assert!(read_answer(b"{}").is_none());
    }
}
