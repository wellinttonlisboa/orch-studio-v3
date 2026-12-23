//! Text chunking for RAG indexing.

/// Splits `text` into overlapping chunks measured in Unicode scalar values.
pub fn chunk_text(text: &str, chunk_size: u32, chunk_overlap: u32) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let size = usize::try_from(chunk_size).unwrap_or(800);
    let overlap = usize::try_from(chunk_overlap).unwrap_or(0);
    if chars.is_empty() {
        return vec![];
    }
    if size == 0 || chars.len() <= size {
        return vec![text.to_owned()];
    }
    let step = size.saturating_sub(overlap).max(1);
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = (start + size).min(chars.len());
        chunks.push(chars[start..end].iter().collect());
        if end >= chars.len() {
            break;
        }
        start += step;
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::chunk_text;

    #[test]
    fn overlaps_chunks() {
        let chunks = chunk_text("abcdefghijklmnopqrstuvwxyz", 10, 3);
        assert!(chunks.len() > 1);
        assert_eq!(chunks[0].chars().count(), 10);
    }

    #[test]
    fn respects_utf8_character_boundaries() {
        let text = "ação café — 🚀".repeat(20);
        let chunks = chunk_text(&text, 8, 2);
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            assert!(std::str::from_utf8(chunk.as_bytes()).is_ok());
        }
        let joined_len: usize = chunks.iter().map(|c| c.chars().count()).sum();
        assert!(joined_len >= text.chars().count());
    }

    #[test]
    fn portuguese_accent_chunk_sizes_in_characters() {
        let text = "áááááááááá";
        let chunks = chunk_text(text, 3, 0);
        assert_eq!(chunks, vec!["ááá", "ááá", "ááá", "á"]);
    }
}
