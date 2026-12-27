//! [`AgentUsage`].

/// Tokens and cost of a run. What a CLI does not tell stays unknown and is never shown as zero.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AgentUsage {
    /// Input tokens that did not come from the cache.
    pub input_tokens: Option<u64>,
    /// Input tokens read from the cache.
    pub cached_input_tokens: Option<u64>,
    /// Output tokens, reasoning included.
    pub output_tokens: Option<u64>,
    /// Output tokens spent thinking.
    pub reasoning_tokens: Option<u64>,
    /// Cost in US dollars, as estimated by the CLI.
    pub cost_usd: Option<f64>,
    /// Whether these are the numbers of the whole run.
    pub is_final: bool,
}

/// How much of the usage is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageCoverage {
    /// Tokens and cost of the whole run.
    Complete,
    /// Something is missing, or the run ended before telling it all.
    Partial,
    /// The CLI tells nothing.
    Unavailable,
}

impl UsageCoverage {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Partial => "partial",
            Self::Unavailable => "unavailable",
        }
    }
}

impl AgentUsage {
    /// How much is known.
    #[must_use]
    pub const fn coverage(&self) -> UsageCoverage {
        match (self.input_tokens, self.output_tokens, self.cost_usd) {
            (None, None, None) => UsageCoverage::Unavailable,
            (Some(_), Some(_), Some(_)) if self.is_final => UsageCoverage::Complete,
            _ => UsageCoverage::Partial,
        }
    }

    /// Adds the usage of one more step. A number is known when any step tells it.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        fn sum(left: Option<u64>, right: Option<u64>) -> Option<u64> {
            left.map_or(right, |left| Some(left.saturating_add(right.unwrap_or(0))))
        }
        Self {
            input_tokens: sum(self.input_tokens, other.input_tokens),
            cached_input_tokens: sum(self.cached_input_tokens, other.cached_input_tokens),
            output_tokens: sum(self.output_tokens, other.output_tokens),
            reasoning_tokens: sum(self.reasoning_tokens, other.reasoning_tokens),
            cost_usd: self
                .cost_usd
                .map_or(other.cost_usd, |left| Some(left + other.cost_usd.unwrap_or(0.0))),
            is_final: other.is_final,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AgentUsage, UsageCoverage};

    #[test]
    fn a_missing_number_never_counts_as_zero() {
        assert_eq!(AgentUsage::default().coverage(), UsageCoverage::Unavailable);
        let tokens = AgentUsage {
            input_tokens: Some(3),
            output_tokens: Some(1),
            is_final: true,
            ..AgentUsage::default()
        };
        assert_eq!(tokens.coverage(), UsageCoverage::Partial);
        let priced = AgentUsage { cost_usd: Some(0.1), ..tokens };
        assert_eq!(priced.coverage(), UsageCoverage::Complete);
        assert_eq!(AgentUsage { is_final: false, ..priced }.coverage(), UsageCoverage::Partial);
    }

    #[test]
    fn steps_add_up_and_keep_unknown_what_no_step_tells() {
        let step = AgentUsage { input_tokens: Some(2), ..AgentUsage::default() };
        let total = AgentUsage::default().plus(step).plus(step);
        assert_eq!((total.input_tokens, total.output_tokens), (Some(4), None));
    }
}
