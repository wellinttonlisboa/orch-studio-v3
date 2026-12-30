//! [`CacheUsage`].

/// Size of the local registry clone cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheUsage {
    registry_count: u32,
    bytes: u64,
}

impl CacheUsage {
    /// Creates a cache usage report.
    #[must_use]
    pub const fn new(registry_count: u32, bytes: u64) -> Self {
        Self { registry_count, bytes }
    }

    /// How many clones are kept.
    #[must_use]
    pub const fn registry_count(self) -> u32 {
        self.registry_count
    }

    /// Bytes on disk.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.bytes
    }
}
