//! Finds credentials written in the open.

use super::mcp_transport::McpTransport;
use crate::vault::embedded_secret_ref;

/// Words in the name of a variable or header that holds a credential.
const SECRET_WORDS: &[&str] = &[
    "auth",
    "cookie",
    "credential",
    "key",
    "passwd",
    "password",
    "pwd",
    "secret",
    "session",
    "token",
];

/// Shortest run of letters and digits taken for a generated key.
const OPAQUE_LENGTH: usize = 32;

/// Name of the first entry whose value looks like a credential instead of a vault reference.
/// Server files are shared through the repository, so credentials may only be referenced there.
#[must_use]
pub fn plain_secret_entry(transport: &McpTransport) -> Option<String> {
    let named = transport.credentials().find_map(|(name, value)| {
        let secret = embedded_secret_ref(value).is_none()
            && !value.is_empty()
            && (names_a_secret(name) || looks_secret(value));
        secret.then(|| name.to_owned())
    });
    named.or_else(|| match transport {
        McpTransport::Stdio { args, .. } => args.iter().find(|arg| looks_secret(arg)).map(|arg| {
            // The value itself must not reach a message.
            arg.split_once('=').map_or("args", |(name, _)| name).to_owned()
        }),
        McpTransport::Http { url, .. } => looks_secret(url).then(|| "url".to_owned()),
    })
}

/// Whether a variable or header with this name holds a credential.
#[must_use]
pub fn names_a_secret(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    SECRET_WORDS.iter().any(|word| name.contains(word))
}

fn looks_secret(value: &str) -> bool {
    let value = value.split_once('=').map_or(value, |(_, value)| value).trim();
    let scheme = value.split_once(' ').map(|(scheme, _)| scheme.to_ascii_lowercase());
    let opaque = value.len() >= OPAQUE_LENGTH
        && value.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
        && value.chars().any(|ch| ch.is_ascii_digit())
        && value.chars().any(|ch| ch.is_ascii_alphabetic());
    opaque || matches!(scheme.as_deref(), Some("bearer" | "basic")) || has_password(value)
}

/// `scheme://user:password@host`.
fn has_password(value: &str) -> bool {
    value
        .split_once("://")
        .and_then(|(_, rest)| rest.split(['/', '?']).next())
        .and_then(|authority| authority.rsplit_once('@'))
        .is_some_and(|(user, _)| user.contains(':'))
}

#[cfg(test)]
mod tests {
    use super::plain_secret_entry;
    use crate::McpTransport;

    fn stdio(args: &[&str], env: &[&str]) -> McpTransport {
        let own = |list: &[&str]| list.iter().map(|text| (*text).to_owned()).collect();
        McpTransport::Stdio { command: "npx".into(), args: own(args), env: own(env) }
    }

    #[test]
    fn credentials_in_the_open_are_named_without_their_value() {
        let password = "postgres://me:hunter2@db/app";
        for (transport, name) in [
            (stdio(&[], &["API_KEY=abc"]), "API_KEY"),
            (stdio(&[], &[&format!("DB={password}")]), "DB"),
            (stdio(&[password], &[]), "args"),
            (stdio(&["--id=0123456789abcdef0123456789abcdef"], &[]), "--id"),
            (
                McpTransport::Http {
                    url: "https://x.example".into(),
                    headers: vec!["X-Who: Bearer abc".into()],
                },
                "X-Who",
            ),
        ] {
            assert_eq!(plain_secret_entry(&transport).as_deref(), Some(name));
        }
    }

    #[test]
    fn references_and_plain_settings_pass() {
        let env = ["API_KEY=vault:global/API_KEY", "REGION=eu-west-1", "TOKEN="];
        assert!(
            plain_secret_entry(&stdio(&["-y", "@scope/a-very-long-package-name-here"], &env))
                .is_none()
        );
    }
}
