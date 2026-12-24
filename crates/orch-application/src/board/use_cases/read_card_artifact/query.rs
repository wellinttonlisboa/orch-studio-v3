//! Query for reading a card artifact.

pub struct ReadCardArtifactQuery {
    pub project_id: String,
    pub card_id: String,
    pub relative_path: String,
}
