//! Parses ```orch-artifact:<path> fenced blocks.

const FENCE_PREFIX: &str = "```orch-artifact:";

/// Relative artifact path and markdown body from agent output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOrchArtifact {
    pub relative_path: String,
    pub content: String,
}

fn line_is_closing_fence(line: &str) -> bool {
    let trimmed = line.trim();
    let ticks = trimmed.chars().take_while(|ch| *ch == '`').count();
    ticks >= 3 && trimmed.chars().skip(ticks).all(char::is_whitespace)
}

fn line_opens_inner_fence(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("```") && !line_is_closing_fence(line)
}

fn extract_artifact_body(after_path: &str) -> Option<String> {
    let mut inner_depth = 0_i32;
    let mut body_lines: Vec<&str> = Vec::new();
    for line in after_path.lines() {
        if inner_depth == 0 && line_is_closing_fence(line) {
            return Some(body_lines.join("\n").trim_end_matches('\n').to_owned());
        }
        if inner_depth > 0 && line_is_closing_fence(line) {
            inner_depth -= 1;
        } else if line_opens_inner_fence(line) {
            inner_depth += 1;
        }
        body_lines.push(line);
    }
    None
}

fn advance_past_artifact_block(after_path: &str) -> Option<&str> {
    let mut inner_depth = 0_i32;
    let mut offset = 0_usize;
    while offset < after_path.len() {
        let line_end =
            after_path[offset..].find('\n').map_or(after_path.len(), |index| offset + index);
        let line = &after_path[offset..line_end];
        if inner_depth == 0 && line_is_closing_fence(line) {
            let mut rest = line_end;
            if after_path.as_bytes().get(rest) == Some(&b'\n') {
                rest += 1;
            }
            return after_path.get(rest..);
        }
        if inner_depth > 0 && line_is_closing_fence(line) {
            inner_depth -= 1;
        } else if line_opens_inner_fence(line) {
            inner_depth += 1;
        }
        offset = if line_end < after_path.len() { line_end + 1 } else { line_end };
    }
    None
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
        let Some(content) = extract_artifact_body(after_path) else {
            break;
        };
        out.push(ParsedOrchArtifact { relative_path, content });
        let Some(tail) = advance_past_artifact_block(after_path) else {
            break;
        };
        rest = tail;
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

    #[test]
    fn parses_spec_with_inner_code_fence() {
        let text = "```orch-artifact:spec.md\n# Title\n```ts\nconst x = 1;\n```\nTail\n```";
        let blocks = parse_orch_artifact_blocks(text);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].content.contains("```ts"));
        assert!(blocks[0].content.contains("const x = 1;"));
        assert!(blocks[0].content.contains("Tail"));
    }
}
