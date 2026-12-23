use orch_domain::GateEvaluation;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GuardrailCheckDto {
    pub id: String,
    pub verdict: String,
    pub message_code: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GateEvaluationDto {
    pub gate: String,
    pub card_id: String,
    pub checks: Vec<GuardrailCheckDto>,
    pub allowed: bool,
    pub overall_verdict: String,
}

impl From<GateEvaluation> for GateEvaluationDto {
    fn from(value: GateEvaluation) -> Self {
        Self {
            gate: value.gate().as_str().to_owned(),
            card_id: value.card_id().as_str().to_owned(),
            checks: value
                .checks()
                .iter()
                .map(|c| GuardrailCheckDto {
                    id: c.id().as_str().to_owned(),
                    verdict: c.verdict().as_str().to_owned(),
                    message_code: c.message_code().to_owned(),
                    detail: c.detail().map(str::to_owned),
                })
                .collect(),
            allowed: value.allowed(),
            overall_verdict: value.overall_verdict().as_str().to_owned(),
        }
    }
}
