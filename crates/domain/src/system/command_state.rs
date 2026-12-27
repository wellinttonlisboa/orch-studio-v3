//! [`CommandState`].

/// How the command of Code Studio stands in the terminal of the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandState {
    /// This system has no way to install it yet.
    Unsupported,
    /// Nobody installed it.
    NotInstalled,
    /// The terminal finds another program by this name.
    NameTaken,
    /// It is installed where the terminal does not look.
    OffPath,
    /// The terminal finds it.
    Ready,
}

impl CommandState {
    /// Reads the state from what the terminal finds.
    #[must_use]
    pub const fn of(installed: bool, name_taken: bool, on_path: bool) -> Self {
        match (installed, name_taken, on_path) {
            (_, true, _) => Self::NameTaken,
            (false, false, _) => Self::NotInstalled,
            (true, false, false) => Self::OffPath,
            (true, false, true) => Self::Ready,
        }
    }

    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::NotInstalled => "not_installed",
            Self::NameTaken => "name_taken",
            Self::OffPath => "off_path",
            Self::Ready => "ready",
        }
    }
}
