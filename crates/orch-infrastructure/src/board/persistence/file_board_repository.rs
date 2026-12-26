//! File-backed [`BoardRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::board::ports::BoardRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    ApprovedHumanGates, Board, Card, CardId, CardPhase, CardSize, CardStatus, CardType, ProjectId,
    RestoreCardParams, canonical_spec_dir,
};
use tracing::warn;

use super::board_file_schema::{BoardFile, StoredCard};

const ORCH_DIR: &str = ".orch-v3";
const BOARD_FILE: &str = "board.json";

/// Persists boards under each project's `.orch-v3/board.json`.
pub struct FileBoardRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileBoardRepository {
    /// Creates the adapter with project path lookup.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn board_path(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(BOARD_FILE)
    }

    async fn load_file(&self, project_id: &ProjectId) -> Result<Option<BoardFile>, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found for board".to_owned()))?;
        let path = Self::board_path(Path::new(project.path().as_str()));
        if !path.exists() {
            return Ok(None);
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let file: BoardFile = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Ok(Some(file))
    }
}

#[async_trait::async_trait]
impl BoardRepository for FileBoardRepository {
    async fn load(&self, project_id: &ProjectId) -> Result<Board, PortError> {
        let Some(file) = self.load_file(project_id).await? else {
            return Ok(Board::new(project_id.clone()));
        };
        let mut board = Board::new(project_id.clone());
        for row in file.cards {
            let status = CardStatus::from_str_token(&row.status).unwrap_or(CardStatus::Waiting);
            let id = CardId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
            let card_type = CardType::from_str_token(&row.card_type).unwrap_or_default();
            let card_size = CardSize::from_str_token(&row.card_size).unwrap_or_default();
            let phase = CardPhase::from_str_token(&row.phase).unwrap_or(CardPhase::Specify);
            let spec_dir = row.spec_dir.unwrap_or_else(|| canonical_spec_dir(&id));
            let card = Card::restore(RestoreCardParams {
                id,
                title: row.title,
                description: row.description,
                status,
                card_type,
                card_size,
                phase,
                sprint_id: row.sprint_id,
                spec_dir,
                approved_gates: ApprovedHumanGates::from_tokens(&row.approved_gates),
                owner_handle: row.owner_handle,
                label_ids: row.label_ids,
            })
            .map_err(|e| PortError::Repository(e.to_string()))?;
            if let Err(err) = board.add_card(card) {
                warn!(error = %err, "skip invalid stored card");
            }
        }
        Ok(board)
    }

    async fn save(&self, board: &Board) -> Result<(), PortError> {
        let project = self
            .projects
            .find_by_id(board.project_id())
            .await?
            .ok_or_else(|| PortError::Repository("project not found for board".to_owned()))?;
        let root = Path::new(project.path().as_str());
        let orch_dir = root.join(ORCH_DIR);
        tokio::fs::create_dir_all(&orch_dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", orch_dir.display())))?;
        let path = Self::board_path(root);
        let cards = board
            .cards()
            .iter()
            .map(|card| StoredCard {
                id: card.id().as_str().to_owned(),
                title: card.title().to_owned(),
                description: card.description().to_owned(),
                status: card.status().as_str().to_owned(),
                card_type: card.card_type().as_str().to_owned(),
                card_size: card.card_size().as_str().to_owned(),
                phase: card.phase().as_str().to_owned(),
                sprint_id: card.sprint_id().map(str::to_owned),
                spec_dir: Some(card.spec_dir().to_owned()),
                approved_gates: card
                    .approved_gates()
                    .tokens()
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                owner_handle: card.owner_handle().map(str::to_owned),
                label_ids: card.label_ids().to_vec(),
            })
            .collect();
        let file = BoardFile { project_id: board.project_id().as_str().to_owned(), cards };
        let bytes = serde_json::to_vec_pretty(&file)
            .map_err(|e| PortError::Repository(format!("encode board: {e}")))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};

    use super::*;
    use crate::project::persistence::FileProjectRepository;

    #[tokio::test]
    async fn reloads_cards_in_every_status_without_transition_errors() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let orch = ws.join(".orch-v3");
        tokio::fs::create_dir_all(&orch).await.expect("orch");
        let board_json = serde_json::json!({
            "project_id": "demo",
            "cards": [
                {"id": "c-waiting", "title": "B", "description": "", "status": "waiting"},
                {"id": "c-agent", "title": "P", "description": "", "status": "with_agent"},
                {"id": "c-staging", "title": "S", "description": "", "status": "staging"},
                {"id": "c-you", "title": "X", "description": "", "status": "with_you"},
                {"id": "c-done", "title": "D", "description": "", "status": "done"},
            ]
        });
        tokio::fs::write(
            orch.join("board.json"),
            serde_json::to_vec_pretty(&board_json).expect("json"),
        )
        .await
        .expect("write board");

        let projects = FileProjectRepository::with_config_dir(config);
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save project");
        let boards = FileBoardRepository::new(Arc::new(projects));

        let board = boards.load(project.id()).await.expect("load");
        assert_eq!(board.cards().len(), 5);
        assert!(board.cards().iter().any(|c| c.status() == CardStatus::Done));
    }

    #[tokio::test]
    async fn board_roundtrip() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = FileProjectRepository::with_config_dir(config);
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save project");
        let projects = Arc::new(projects);
        let boards = FileBoardRepository::new(projects);
        let mut board = boards.load(project.id()).await.expect("load");
        let card = Card::new(CardId::new("card-1").expect("id"), "Ship slice").expect("card");
        board.add_card(card).expect("add");
        boards.save(&board).await.expect("save board");
        let reloaded = boards.load(project.id()).await.expect("reload");
        assert_eq!(reloaded.cards().len(), 1);
    }
}
