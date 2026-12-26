//! [`BrowserMcpSignIn`].

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use orch_application::mcp::ports::{McpSignInFlow, McpSignInRequest, McpSignInWords};
use orch_application::shared::ports::PortError;
use orch_domain::{McpSignInProgress, McpSignInState};
use reqwest::Url;
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use super::authorization_server::AuthorizationServer;
use super::client_identity::ClientIdentity;
use super::client_registry::ClientRegistry;
use super::oauth_http::OAuthHttp;
use super::oauth_sessions::OAuthMcpSessions;
use super::return_address::{ReturnAddress, query, reply};
use super::return_page::answer;

/// How long the person has to finish in the browser.
const PATIENCE: Duration = Duration::from_mins(10);

/// How long a connection to the return address may take to say what it wants.
const REQUEST_LIMIT: Duration = Duration::from_secs(5);

/// Signs people in through their own browser.
pub struct BrowserMcpSignIn {
    desk: Arc<Desk>,
}

/// Shared with the task that waits for the browser.
struct Desk {
    http: Arc<OAuthHttp>,
    sessions: Arc<OAuthMcpSessions>,
    clients: ClientRegistry,
    home: ReturnAddress,
    waiting: Mutex<Waiting>,
}

#[derive(Default)]
struct Waiting {
    attempts: HashMap<String, Attempt>,
    listener: Option<JoinHandle<()>>,
}

impl Waiting {
    fn is_over(&self) -> bool {
        !self.attempts.values().any(|attempt| attempt.progress.state == McpSignInState::Waiting)
    }

    /// Stops listening once nobody is expected.
    fn close_if_over(&mut self) {
        if self.is_over()
            && let Some(listener) = self.listener.take()
        {
            listener.abort();
        }
    }
}

#[derive(Clone)]
struct Attempt {
    progress: McpSignInProgress,
    /// Ties the answer of the browser to this attempt.
    nonce: String,
    verifier: String,
    server: AuthorizationServer,
    client: ClientIdentity,
    words: McpSignInWords,
    since: Instant,
}

impl BrowserMcpSignIn {
    /// Creates the adapter; the sessions it opens go to `sessions`.
    #[must_use]
    pub fn new(sessions: Arc<OAuthMcpSessions>) -> Self {
        Self::returning_to(sessions, ReturnAddress::from_environment())
    }

    pub(super) fn returning_to(sessions: Arc<OAuthMcpSessions>, home: ReturnAddress) -> Self {
        let http = sessions.http();
        let clients = ClientRegistry::new(Arc::clone(&http), sessions.store());
        let waiting = Mutex::default();
        Self { desk: Arc::new(Desk { http, sessions, clients, home, waiting }) }
    }
}

#[async_trait]
impl McpSignInFlow for BrowserMcpSignIn {
    async fn begin(&self, request: McpSignInRequest) -> Result<McpSignInProgress, PortError> {
        let desk = &self.desk;
        let redirect = desk.home.url();
        let address = request.address;
        let server = AuthorizationServer::discover(&desk.http, &address).await?;
        let client = desk.clients.identity(&address, &server, &redirect, request.app).await?;
        let (nonce, verifier) = (random_text(), random_text());
        let link = consent_page(&server, &client, &redirect, &address, &nonce, &verifier);
        let progress =
            McpSignInProgress { state: McpSignInState::Waiting, link: link.to_string(), redirect };
        let attempt = Attempt {
            progress: progress.clone(),
            nonce,
            verifier,
            server,
            client,
            words: request.words,
            since: Instant::now(),
        };
        let mut waiting = desk.waiting.lock().await;
        if waiting.listener.as_ref().is_none_or(JoinHandle::is_finished) {
            let listener = desk.home.listen().await?;
            waiting.listener = Some(tokio::spawn(receive(Arc::clone(desk), listener)));
        }
        waiting.attempts.insert(address, attempt);
        drop(waiting);
        Ok(progress)
    }

    async fn progress(&self, address: &str) -> Option<McpSignInProgress> {
        let mut waiting = self.desk.waiting.lock().await;
        let attempt = waiting.attempts.get_mut(address)?;
        if attempt.progress.state == McpSignInState::Waiting && attempt.since.elapsed() > PATIENCE {
            attempt.progress.state = McpSignInState::Failed(String::new());
        }
        let progress = attempt.progress.clone();
        waiting.close_if_over();
        drop(waiting);
        Some(progress)
    }

    async fn finish(&self, address: &str, landed_on: &str) -> Result<(), PortError> {
        let other =
            || PortError::Refused { code: "mcp.other_sign_in", subject: address.to_owned() };
        let landing = Url::parse(landed_on.trim()).map_err(|_| other())?;
        let nonce = {
            let waiting = self.desk.waiting.lock().await;
            waiting.attempts.get(address).map(|attempt| attempt.nonce.clone())
        };
        let landing = Landing::read(landing.query().unwrap_or_default());
        if nonce.is_none() || landing.nonce != nonce {
            return Err(other());
        }
        self.desk.land(landing).await;
        self.desk.waiting.lock().await.close_if_over();
        Ok(())
    }

    async fn cancel(&self, address: &str) {
        let mut waiting = self.desk.waiting.lock().await;
        if let Some(attempt) = waiting.attempts.get_mut(address)
            && attempt.progress.state == McpSignInState::Waiting
        {
            attempt.progress.state = McpSignInState::Cancelled;
        }
        waiting.close_if_over();
    }
}

/// What the browser brings back.
#[derive(Default)]
struct Landing {
    nonce: Option<String>,
    code: Option<String>,
    complaint: Option<String>,
}

impl Landing {
    fn read(query: &str) -> Self {
        let mut landing = Self::default();
        // Only the parser of the query is needed; the host is a placeholder.
        let parsed = Url::parse(&format!("http://localhost/?{query}")).ok();
        for (key, value) in parsed.iter().flat_map(|url| url.query_pairs()) {
            let value = Some(value.into_owned());
            match key.as_ref() {
                "state" => landing.nonce = value,
                "code" => landing.code = value,
                "error_description" => landing.complaint = value,
                "error" if landing.complaint.is_none() => landing.complaint = value,
                _ => {}
            }
        }
        landing
    }
}

impl Desk {
    /// Finishes the attempt the landing belongs to. Returns its words and whether it worked;
    /// `None` when nobody waits for this landing.
    async fn land(&self, landing: Landing) -> Option<(McpSignInWords, Result<(), String>)> {
        let nonce = landing.nonce?;
        let (address, attempt) = {
            let mut waiting = self.waiting.lock().await;
            let (address, attempt) = waiting.attempts.iter_mut().find(|(_, attempt)| {
                attempt.nonce == nonce && attempt.progress.state == McpSignInState::Waiting
            })?;
            attempt.progress.state = McpSignInState::Checking;
            let found = (address.clone(), attempt.clone());
            drop(waiting);
            found
        };
        let result = match (landing.code, landing.complaint) {
            (Some(code), None) => self.exchange(&address, &attempt, code).await,
            (_, complaint) => Err(complaint.unwrap_or_default()),
        };
        let mut waiting = self.waiting.lock().await;
        // A new attempt may have taken the place of this one meanwhile.
        if let Some(current) = waiting.attempts.get_mut(&address)
            && current.nonce == nonce
        {
            current.progress.state = match &result {
                Ok(()) => McpSignInState::Done,
                Err(complaint) => McpSignInState::Failed(complaint.clone()),
            };
        }
        drop(waiting);
        Some((attempt.words, result))
    }

    async fn exchange(&self, address: &str, attempt: &Attempt, code: String) -> Result<(), String> {
        let mut form = BTreeMap::from([
            ("grant_type", "authorization_code".to_owned()),
            ("code", code),
            ("code_verifier", attempt.verifier.clone()),
            ("redirect_uri", attempt.progress.redirect.clone()),
            ("resource", address.to_owned()),
        ]);
        let basic = attempt.client.identify(&mut form);
        let reply = self
            .http
            .send_form(&attempt.server.token_endpoint, basic, &form)
            .await
            .map_err(|error| error.to_string())?;
        if !reply.ok() || reply.text("access_token").is_none() {
            if reply.text("error").as_deref() == Some("invalid_client") {
                let redirect = &attempt.progress.redirect;
                let _ = self.clients.forget(address, &attempt.server, redirect).await;
            }
            return Err(reply.complaint());
        }
        self.sessions
            .open(address, &attempt.server, attempt.client.clone(), &reply)
            .await
            .map_err(|error| error.to_string())
    }
}

/// Answers the return address until nobody is expected any more.
async fn receive(desk: Arc<Desk>, listener: TcpListener) {
    let closing = Instant::now() + PATIENCE * 2;
    while let Ok(Ok((mut stream, _))) =
        timeout(closing.saturating_duration_since(Instant::now()), listener.accept()).await
    {
        // A connection that says nothing must not hold the others back.
        let Ok(Some(query)) = timeout(REQUEST_LIMIT, query(&mut stream)).await else {
            continue;
        };
        match desk.land(Landing::read(&query)).await {
            Some((words, Ok(()))) => {
                reply(&mut stream, &answer("200 OK", &words.done_title, &words.done_text)).await;
            }
            Some((words, Err(_))) => {
                let page = answer("400 Bad Request", &words.failed_title, &words.failed_text);
                reply(&mut stream, &page).await;
            }
            None => reply(&mut stream, &answer("404 Not Found", "404", "")).await,
        }
        let mut waiting = desk.waiting.lock().await;
        if waiting.is_over() {
            waiting.listener = None;
            drop(waiting);
            return;
        }
    }
}

fn consent_page(
    server: &AuthorizationServer,
    client: &ClientIdentity,
    redirect: &str,
    address: &str,
    nonce: &str,
    verifier: &str,
) -> Url {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier));
    let mut link = server.authorization_endpoint.clone();
    let mut pairs = link.query_pairs_mut();
    pairs
        .append_pair("response_type", "code")
        .append_pair("client_id", &client.id)
        .append_pair("redirect_uri", redirect)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", nonce)
        .append_pair("resource", address);
    if !server.scopes.is_empty() {
        pairs.append_pair("scope", &server.scopes.join(" "));
    }
    drop(pairs);
    link
}

fn random_text() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>())
}
