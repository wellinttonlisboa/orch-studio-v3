//! Shared detection dependencies for agent adapters.

use std::sync::Arc;

use orch_application::shared::ports::Clock;

use super::capability_probe_cache::CapabilityProbeCache;
use super::search_path::SearchPathResolver;

/// Dependencies injected into adapter detection probes.
#[derive(Clone)]
pub struct DetectionServices {
    /// Hydrated PATH resolver.
    pub search_path: Arc<SearchPathResolver>,
    /// Capability probe cache.
    pub capability_cache: Arc<CapabilityProbeCache>,
    /// Clock for probe timestamps.
    pub clock: Arc<dyn Clock>,
}
