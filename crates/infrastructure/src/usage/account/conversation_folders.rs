//! [`ConversationFolders`].

use std::collections::HashMap;
use std::path::PathBuf;

const CONVERSATIONS: &str = "agent-transcripts";

/// Where Grok Build keeps a folder for each folder that it worked in, with the names of the
/// conversations inside. Only the names are read.
#[derive(Debug, Clone, Default)]
pub struct ConversationFolders(pub Vec<PathBuf>);

impl ConversationFolders {
    /// Under the old name of the CLI and under the new one.
    #[must_use]
    pub fn of_this_computer() -> Self {
        let within = |home: PathBuf| {
            [".cursor", ".grok"].iter().map(|own| home.join(own).join("projects")).collect()
        };
        Self(dirs::home_dir().map_or_default(within))
    }

    /// The flattened name of the folder of each conversation.
    pub(super) fn read(&self) -> HashMap<String, String> {
        let mut found = HashMap::new();
        for folder in self.0.iter().flat_map(|own| names_in(own.clone())) {
            let (place, name) = folder;
            // Work that began without a folder has the moment as its name.
            if name.bytes().all(|own| own.is_ascii_digit()) {
                continue;
            }
            for (_, conversation) in names_in(place.join(CONVERSATIONS)) {
                let conversation = conversation.trim_end_matches(".jsonl").to_owned();
                found.insert(conversation, name.clone());
            }
        }
        found
    }
}

fn names_in(folder: PathBuf) -> Vec<(PathBuf, String)> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|own| Some((own.path(), own.file_name().into_string().ok()?))).collect()
}
