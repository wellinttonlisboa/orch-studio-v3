//! [`LatestVersionSource`].

/// Who is asked for the newest version of a CLI.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LatestVersionSource {
    /// The public list of Homebrew.
    Homebrew {
        /// Whether it is a cask, and not a formula.
        cask: bool,
        /// Name of the cask or of the formula.
        name: String,
    },
    /// The registry of npm, by the name of the package.
    Npm(&'static str),
    /// A page with only the version.
    Page(&'static str),
    /// The CLI itself, that answers in JSON.
    Program {
        /// Arguments of the question.
        args: &'static [&'static str],
        /// Field of the answer with the version.
        field: &'static str,
    },
}
