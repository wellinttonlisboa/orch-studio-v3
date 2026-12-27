//! [`DetectedStack`] workspace stack marker.

/// A technology stack inferred from marker files.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DetectedStack {
    id: String,
    label: String,
    marker_file: String,
}

impl DetectedStack {
    /// Declares a detected stack.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        marker_file: impl Into<String>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), marker_file: marker_file.into() }
    }

    /// Stable slug.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Display label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// File used for detection.
    #[must_use]
    pub fn marker_file(&self) -> &str {
        &self.marker_file
    }
}
