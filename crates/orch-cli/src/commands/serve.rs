//! Start the HTTP API (driving adapter).

use std::io::Read;
use std::net::SocketAddr;
use std::sync::Arc;

use orch_bootstrap::{OrchRuntime, build_runtime};
use orch_domain::{ApiSessionToken, TrustedOrigin};
use orch_server::serve;

/// Longest token line read from standard input.
const TOKEN_LINE_LIMIT: u64 = 4_096;

/// Build the runtime and listen on `bind`.
pub async fn run(
    bind: SocketAddr,
    trusted_origins: Vec<TrustedOrigin>,
    token_stdin: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let given = token_stdin.then(read_session_token).transpose()?;
    let runtime = Arc::new(build_runtime().await?);
    let session_token = match given {
        Some(token) => token,
        None => issue_session_token(&runtime, bind)?,
    };
    serve(bind, runtime, trusted_origins, &session_token).await
}

/// Standard input keeps the token out of the process list and of child processes.
fn read_session_token() -> Result<ApiSessionToken, Box<dyn std::error::Error + Send + Sync>> {
    let mut line = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(std::io::stdin().lock().take(TOKEN_LINE_LIMIT)),
        &mut line,
    )?;
    Ok(ApiSessionToken::parse(&line)?)
}

/// Prints the generated credential as JSON for whoever started the server by hand.
fn issue_session_token(
    runtime: &OrchRuntime,
    bind: SocketAddr,
) -> Result<ApiSessionToken, Box<dyn std::error::Error + Send + Sync>> {
    let token = ApiSessionToken::parse(&runtime.device_entropy().bearer_token())?;
    let access = serde_json::json!({
        "api_base_url": format!("http://{bind}"),
        "api_token": token.expose(),
    });
    println!("{access}");
    Ok(token)
}
