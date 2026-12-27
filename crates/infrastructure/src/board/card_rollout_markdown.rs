//! Markdown generators for rollout artifacts.

use std::fmt::Write;

use domain::{Card, CardRolloutRecord};

use super::utf8_truncate_limit::truncate_utf8_at_byte_limit;

/// Renders `release.md` from rollout state.
#[must_use]
pub fn render_release_markdown(card: &Card, record: &CardRolloutRecord) -> String {
    let homolog = record.homolog().map_or_else(
        || "_No homolog deployment recorded._\n".to_owned(),
        format_deployment_section,
    );
    let production = record.production().map_or_else(
        || "_No production deployment recorded._\n".to_owned(),
        format_deployment_section,
    );
    let mut validations = String::new();
    for item in record.validations() {
        let note = if item.evidence_note().is_empty() {
            String::new()
        } else {
            format!(" — {}", item.evidence_note())
        };
        let label = match item.label() {
            "" => String::new(),
            label => format!(" ({label})"),
        };
        let (code, status) = (item.code(), item.status().as_str());
        let _ = writeln!(validations, "- **{code}**{label} — **{status}**{note}");
    }
    format!(
        "# Release — {title}\n\n\
         - **Card:** `{id}`\n\
         - **Type:** {card_type}\n\n\
         ## Homolog deployment\n\n{homolog}\n\
         ## Production deployment\n\n{production}\n\
         ## Validation summary\n\n{validations}\n",
        title = card.title(),
        id = card.id().as_str(),
        card_type = card.card_type().as_str(),
        homolog = homolog,
        production = production,
        validations =
            if validations.is_empty() { "_No validation rows._\n".to_owned() } else { validations },
    )
}

/// Renders `postmortem.md` for hotfix cards.
#[must_use]
pub fn render_postmortem_markdown(
    card: &Card,
    record: &CardRolloutRecord,
    summary: Option<&str>,
) -> String {
    let summary = summary.unwrap_or("_Incident timeline and prevention actions._");
    let excerpt = truncate_utf8_at_byte_limit(summary, 4_000);
    let production = record
        .production()
        .map_or_else(|| "Unknown version".to_owned(), |dep| format!("Version `{}`", dep.version()));
    format!(
        "# Hotfix postmortem — {title}\n\n\
         - **Card:** `{id}`\n\
         - **Production:** {production}\n\n\
         ## Summary\n\n{excerpt}\n\n\
         ## Follow-ups\n\n\
         - [ ] Capture root cause\n\
         - [ ] Add guardrail test\n",
        title = card.title(),
        id = card.id().as_str(),
        production = production,
        excerpt = excerpt,
    )
}

fn format_deployment_section(dep: &domain::RolloutDeployment) -> String {
    let pipeline = dep
        .pipeline_url()
        .map_or_else(|| "_none_".to_owned(), |url| format!("[pipeline]({})", url.as_str()));
    format!(
        "- **Version:** `{version}`\n\
         - **Feature flag:** `{flag}`\n\
         - **Rollout:** {pct}%\n\
         - **Status:** {status}\n\
         - **Pipeline:** {pipeline}\n\
         - **Deployed at:** {deployed}\n\
         - **Notes:** {notes}\n",
        version = dep.version(),
        flag = if dep.feature_flag().is_empty() { "—" } else { dep.feature_flag() },
        pct = dep.rollout_percentage().value(),
        status = dep.status().as_str(),
        pipeline = pipeline,
        deployed = dep.deployed_at().unwrap_or("—"),
        notes = if dep.notes().is_empty() { "—" } else { dep.notes() },
    )
}
