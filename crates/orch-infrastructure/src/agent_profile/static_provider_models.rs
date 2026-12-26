//! Static model catalog definitions per provider slug.

use orch_domain::{ModelEntry, ModelId, ReasoningEffort};

fn all_efforts() -> Vec<ReasoningEffort> {
    ReasoningEffort::all_ordered().to_vec()
}

fn medium_high() -> Vec<ReasoningEffort> {
    vec![ReasoningEffort::Medium, ReasoningEffort::High, ReasoningEffort::Max]
}

fn medium_only() -> Vec<ReasoningEffort> {
    vec![ReasoningEffort::Medium]
}

fn model_entry(id: &str, label: &str, efforts: Vec<ReasoningEffort>) -> Option<ModelEntry> {
    let model_id = ModelId::new(id).ok()?;
    Some(ModelEntry::new(model_id, label, efforts))
}

/// The provider's own choice. The UI translates its label from the id.
fn provider_default(efforts: Vec<ReasoningEffort>) -> Option<ModelEntry> {
    model_entry(ModelId::PROVIDER_DEFAULT, ModelId::PROVIDER_DEFAULT, efforts)
}

/// Models for a provider slug. Aliases are preferred to dated ids: providers move them to a
/// newer model, while a dated id fails once it is retired.
#[must_use]
pub fn models_for_provider(slug: &str) -> Vec<ModelEntry> {
    let list: Vec<Option<ModelEntry>> = match slug {
        "claude_code" => vec![
            provider_default(all_efforts()),
            model_entry("opus", "Claude Opus", all_efforts()),
            model_entry("sonnet", "Claude Sonnet", all_efforts()),
            model_entry("haiku", "Claude Haiku", medium_high()),
        ],
        "codex_cli" => {
            vec![provider_default(all_efforts()), model_entry("gpt-5.6", "GPT-5.6", all_efforts())]
        }
        "gemini_cli" => vec![
            provider_default(medium_only()),
            model_entry("pro", "Gemini Pro", medium_only()),
            model_entry("flash", "Gemini Flash", medium_only()),
            model_entry("flash-lite", "Gemini Flash-Lite", medium_only()),
        ],
        "kiro" => vec![provider_default(all_efforts())],
        _ => vec![provider_default(medium_only())],
    };
    list.into_iter().flatten().collect()
}
