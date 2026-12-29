//! What the agent is asked to do in each check.

use domain::SpecCheck;

/// Instructions of a check, after the optional commands of `github/spec-kit`.
#[must_use]
pub const fn check_run_instructions(check: SpecCheck) -> &'static str {
    match check {
        SpecCheck::Checklist => include_str!("instructions/check_checklist.md"),
        SpecCheck::Analyze => include_str!("instructions/check_analyze.md"),
        SpecCheck::Converge => include_str!("instructions/check_converge.md"),
    }
}
