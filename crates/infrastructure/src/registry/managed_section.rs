//! Managed markers that keep user-authored content.

/// Start of a managed Markdown section.
pub const BEGIN: &str = "<!-- BEGIN CODE STUDIO REGISTRY -->";
/// End of a managed Markdown section.
pub const END: &str = "<!-- END CODE STUDIO REGISTRY -->";

/// Replaces the managed section, or appends it. User text outside the markers stays.
#[must_use]
pub fn upsert_managed_section(existing: &str, section: &str) -> String {
    let block = format!("{BEGIN}\n{section}\n{END}\n");
    if let (Some(start), Some(end)) = (existing.find(BEGIN), existing.find(END))
        && start < end
    {
        let after = end + END.len();
        let mut out = String::new();
        out.push_str(&existing[..start]);
        out.push_str(&block);
        let rest = existing[after..].trim_start_matches('\n');
        if !rest.is_empty() {
            out.push_str(rest);
            if !rest.ends_with('\n') {
                out.push('\n');
            }
        }
        return out;
    }
    if existing.trim().is_empty() {
        return block;
    }
    let mut out = existing.to_owned();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    out.push_str(&block);
    out
}

/// True when `text` is entirely managed, or empty.
#[must_use]
pub fn is_managed_or_empty(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed.is_empty()
        || (trimmed.contains(BEGIN) && trimmed.contains(END) && {
            let without = upsert_managed_section(trimmed, "");
            without.replace(BEGIN, "").replace(END, "").trim().is_empty()
                || trimmed.starts_with(BEGIN)
        })
}
