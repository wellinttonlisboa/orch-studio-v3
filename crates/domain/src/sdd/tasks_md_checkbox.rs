//! Shared checkbox marker parsing for `tasks.md`.

/// Returns `(marker, checked, rest)` when `trimmed` starts with a task checkbox line.
pub fn find_task_checkbox_marker(trimmed: &str) -> Option<(&'static str, bool, &str)> {
    const MARKERS: [(&str, bool); 6] = [
        ("- [ ] ", false),
        ("- [x] ", true),
        ("- [X] ", true),
        ("* [ ] ", false),
        ("* [x] ", true),
        ("* [X] ", true),
    ];
    for (marker, checked) in MARKERS {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some((marker, checked, rest));
        }
    }
    None
}

/// Checkbox marker to apply after toggling `marker`.
pub fn opposite_task_checkbox_marker(marker: &str) -> Option<&'static str> {
    match marker {
        "- [ ] " => Some("- [x] "),
        "- [x] " | "- [X] " => Some("- [ ] "),
        "* [ ] " => Some("* [x] "),
        "* [x] " | "* [X] " => Some("* [ ] "),
        _ => None,
    }
}
