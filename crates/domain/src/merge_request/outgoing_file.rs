//! [`OutgoingFile`].

use crate::project_files::may_have_secret;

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
        self.kind != OutgoingFileKind::Deleted && may_have_secret(&self.path)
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
