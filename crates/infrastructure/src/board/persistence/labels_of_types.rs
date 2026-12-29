//! Labels in the place of the types that cards had.

use std::collections::BTreeSet;
use std::path::Path;

use application::shared::ports::PortError;

use crate::board::shared_label_group_repository::{LabelsFile, StoredGroup, StoredLabel};
use crate::shared::safe_project_path::atomic_write;

const GROUP: &str = "card-type";
/// The type that said nothing.
const USUAL: &str = "feature";
/// After the labels that the team made.
const LAST: u32 = 900;

/// Id of the label of a type; none for the usual one.
pub(super) fn label_of_type(card_type: &str) -> Option<String> {
    (card_type != USUAL).then(|| format!("{GROUP}-{card_type}"))
}

/// Adds the labels to the ones of the project, unless they are there. They have the names that the
/// types had in the file.
pub(super) async fn keep_labels_of_types(
    path: &Path,
    types: &BTreeSet<String>,
) -> Result<(), PortError> {
    if types.is_empty() {
        return Ok(());
    }
    let mut file: LabelsFile = match tokio::fs::read(path).await {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => LabelsFile::default(),
        Err(e) => return Err(PortError::Repository(format!("read {}: {e}", path.display()))),
    };
    if !file.groups.iter().any(|own| own.id == GROUP) {
        file.groups.push(StoredGroup {
            id: GROUP.to_owned(),
            name: "type".to_owned(),
            ordinal: LAST,
            labels: Vec::new(),
        });
    }
    for group in file.groups.iter_mut().filter(|own| own.id == GROUP) {
        for name in types {
            let Some(id) = label_of_type(name) else { continue };
            if !group.labels.iter().any(|own| own.id == id) {
                let swatch = if name == "chore" { "#94a3b8" } else { "#fb7185" }.to_owned();
                group.labels.push(StoredLabel { id, name: name.clone(), swatch });
            }
        }
    }
    let mut bytes = serde_json::to_vec_pretty(&file)
        .map_err(|e| PortError::Repository(format!("encode labels: {e}")))?;
    bytes.push(b'\n');
    atomic_write(path, &bytes).await
}
