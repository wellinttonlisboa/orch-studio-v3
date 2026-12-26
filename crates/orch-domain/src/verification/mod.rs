//! Bounded verification gates and dev/QA loop domain model.

mod error;
mod gate_attempt;
mod gate_outcome;
mod stop_limits;
mod verification_gate;
mod verification_gate_create_params;
mod verification_gate_id;
mod verification_loop;
mod verification_run;
mod verification_run_create_params;
mod verification_run_id;

pub use error::VerificationError;
pub use gate_attempt::GateAttempt;
pub use gate_outcome::GateOutcome;
pub use stop_limits::StopLimits;
pub use verification_gate::VerificationGate;
pub use verification_gate_create_params::VerificationGateCreateParams;
pub use verification_gate_id::VerificationGateId;
pub use verification_loop::{no_progress_detected, resolve_loop_outcome};
pub use verification_run::VerificationRun;
pub use verification_run_create_params::VerificationRunCreateParams;
pub use verification_run_id::VerificationRunId;
