//! [`ApprovedHumanGates`] — human gate sign-offs recorded on a card.

use super::human_gate::HumanGate;

/// Gate approvals accumulated over a card's journey.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApprovedHumanGates {
    gates: Vec<HumanGate>,
}

impl ApprovedHumanGates {
    /// Empty approvals.
    #[must_use]
    pub const fn new() -> Self {
        Self { gates: Vec::new() }
    }

    /// Records a gate approval idempotently.
    pub fn approve(&mut self, gate: HumanGate) {
        if !self.gates.contains(&gate) {
            self.gates.push(gate);
        }
    }

    /// Whether `gate` was approved.
    #[must_use]
    pub fn is_approved(&self, gate: HumanGate) -> bool {
        self.gates.contains(&gate)
    }

    /// Approved gates in canonical pipeline order.
    #[must_use]
    pub fn ordered(&self) -> Vec<HumanGate> {
        HumanGate::all_ordered().iter().copied().filter(|gate| self.is_approved(*gate)).collect()
    }

    /// Rehydrates from stored gate tokens (invalid tokens are skipped).
    #[must_use]
    pub fn from_tokens(tokens: &[String]) -> Self {
        let mut gates = Self::new();
        for raw in tokens {
            if let Some(gate) = gate_from_token(raw) {
                gates.approve(gate);
            }
        }
        gates
    }

    /// Stable API tokens for persistence.
    #[must_use]
    pub fn tokens(&self) -> Vec<&'static str> {
        self.ordered().into_iter().map(HumanGate::as_str).collect()
    }
}

fn gate_from_token(raw: &str) -> Option<HumanGate> {
    match raw {
        "spec" => Some(HumanGate::Spec),
        "plan" => Some(HumanGate::Plan),
        "prompts" => Some(HumanGate::Prompts),
        "verdict" => Some(HumanGate::Verdict),
        "homolog_deploy_validate" => Some(HumanGate::HomologDeployValidate),
        "production_deploy" => Some(HumanGate::ProductionDeploy),
        _ => None,
    }
}
