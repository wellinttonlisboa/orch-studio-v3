//! Tests for [`super::BrowserMcpSignIn`] against a small authorization server.

use std::sync::{Arc, Mutex};

use orch_application::mcp::ports::{McpSessions, McpSignInFlow, McpSignInRequest, McpSignInWords};
use orch_application::shared::ports::{Clock, PortError};
use orch_application::vault::ports::SecretStorePort;
use orch_domain::{McpSignInState, SecretRef, VaultBackendKind};
use reqwest::Url;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::return_address::ReturnAddress;
use super::{BrowserMcpSignIn, OAuthMcpSessions};
use crate::shared::database::Database;

#[derive(Default)]
struct Vault(Mutex<Vec<(String, Vec<u8>)>>);

#[async_trait::async_trait]
impl SecretStorePort for Vault {
    async fn put(&self, place: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        self.delete(place).await?;
        self.0.lock().expect("vault").push((place.canonical(), value.to_vec()));
        Ok(())
    }

    async fn get(&self, place: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        let rows = self.0.lock().expect("vault");
        Ok(rows.iter().find(|(key, _)| *key == place.canonical()).map(|(_, value)| value.clone()))
    }

    async fn delete(&self, place: &SecretRef) -> Result<(), PortError> {
        self.0.lock().expect("vault").retain(|(key, _)| *key != place.canonical());
        Ok(())
    }

    fn backend_kind(&self) -> VaultBackendKind {
        VaultBackendKind::EncryptedLocalFallback
    }
}

struct Watch(Mutex<u64>);

impl Clock for Watch {
    fn now_rfc3339(&self) -> String {
        String::new()
    }

    fn unix_millis(&self) -> u64 {
        *self.0.lock().expect("watch")
    }
}

/// Requests the service got, as `METHOD target body`.
type Log = Arc<Mutex<Vec<String>>>;

/// MCP server and authorization server in one. `registers` offers client registration.
async fn service(registers: bool) -> (String, Log) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let origin = format!("http://{}", listener.local_addr().expect("address"));
    let (log, base) = (Log::default(), origin.clone());
    let seen = Arc::clone(&log);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut raw = Vec::new();
            let mut chunk = [0; 4096];
            loop {
                let read = stream.read(&mut chunk).await.expect("read");
                raw.extend_from_slice(&chunk[..read]);
                let text = String::from_utf8_lossy(&raw).to_ascii_lowercase();
                let Some(end) = text.find("\r\n\r\n") else { continue };
                let length = text
                    .split("content-length: ")
                    .nth(1)
                    .and_then(|rest| rest.lines().next())
                    .map_or(0, |length| length.trim().parse::<usize>().expect("length"));
                if raw.len() >= end + 4 + length {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&raw).into_owned();
            let (head, body) = text.split_once("\r\n\r\n").expect("head");
            let line = head.lines().next().expect("line").trim_end_matches(" HTTP/1.1").to_owned();
            seen.lock().expect("log").push(format!("{line} {body}"));
            let registration = if registers {
                format!(r#","registration_endpoint":"{base}/register""#)
            } else {
                String::new()
            };
            let (status, extra, answer) = match line.as_str() {
                "POST /mcp" => (
                    "401 Unauthorized",
                    format!("www-authenticate: Bearer resource_metadata=\"{base}/about\"\r\n"),
                    String::new(),
                ),
                "GET /about" => (
                    "200 OK",
                    String::new(),
                    format!(
                        r#"{{"authorization_servers":["{base}"],"scopes_supported":["read"]}}"#
                    ),
                ),
                "GET /.well-known/oauth-authorization-server" => (
                    "200 OK",
                    String::new(),
                    format!(
                        r#"{{"issuer":"{base}","authorization_endpoint":"{base}/consent","token_endpoint":"{base}/token","revocation_endpoint":"{base}/revoke"{registration}}}"#
                    ),
                ),
                "POST /register" => {
                    ("201 Created", String::new(), r#"{"client_id":"orch-1"}"#.to_owned())
                }
                "POST /token" => {
                    let access = if body.contains("refresh_token") { "a2" } else { "a1" };
                    let answer = format!(
                        r#"{{"access_token":"{access}","refresh_token":"r1","expires_in":3600}}"#
                    );
                    ("200 OK", String::new(), answer)
                }
                _ => ("404 Not Found", String::new(), String::new()),
            };
            let answer = format!(
                "HTTP/1.1 {status}\r\n{extra}content-type: application/json\r\nconnection: close\r\n\
                 content-length: {}\r\n\r\n{answer}",
                answer.len()
            );
            stream.write_all(answer.as_bytes()).await.expect("write");
        }
    });
    (origin, log)
}

struct Bench {
    dir: TempDir,
    vault: Arc<Vault>,
    watch: Arc<Watch>,
    sessions: Arc<OAuthMcpSessions>,
    flow: BrowserMcpSignIn,
}

async fn bench() -> Bench {
    let dir = TempDir::new().expect("dir");
    let (vault, watch) = (Arc::new(Vault::default()), Arc::new(Watch(Mutex::new(1_000))));
    let store: Arc<dyn SecretStorePort> = vault.clone();
    let clock: Arc<dyn Clock> = watch.clone();
    let sessions = Arc::new(
        OAuthMcpSessions::new(Database::in_dir(dir.path()), store, clock).expect("sessions"),
    );
    let free = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port = free.local_addr().expect("address").port();
    drop(free);
    let flow = BrowserMcpSignIn::returning_to(Arc::clone(&sessions), ReturnAddress::at(port));
    Bench { dir, vault, watch, sessions, flow }
}

fn request(address: &str) -> McpSignInRequest {
    let words = McpSignInWords {
        done_title: "Pronto".to_owned(),
        done_text: "Pode fechar".to_owned(),
        failed_title: "Falhou".to_owned(),
        failed_text: "Tente de novo".to_owned(),
    };
    McpSignInRequest { address: address.to_owned(), app: None, words }
}

fn parameter(link: &str, name: &str) -> String {
    let link = Url::parse(link).expect("link");
    let found = link.query_pairs().find(|(key, _)| key == name);
    found.map(|(_, value)| value.into_owned()).unwrap_or_default()
}

#[tokio::test]
async fn the_browser_comes_back_and_tokens_stay_in_the_vault() {
    let (origin, log) = service(true).await;
    let address = format!("{origin}/mcp");
    let bench = bench().await;
    let begun = bench.flow.begin(request(&address)).await.expect("begin");
    assert!(begun.link.starts_with(&format!("{origin}/consent?")));
    assert_eq!(parameter(&begun.link, "scope"), "read");
    assert_eq!(parameter(&begun.link, "resource"), address);
    assert_eq!(parameter(&begun.link, "code_challenge_method"), "S256");

    let nonce = parameter(&begun.link, "state");
    let stranger = reqwest::get(format!("{}?code=c&state=other", begun.redirect)).await;
    assert_eq!(stranger.expect("page").status(), 404);
    let page = reqwest::get(format!("{}?code=c1&state={nonce}", begun.redirect)).await;
    assert!(page.expect("page").text().await.expect("text").contains("Pronto"));
    let progress = bench.flow.progress(&address).await.expect("progress");
    assert_eq!(progress.state, McpSignInState::Done);

    assert_eq!(bench.sessions.access_token(&address).await.expect("token").as_deref(), Some("a1"));
    let database = Database::in_dir(bench.dir.path()).open().expect("database");
    let record: String = database
        .query_row("SELECT body FROM records WHERE kind = 'mcp_session'", [], |row| row.get(0))
        .expect("record");
    assert!(!record.contains("a1") && !record.contains("r1"), "{record}");

    // Close to its end the token is renewed.
    *bench.watch.0.lock().expect("watch") += 45 * 60 * 1000;
    assert_eq!(bench.sessions.access_token(&address).await.expect("token").as_deref(), Some("a2"));

    bench.sessions.sign_out(&address).await.expect("sign out");
    assert!(bench.sessions.session(&address).await.expect("session").is_none());
    let left = format!("{:?}", bench.vault.0.lock().expect("vault"));
    assert!(!left.contains("SESSION"), "{left}");
    let revoked = log.lock().expect("log").iter().filter(|row| row.contains("/revoke")).count();
    assert_eq!(revoked, 2);
}

#[tokio::test]
async fn an_address_pasted_from_another_computer_finishes_only_its_own_sign_in() {
    let (origin, _log) = service(true).await;
    let address = format!("{origin}/mcp");
    let bench = bench().await;
    let begun = bench.flow.begin(request(&address)).await.expect("begin");
    let wrong = bench.flow.finish(&address, "http://127.0.0.1/?code=c&state=x").await;
    assert!(matches!(wrong, Err(PortError::Refused { code: "mcp.other_sign_in", .. })));
    let nonce = parameter(&begun.link, "state");
    let landed = format!("{}?error=access_denied&state={nonce}", begun.redirect);
    bench.flow.finish(&address, &landed).await.expect("finish");
    let progress = bench.flow.progress(&address).await.expect("progress");
    assert_eq!(progress.state, McpSignInState::Failed("access_denied".to_owned()));
}

#[tokio::test]
async fn a_service_without_registration_asks_for_an_app_and_cancelling_frees_the_port() {
    let (origin, _log) = service(false).await;
    let bench = bench().await;
    let refused = bench.flow.begin(request(&format!("{origin}/mcp"))).await;
    assert!(matches!(refused, Err(PortError::Refused { code: "mcp.app_required", .. })));

    let (origin, _log) = service(true).await;
    let address = format!("{origin}/mcp");
    let begun = bench.flow.begin(request(&address)).await.expect("begin");
    bench.flow.cancel(&address).await;
    let state = bench.flow.progress(&address).await.expect("progress").state;
    assert_eq!(state, McpSignInState::Cancelled);
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(reqwest::get(begun.redirect).await.is_err());
    bench.flow.begin(request(&address)).await.expect("again");
}
