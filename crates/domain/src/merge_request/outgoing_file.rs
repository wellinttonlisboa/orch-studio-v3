//! [`OutgoingFile`].

/// What happened to a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutgoingFileKind {
    /// It is new.
    Added,
    /// It has other lines.
    Modified,
    /// It is gone.
    Deleted,
}

/// A file with changes that are in no commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingFile {
    /// Its path, from the top of the repository.
    pub path: String,
    /// What happened to it.
    pub kind: OutgoingFileKind,
    /// Lines added.
    pub added: u32,
    /// Lines removed.
    pub removed: u32,
}

/// Names that usually have a credential inside.
const NAMES: [&str; 11] = [
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".pgpass",
    ".htpasswd",
    "credentials",
    "credentials.json",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "id_rsa",
];
const ENDINGS: [&str; 8] = [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore", ".tfvars", ".ppk"];
/// An example is made to be shared.
const EXAMPLES: [&str; 5] = [".example", ".sample", ".template", ".dist", ".defaults"];

impl OutgoingFileKind {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Modified => "modified",
            Self::Deleted => "deleted",
        }
    }
}

impl OutgoingFile {
    /// Whether the name says that a credential may be inside. The content is not read.
    #[must_use]
    pub fn may_have_secret(&self) -> bool {
        let name = self.path.rsplit('/').next().unwrap_or(&self.path).to_ascii_lowercase();
        let ends = |all: &[&str]| all.iter().any(|own| name.ends_with(own));
        if self.kind == OutgoingFileKind::Deleted || ends(&EXAMPLES) {
            return false;
        }
        let stem = name.split('.').next().unwrap_or_default();
        name == ".env"
            || name.starts_with(".env.")
            || ends(&[".env"])
            || NAMES.contains(&name.as_str())
            || ends(&ENDINGS)
            || ["secret", "secrets", "service-account"].contains(&stem)
                && ends(&[".json", ".yml", ".yaml", ".toml"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, kind: OutgoingFileKind) -> OutgoingFile {
        OutgoingFile { path: path.to_owned(), kind, added: 1, removed: 0 }
    }

    #[test]
    fn the_name_tells_what_may_have_a_credential() {
        let may = |path| file(path, OutgoingFileKind::Added).may_have_secret();
        for path in [".env", "web/.env.local", "prod.env", "a/ID_RSA", "x.pem", "secrets.yml"] {
            assert!(may(path), "{path}");
        }
        for path in [".env.example", "env.ts", "src/secrets.rs", "keyboard.ts", "id_rsa.pub"] {
            assert!(!may(path), "{path}");
        }
        assert!(!file(".env", OutgoingFileKind::Deleted).may_have_secret());
    }
}
