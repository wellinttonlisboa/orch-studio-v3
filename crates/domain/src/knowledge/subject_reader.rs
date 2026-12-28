//! [`SubjectReader`] and [`Spread`].

use super::KnowledgeError;

/// Who turns a text into numbers that tell its subject, so that a search finds the same subject in
/// other words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SubjectReader {
    /// Nobody: only the same words are found.
    #[default]
    Nobody,
    /// A CLI of the person, that tells other words for the same subject. It is asked once about
    /// each text, and a search goes on with words.
    Cli,
    /// A model on this computer. No text leaves it.
    Computer,
    /// A service, with a key of the person.
    OpenAi,
    /// A service, with a key of the person.
    Voyage,
}

/// How near the pieces of a project are to a text, all together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    /// How many there are.
    pub count: usize,
    /// In the middle.
    pub mean: f32,
    /// How far they are from the middle.
    pub deviation: f32,
}

/// Fewer than these say nothing about what is usual in a project.
const ENOUGH: usize = 12;

impl SubjectReader {
    /// Every choice.
    pub const ALL: [Self; 5] =
        [Self::Nobody, Self::Cli, Self::Computer, Self::OpenAi, Self::Voyage];

    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nobody => "nobody",
            Self::Cli => "cli",
            Self::Computer => "computer",
            Self::OpenAi => "openai",
            Self::Voyage => "voyage",
        }
    }

    /// Reads a token.
    pub fn parse(raw: &str) -> Result<Self, KnowledgeError> {
        Self::ALL
            .into_iter()
            .find(|own| own.as_str() == raw)
            .ok_or_else(|| KnowledgeError::Unknown(raw.to_owned()))
    }

    /// Name of its key in the vault, for the ones that are a service.
    #[must_use]
    pub const fn key_name(self) -> Option<&'static str> {
        match self {
            Self::Nobody | Self::Cli | Self::Computer => None,
            Self::OpenAi => Some("OPENAI_API_KEY"),
            Self::Voyage => Some("VOYAGE_API_KEY"),
        }
    }

    /// Name of the service.
    #[must_use]
    pub const fn service(self) -> &'static str {
        match self {
            Self::Nobody | Self::Cli | Self::Computer => "",
            Self::OpenAi => "OpenAI",
            Self::Voyage => "Voyage",
        }
    }

    /// Whether it turns a text into numbers. The others only know words.
    #[must_use]
    pub const fn compares(self) -> bool {
        matches!(self, Self::Computer | Self::OpenAi | Self::Voyage)
    }

    /// Lowest nearness that may be the same subject, and the one that is it for sure. Each model
    /// has numbers of its own: the one of this computer gives 0.7 to things that have nothing in
    /// common.
    const fn limits(self) -> (f32, f32) {
        match self {
            Self::Nobody | Self::Cli => (1.0, 1.0),
            Self::Computer => (0.80, 0.86),
            Self::OpenAi => (0.30, 0.45),
            Self::Voyage => (0.35, 0.50),
        }
    }

    /// Whether a piece is about the same subject: it is very near or, in a project with enough
    /// pieces, it stands out from the others by `deviations`.
    #[must_use]
    pub fn is_same(self, nearness: f32, among: Spread, deviations: f32) -> bool {
        let (lowest, sure) = self.limits();
        if nearness < lowest || !self.compares() {
            return false;
        }
        let stands_out =
            among.count >= ENOUGH && nearness >= deviations.mul_add(among.deviation, among.mean);
        stands_out || nearness >= sure
    }
}

#[cfg(test)]
mod tests {
    use super::{Spread, SubjectReader};

    #[test]
    fn what_is_usual_in_a_project_is_not_the_same_subject() {
        let among = Spread { count: 50, mean: 0.79, deviation: 0.015 };
        let reader = SubjectReader::Computer;
        assert!(reader.is_same(0.83, among, 2.0));
        assert!(!reader.is_same(0.81, among, 2.0));
        assert!(!reader.is_same(0.83, Spread { count: 3, ..among }, 2.0), "too few to tell");
        assert!(reader.is_same(0.87, Spread { count: 3, ..among }, 2.0));
        assert!(!SubjectReader::Nobody.is_same(1.0, among, 0.0));
    }

    #[test]
    fn every_token_reads_back() {
        for own in SubjectReader::ALL {
            assert_eq!(SubjectReader::parse(own.as_str()), Ok(own));
        }
    }
}
