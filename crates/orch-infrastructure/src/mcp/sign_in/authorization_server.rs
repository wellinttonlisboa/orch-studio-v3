//! [`AuthorizationServer`].

use orch_application::shared::ports::PortError;
use reqwest::Url;
use serde_json::{Value, json};

use super::oauth_http::{OAuthHttp, OAuthReply, protected};

/// Service that signs people in to an MCP server.
#[derive(Debug, Clone)]
pub struct AuthorizationServer {
    pub issuer: String,
    pub authorization_endpoint: Url,
    pub token_endpoint: String,
    pub registration_endpoint: Option<String>,
    pub revocation_endpoint: Option<String>,
    /// Only what the MCP server asks for; the full list of the service is not ours to ask.
    pub scopes: Vec<String>,
    /// Ways a client may identify itself.
    pub client_methods: Vec<String>,
}

impl AuthorizationServer {
    /// Follows the server's own description (RFC 9728) to its authorization server (RFC 8414, or
    /// OpenID Connect discovery).
    pub async fn discover(http: &OAuthHttp, address: &str) -> Result<Self, PortError> {
        let url = protected(address)?;
        let (mut issuers, scopes) = described(http, &url).await?;
        if issuers.is_empty() {
            // Servers older than RFC 9728 are their own authorization server.
            issuers.push(url.origin().ascii_serialization());
        }
        for issuer in issuers {
            let Ok(issuer_url) = protected(&issuer) else { continue };
            let mut places = well_known(&issuer_url, "oauth-authorization-server");
            places.extend(well_known(&issuer_url, "openid-configuration"));
            places
                .push(format!("{}/.well-known/openid-configuration", issuer.trim_end_matches('/')));
            for place in places {
                let found = http.read(&place).await.ok().filter(OAuthReply::ok);
                if let Some(server) = found.and_then(|reply| Self::parse(&reply, &issuer, &scopes))
                {
                    return Ok(server);
                }
            }
        }
        Err(PortError::Refused {
            code: "mcp.sign_in_unsupported",
            subject: url.host_str().unwrap_or_default().to_owned(),
        })
    }

    fn parse(reply: &OAuthReply, issuer: &str, scopes: &[String]) -> Option<Self> {
        let token_endpoint = reply.text("token_endpoint")?;
        protected(&token_endpoint).ok()?;
        Some(Self {
            issuer: reply.text("issuer").unwrap_or_else(|| issuer.to_owned()),
            authorization_endpoint: protected(&reply.text("authorization_endpoint")?).ok()?,
            token_endpoint,
            registration_endpoint: reply.text("registration_endpoint"),
            revocation_endpoint: reply.text("revocation_endpoint"),
            scopes: scopes.to_vec(),
            client_methods: texts(&reply.body, "token_endpoint_auth_methods_supported"),
        })
    }
}

/// Authorization servers and scopes the MCP server names.
async fn described(http: &OAuthHttp, url: &Url) -> Result<(Vec<String>, Vec<String>), PortError> {
    let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": { "name": "orch", "version": env!("CARGO_PKG_VERSION") },
    }});
    let challenge = http.send_json(url.as_str(), &hello).await?.challenge;
    let mut places: Vec<_> = parameter(&challenge, "resource_metadata").into_iter().collect();
    places.extend(well_known(url, "oauth-protected-resource"));
    let asked: Vec<_> = parameter(&challenge, "scope")
        .map(|scope| scope.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default();
    for place in places {
        let Ok(reply) = http.read(&place).await else { continue };
        let issuers = texts(&reply.body, "authorization_servers");
        if reply.ok() && !issuers.is_empty() {
            let offered = texts(&reply.body, "scopes_supported");
            return Ok((issuers, if asked.is_empty() { offered } else { asked }));
        }
    }
    Ok((vec![], asked))
}

fn texts(body: &Value, key: &str) -> Vec<String> {
    let list = body.get(key).and_then(Value::as_array).into_iter().flatten();
    list.filter_map(Value::as_str).map(str::to_owned).collect()
}

/// The well-known segment goes before the path; the bare origin is the fallback.
fn well_known(url: &Url, name: &str) -> Vec<String> {
    let origin = url.origin().ascii_serialization();
    let path = url.path().trim_end_matches('/');
    let bare = format!("{origin}/.well-known/{name}");
    if path.is_empty() { vec![bare] } else { vec![format!("{bare}{path}"), bare] }
}

/// One parameter of a `Bearer a="b", c=d` challenge.
fn parameter(challenge: &str, name: &str) -> Option<String> {
    let label = format!("{name}=");
    let start = challenge
        .match_indices(&label)
        .map(|(at, _)| at)
        .find(|at| *at == 0 || matches!(challenge.as_bytes()[at - 1], b' ' | b','))?;
    let value = &challenge[start + label.len()..];
    let value = value
        .strip_prefix('"')
        .map_or_else(|| value.split([',', ' ']).next(), |quoted| quoted.split('"').next())?;
    (!value.is_empty()).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use reqwest::Url;

    use super::{parameter, well_known};

    #[test]
    fn reads_the_challenge() {
        let challenge = r#"Bearer error="x", resource_metadata="https://a.example/m", scope=read"#;
        assert_eq!(
            parameter(challenge, "resource_metadata").as_deref(),
            Some("https://a.example/m")
        );
        assert_eq!(parameter(challenge, "scope").as_deref(), Some("read"));
        assert_eq!(parameter(challenge, "metadata"), None);
    }

    #[test]
    fn looks_under_the_path_and_then_at_the_origin() {
        let url = Url::parse("https://a.example/v2/mcp/").expect("url");
        assert_eq!(
            well_known(&url, "x"),
            ["https://a.example/.well-known/x/v2/mcp", "https://a.example/.well-known/x"]
        );
    }
}
