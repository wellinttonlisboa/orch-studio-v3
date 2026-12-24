//! [`TriggerCardAutoFixOutput`].

use orch_domain::{AgentRunSnapshot, CardReviewReport};

pub struct TriggerCardAutoFixOutput {
    pub report: CardReviewReport,
    pub run: AgentRunSnapshot,
}
