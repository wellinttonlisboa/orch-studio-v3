//! Parses ```orch-artifact:<path> fenced blocks.

const FENCE_PREFIX: &str = "```orch-artifact:";

/// Relative artifact path and markdown body from agent output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOrchArtifact {
    pub relative_path: String,
    pub content: String,
}

/// Extracts artifact fences from agent stdout / result text.
#[must_use]
pub fn parse_orch_artifact_blocks(text: &str) -> Vec<ParsedOrchArtifact> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(FENCE_PREFIX) {
        let after_prefix = &rest[start + FENCE_PREFIX.len()..];
        let Some((path_line, after_path)) = after_prefix.split_once('\n') else {
            break;
        };
        let relative_path = path_line.trim().trim_end_matches('`').to_owned();
        if relative_path.is_empty() {
            break;
        }
        let Some(end) = after_path.find("```") else {
            break;
        };
        let content = after_path[..end].trim_end_matches('\n').to_owned();
        out.push(ParsedOrchArtifact { relative_path, content });
        rest = &after_path[end + 3..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spec_block() {
        let text = "```orch-artifact:spec.md\n# Spec\nline\n```";
        let blocks = parse_orch_artifact_blocks(text);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].relative_path, "spec.md");
        assert!(blocks[0].content.contains("# Spec"));
    }
}
