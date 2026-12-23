//! Text chunking for RAG indexing.

/// Splits `text` into overlapping character chunks.
pub(crate) fn chunk_text(text: &str, chunk_size: u32, chunk_overlap: u32) -> Vec<String> {
    let size = usize::try_from(chunk_size).unwrap_or(800);
    let overlap = usize::try_from(chunk_overlap).unwrap_or(0);
    if text.is_empty() {
        return vec![];
    }
    if size == 0 || text.len() <= size {
        return vec![text.to_owned()];
    }
    let step = size.saturating_sub(overlap).max(1);
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let end = (start + size).min(text.len());
        chunks.push(text[start..end].to_owned());
        if end >= text.len() {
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
        assert_eq!(chunks[0].len(), 10);
    }
}
