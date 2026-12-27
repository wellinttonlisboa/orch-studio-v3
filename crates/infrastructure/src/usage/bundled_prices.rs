//! [`BundledPrices`].

use std::collections::HashMap;

use application::shared::ports::PortError;
use application::usage::ports::ModelPrices;
use domain::ModelPrice;
use serde::Deserialize;

/// Input, output, cache read, cache write, and cache write for an hour, in US dollars for a million
/// tokens. The cache is not always told.
type Row = (f64, f64, Option<f64>, Option<f64>, Option<f64>);

#[derive(Deserialize)]
struct File {
    taken: String,
    models: HashMap<String, Row>,
}

/// Prices that come with the app. Nothing is downloaded.
pub struct BundledPrices {
    file: File,
}

impl BundledPrices {
    /// Reads the file that comes with the app.
    pub fn new() -> Result<Self, PortError> {
        serde_json::from_str(include_str!("prices.json"))
            .map(|file| Self { file })
            .map_err(|e| PortError::Repository(format!("prices: {e}")))
    }
}

impl ModelPrices for BundledPrices {
    fn price_of(&self, model: &str) -> Option<ModelPrice> {
        // `anthropic/claude-x[1m]` is `claude-x`.
        let name = model.rsplit('/').next().unwrap_or(model);
        let name = name.split('[').next().unwrap_or(name).trim();
        let row = self.file.models.get(name).or_else(|| self.file.models.get(undated(name)?))?;
        let (input, output, cached, written, written_long) = *row;
        let written = written.unwrap_or(input);
        Some(ModelPrice {
            input,
            output,
            cached: cached.unwrap_or(input),
            written,
            written_long: written_long.unwrap_or(written),
        })
    }

    fn taken_on(&self) -> &str {
        &self.file.taken
    }
}

/// The name without the date of its version, as `-20260131` or `-2026-01-31`.
fn undated(name: &str) -> Option<&str> {
    let end = name.trim_end_matches(|own: char| own.is_ascii_digit() || own == '-');
    let digits = name[end.len()..].chars().filter(char::is_ascii_digit).count();
    // A name may end in the number of its version, as `claude-opus-5-6-20260131` does without it.
    let date = name.rsplit_once('-').filter(|(_, last)| last.len() == 8 && digits >= 8);
    match date {
        Some((rest, last)) if last.bytes().all(|own| own.is_ascii_digit()) => Some(rest),
        _ if digits >= 8 && name.len() > 11 && name.is_char_boundary(name.len() - 11) => {
            let (rest, last) = name.split_at(name.len() - 11);
            let bytes = last.as_bytes();
            (bytes[0] == b'-' && bytes[5] == b'-' && bytes[8] == b'-').then_some(rest)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_is_found_by_the_names_that_the_clis_give_it() {
        let prices = BundledPrices::new().expect("prices");
        let known = prices.price_of("claude-opus-5-6").expect("known");
        for name in [
            "anthropic/claude-opus-5-6",
            "claude-opus-5-6[1m]",
            "claude-opus-5-6-20261001",
            "claude-opus-5-6-2026-10-01",
        ] {
            assert_eq!(prices.price_of(name), Some(known), "{name}");
        }
        assert!(known.cached < known.input && known.written_long > known.written);
        for name in ["", "claude-opus", "brand-new-1", "-20261001", "claude-opus-5-6-1"] {
            assert_eq!(prices.price_of(name), None, "{name}");
        }
    }
}
