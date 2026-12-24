//! [`ArchitecturalLayer`] — hexagonal layer classification for diffs.

/// Architectural layer used to group review diffs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArchitecturalLayer {
    /// Pure domain rules and entities.
    Domain,
    /// Application use cases and ports.
    Application,
    /// Infrastructure adapters and I/O.
    Infrastructure,
    /// UI and presentation layer.
    Presentation,
    /// Unclassified paths.
    Other,
}

impl ArchitecturalLayer {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Domain => "domain",
            Self::Application => "application",
            Self::Infrastructure => "infrastructure",
            Self::Presentation => "presentation",
            Self::Other => "other",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "domain" => Some(Self::Domain),
            "application" => Some(Self::Application),
            "infrastructure" => Some(Self::Infrastructure),
            "presentation" => Some(Self::Presentation),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    /// All layers in UI sort order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[Self::Domain, Self::Application, Self::Infrastructure, Self::Presentation, Self::Other]
    }

    /// Heuristic path classifier for Orch Studio layouts.
    #[must_use]
    pub fn classify_path(path: &str) -> Self {
        let normalized = path.replace('\\', "/");
        if normalized.contains("orch-domain") || normalized.contains("/domain/") {
            return Self::Domain;
        }
        if normalized.contains("orch-application") || normalized.contains("/application/") {
            return Self::Application;
        }
        if normalized.contains("orch-infrastructure") || normalized.contains("/infrastructure/") {
            return Self::Infrastructure;
        }
        if normalized.contains("/presentation/")
            || normalized.contains("apps/desktop/src/presentation")
        {
            return Self::Presentation;
        }
        Self::Other
    }
}
