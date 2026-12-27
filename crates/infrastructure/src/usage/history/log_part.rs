//! [`LogPart`].

use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

use super::counted_answer::CountedAnswer;
use super::log_format::{LogFormat, LogState};

/// Answers of one part. A long file is read in many, so that a reading can stop between them.
const MOST_ANSWERS: usize = 5_000;

/// What was written to a file since the last reading.
pub(super) struct LogPart {
    pub(super) answers: Vec<CountedAnswer>,
    pub(super) state: LogState,
    pub(super) read_until: u64,
    /// Whether nothing is left.
    pub(super) is_last: bool,
}

impl LogPart {
    /// Reads from a place on. None when there is nothing new.
    pub(super) fn read(
        format: &dyn LogFormat,
        path: &Path,
        from: u64,
        state: LogState,
    ) -> std::io::Result<Option<Self>> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        if size == from {
            return Ok(None);
        }
        // A smaller file is another one. The answers that were counted are not counted again.
        let (from, state) = if size < from { (0, LogState::default()) } else { (from, state) };
        file.seek(SeekFrom::Start(from))?;
        let mut lines = BufReader::with_capacity(1 << 16, file);
        let mut part = Self { answers: Vec::new(), state, read_until: from, is_last: true };
        let mut line = Vec::new();
        loop {
            line.clear();
            let length = lines.read_until(b'\n', &mut line)?;
            // The CLI may still be writing the last line.
            if line.last() != Some(&b'\n') {
                break;
            }
            part.read_until += length as u64;
            if let Ok(text) = std::str::from_utf8(&line) {
                part.answers.extend(format.read(text, &mut part.state));
            }
            if part.answers.len() >= MOST_ANSWERS {
                part.is_last = false;
                break;
            }
        }
        Ok((part.read_until != from).then_some(part))
    }
}
