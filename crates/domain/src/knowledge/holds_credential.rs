//! [`holds_credential`].

/// Beginnings of the keys that services give.
const KEYS: [&str; 15] = [
    "sk-",
    "sk_live_",
    "sk_test_",
    "rk_live_",
    "pk_live_",
    "ghp_",
    "gho_",
    "ghs_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "AKIA",
    "AIza",
    "eyJhbGci",
];
/// What people write before a password.
const NAMES: [&str; 14] = [
    "password",
    "passwd",
    "pwd",
    "senha",
    "contraseña",
    "contrasena",
    "clave",
    "secret",
    "segredo",
    "token",
    "api_key",
    "apikey",
    "chave",
    "key",
];
const SHORTEST_KEY: usize = 12;
const SHORTEST_PASSWORD: usize = 8;

/// Whether a text seems to have a password, a key, or a token. It prefers to be wrong on the safe
/// side only where a value looks like one: “the token expires in 15 minutes” has none.
#[must_use]
pub fn holds_credential(text: &str) -> bool {
    if text.contains("-----BEGIN") && text.contains("PRIVATE KEY") {
        return true;
    }
    let words: Vec<&str> =
        text.split_whitespace().map(bare).filter(|own| !own.is_empty()).collect();
    words.iter().enumerate().any(|(place, word)| {
        is_key(word) || is_in_address(word) || after_name(&words, place).is_some_and(is_password)
    })
}

/// Without the marks around it.
fn bare(word: &str) -> &str {
    word.trim_matches(|own: char| "\"'`“”‘’.,;()[]{}<>".contains(own))
}

fn is_key(word: &str) -> bool {
    // A key may come after its name, as in `KEY=sk-…`.
    let value = word.rsplit(['=', ':']).next().unwrap_or(word);
    KEYS.iter().any(|own| value.starts_with(own) && value.len() >= SHORTEST_KEY)
}

/// `scheme://user:password@host`.
fn is_in_address(word: &str) -> bool {
    let Some((_, rest)) = word.split_once("://") else { return false };
    let host = rest.split('/').next().unwrap_or(rest);
    host.split_once('@')
        .and_then(|(person, _)| person.split_once(':'))
        .is_some_and(|(_, password)| !password.is_empty() && !password.starts_with(['$', '{', '<']))
}

/// The value that comes with a name at this place: `senha: x`, `token=x`, or `password is x`.
fn after_name<'a>(words: &[&'a str], place: usize) -> Option<&'a str> {
    let word = words[place];
    let (name, joined) = word.split_once(['=', ':']).unwrap_or((word, ""));
    let name = name.to_lowercase();
    if !NAMES.iter().any(|own| name == *own || name.ends_with(&format!("_{own}"))) {
        return None;
    }
    if !joined.is_empty() {
        return Some(bare(joined));
    }
    let next = *words.get(place + 1)?;
    let is = ["is", "é", "es", "=", ":"].contains(&next);
    if is { words.get(place + 2).copied() } else { word.ends_with([':', '=']).then_some(next) }
}

/// Words of a sentence have no digits and marks together with letters.
fn is_password(value: &str) -> bool {
    let has = |what: fn(char) -> bool| value.chars().any(what);
    let mixed = has(char::is_alphabetic) && (has(|own| own.is_ascii_digit()) || has(is_mark));
    value.len() >= SHORTEST_PASSWORD && mixed && !value.starts_with(['$', '{', '<', '/'])
}

const fn is_mark(own: char) -> bool {
    matches!(own, '!' | '@' | '#' | '$' | '%' | '&' | '*' | '?' | '^' | '+')
}

#[cfg(test)]
mod tests {
    use super::holds_credential;

    #[test]
    fn it_finds_what_nobody_should_keep() {
        for text in [
            "A chave do gateway é sk_live_51HqLyjWDarjtT1zdp7dc",
            "KEY=sk-ant-REDACTED",
            "senha: Tr0ub4dor&3",
            "The password is hunter2hunter2",
            "DB_PASSWORD=correct-h0rse",
            "use postgres://app:s3cret@db.local/app",
            "-----BEGIN RSA PRIVATE KEY-----",
        ] {
            assert!(holds_credential(text), "{text}");
        }
    }

    #[test]
    fn it_lets_what_only_talks_about_them_pass() {
        for text in [
            "O token expira em 15 minutos",
            "The password is required on the first sign in",
            "A senha: nunca vai para o log",
            "Use the key `project_id` in the map",
            "Commit 59fe23d41c0b7a51f8d2c3e4f5a6b7c8d9e0f1a2 broke it",
            "Set DB_PASSWORD=${DB_PASSWORD} in the compose file",
            "See https://example.com/docs/api?token=<yours>",
            "Para testar o pagamento, use o cartão final 4242",
        ] {
            assert!(!holds_credential(text), "{text}");
        }
    }
}
