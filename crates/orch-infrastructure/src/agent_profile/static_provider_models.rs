//! Static model catalog definitions per provider slug.

use orch_domain::{ModelEntry, ModelId, ReasoningEffort};

fn all_efforts() -> Vec<ReasoningEffort> {
    ReasoningEffort::all_ordered().to_vec()
}

fn medium_high() -> Vec<ReasoningEffort> {
    vec![ReasoningEffort::Medium, ReasoningEffort::High, ReasoningEffort::Max]
}

fn model_entry(id: &str, label: &str, efforts: Vec<ReasoningEffort>) -> Option<ModelEntry> {
    let model_id = ModelId::new(id).ok()?;
    Some(ModelEntry::new(model_id, label, efforts))
}

/// Models for a provider slug (if known).
#[must_use]
pub fn models_for_provider(slug: &str) -> Vec<ModelEntry> {
    let list: Vec<Option<ModelEntry>> = match slug {
        "claude_code" => vec![
            model_entry("claude-opus-4-5", "Claude Opus 4.5", all_efforts()),
            model_entry("claude-sonnet-4-5", "Claude Sonnet 4.5", all_efforts()),
            model_entry("claude-haiku-4-5", "Claude Haiku 4.5", medium_high()),
        ],
        "codex_cli" => vec![
            model_entry("gpt-5.2-codex", "GPT-5.2 Codex", all_efforts()),
            model_entry("gpt-5.1-codex", "GPT-5.1 Codex", medium_high()),
        ],
        "cursor_cli" => vec![
            model_entry("composer-2.5", "Composer 2.5", medium_high()),
            model_entry("claude-sonnet-4-5", "Claude Sonnet 4.5", all_efforts()),
        ],
        "opencode" => vec![
            model_entry("gpt-4.1", "GPT-4.1", medium_high()),
            model_entry("claude-sonnet-4-5", "Claude Sonnet 4.5", all_efforts()),
        ],
        "gemini_cli" => vec![
            model_entry("gemini-2.5-pro", "Gemini 2.5 Pro", all_efforts()),
            model_entry("gemini-2.5-flash", "Gemini 2.5 Flash", medium_high()),
        ],
        "kiro" => vec![model_entry("kiro-default", "Kiro default", medium_high())],
        "generic" => {
            vec![model_entry("generic-default", "Generic default", vec![ReasoningEffort::Medium])]
        }
        _ => vec![model_entry("default", "Default model", vec![ReasoningEffort::Medium])],
    };
    list.into_iter().flatten().collect()
}
