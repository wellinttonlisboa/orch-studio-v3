//! [`OverlayMode`] for additional workspace roots.

/// How an additional root overlays the primary tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlayMode {
    /// Read-only reference root.
    ReadOnlyMount,
    /// Writable overlay (merged view).
    WritableOverlay,
}

impl OverlayMode {
    #[must_use]
    /// `as_str` accessor.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnlyMount => "read_only_mount",
            Self::WritableOverlay => "writable_overlay",
        }
    }

    /// `from_str_token` accessor.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "read_only_mount" | "read_only" => Some(Self::ReadOnlyMount),
            "writable_overlay" | "overlay" => Some(Self::WritableOverlay),
            _ => None,
        }
    }
}
