use serde::Deserialize;
use specta::Type;

/// Lets a command of the repository run on this computer.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct TrustProjectCommandBody {
    /// The whole text that the person saw.
    pub command: String,
}
