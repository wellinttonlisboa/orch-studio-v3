//! File-backed [`BoardRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use orch_application::board::ports::{BoardEdit, BoardRepository};
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    ApprovedHumanGates, Board, Card, CardId, CardPhase, CardSize, CardStatus, CardType, ProjectId,
    RestoreCardParams, canonical_spec_dir,
};
use tracing::warn;

use super::board_file_schema::{BoardFile, StoredCard};
use super::board_lock::BoardLock;
use crate::shared::safe_project_path::atomic_write;

const ORCH_DIR: &str = ".orch-v3";
const BOARD_FILE: &str = "board.json";
const UNREADABLE_CARD: &str = "board.unreadable_card";
/// Longer than starting an agent takes, which happens inside an edit.
const LOCK_WAIT: Duration = Duration::from_secs(30);

/// Persists boards under each project's `.orch-v3/board.json`.
pub struct FileBoardRepository {
    projects: Arc<dyn ProjectRepository>,
    locks_dir: PathBuf,
    lock_wait: Duration,
}

impl FileBoardRepository {
    /// Creates the adapter with project path lookup. Lock files go in `locks_dir`, outside the
    /// project, so they never show up in its repository.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>, locks_dir: PathBuf) -> Self {
        Self { projects, locks_dir, lock_wait: LOCK_WAIT }
    }

    fn board_path(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(BOARD_FILE)
    }

    async fn file_of(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found for board".to_owned()))?;
        Ok(Self::board_path(Path::new(project.path().as_str())))
    }
}

#[async_trait::async_trait]
impl BoardRepository for FileBoardRepository {
    async fn load(&self, project_id: &ProjectId) -> Result<Board, PortError> {
        let (board, unreadable) = read_board(&self.file_of(project_id).await?, project_id).await?;
        for card in unreadable {
            warn!(card, "skip invalid stored card");
        }
        Ok(board)
    }

    async fn edit(&self, project_id: &ProjectId) -> Result<Box<dyn BoardEdit>, PortError> {
        let path = self.file_of(project_id).await?;
        let lock = BoardLock::acquire(&self.locks_dir, &path, project_id, self.lock_wait).await?;
        let (board, unreadable) = read_board(&path, project_id).await?;
        // Saving would drop what could not be read.
        if let Some(card) = unreadable.into_iter().next() {
            return Err(PortError::Refused { code: UNREADABLE_CARD, subject: card });
        }
        Ok(Box::new(FileBoardEdit { path, board, _lock: lock }))
    }
}

struct FileBoardEdit {
    path: PathBuf,
    board: Board,
    _lock: BoardLock,
}

#[async_trait::async_trait]
impl BoardEdit for FileBoardEdit {
    fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    async fn save(self: Box<Self>) -> Result<(), PortError> {
        let file = BoardFile {
            project_id: self.board.project_id().as_str().to_owned(),
            cards: self.board.cards().iter().map(stored_card).collect(),
        };
        let bytes = serde_json::to_vec_pretty(&file)
            .map_err(|e| PortError::Repository(format!("encode board: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

/// Reads the board and the ids of stored cards that do not form a valid one.
async fn read_board(
    path: &Path,
    project_id: &ProjectId,
) -> Result<(Board, Vec<String>), PortError> {
    let mut board = Board::new(project_id.clone());
    let bytes = match tokio::fs::read(path).await {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((board, Vec::new())),
        Err(e) => return Err(PortError::Repository(format!("read {}: {e}", path.display()))),
    };
    let file: BoardFile = serde_json::from_slice(&bytes)
        .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
    let mut unreadable = Vec::new();
    for row in file.cards {
        let id = row.id.clone();
        let added = restore_card(row).is_some_and(|card| board.add_card(card).is_ok());
        if !added {
            unreadable.push(id);
        }
    }
    Ok((board, unreadable))
}

fn restore_card(row: StoredCard) -> Option<Card> {
    let id = CardId::new(row.id).ok()?;
    let spec_dir = row.spec_dir.unwrap_or_else(|| canonical_spec_dir(&id));
    Card::restore(RestoreCardParams {
        id,
        title: row.title,
        description: row.description,
        status: CardStatus::from_str_token(&row.status).unwrap_or(CardStatus::Waiting),
        card_type: CardType::from_str_token(&row.card_type).unwrap_or_default(),
        card_size: CardSize::from_str_token(&row.card_size).unwrap_or_default(),
        phase: CardPhase::from_str_token(&row.phase).unwrap_or(CardPhase::Specify),
        sprint_id: row.sprint_id,
        spec_dir,
        approved_gates: ApprovedHumanGates::from_tokens(&row.approved_gates),
        owner_handle: row.owner_handle,
        label_ids: row.label_ids,
    })
    .ok()
}

fn stored_card(card: &Card) -> StoredCard {
    StoredCard {
        id: card.id().as_str().to_owned(),
        title: card.title().to_owned(),
        description: card.description().to_owned(),
        status: card.status().as_str().to_owned(),
        card_type: card.card_type().as_str().to_owned(),
        card_size: card.card_size().as_str().to_owned(),
        phase: card.phase().as_str().to_owned(),
        sprint_id: card.sprint_id().map(str::to_owned),
        spec_dir: Some(card.spec_dir().to_owned()),
        approved_gates: card.approved_gates().tokens().into_iter().map(str::to_owned).collect(),
        owner_handle: card.owner_handle().map(str::to_owned),
        label_ids: card.label_ids().to_vec(),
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
        let boards = FileBoardRepository::new(Arc::new(projects), dir.path().join("locks"));

        let board = boards.load(project.id()).await.expect("load");
        assert_eq!(board.cards().len(), 5);
        assert!(board.cards().iter().any(|c| c.status() == CardStatus::Done));
    }

    async fn demo(dir: &tempfile::TempDir) -> (ProjectId, Arc<dyn ProjectRepository>) {
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = FileProjectRepository::with_config_dir(dir.path().join("cfg"));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save project");
        (project.id().clone(), Arc::new(projects))
    }

    fn repository(
        dir: &tempfile::TempDir,
        projects: &Arc<dyn ProjectRepository>,
    ) -> FileBoardRepository {
        FileBoardRepository::new(Arc::clone(projects), dir.path().join("locks"))
    }

    fn card(id: &str) -> Card {
        Card::new(CardId::new(id).expect("id"), "Ship slice").expect("card")
    }

    #[tokio::test]
    async fn an_edit_is_stored_only_when_saved() {
        let dir = tempfile::tempdir().expect("temp");
        let (id, projects) = demo(&dir).await;
        let boards = repository(&dir, &projects);

        let mut edit = boards.edit(&id).await.expect("edit");
        edit.board_mut().add_card(card("dropped")).expect("add");
        drop(edit);
        assert!(boards.load(&id).await.expect("load").cards().is_empty());

        let mut edit = boards.edit(&id).await.expect("edit");
        edit.board_mut().add_card(card("saved")).expect("add");
        edit.save().await.expect("save");
        assert_eq!(boards.load(&id).await.expect("load").cards().len(), 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn writers_at_the_same_time_lose_nothing() {
        let dir = tempfile::tempdir().expect("temp");
        let (id, projects) = demo(&dir).await;
        // One repository per writer, as the app and the command line have.
        let mut writers = tokio::task::JoinSet::new();
        for index in 0..24 {
            let (boards, id) = (repository(&dir, &projects), id.clone());
            writers.spawn(async move {
                let mut edit = boards.edit(&id).await.expect("edit");
                edit.board_mut().add_card(card(&format!("card-{index}"))).expect("add");
                edit.save().await.expect("save");
            });
        }
        while let Some(writer) = writers.join_next().await {
            writer.expect("writer");
        }
        let board = repository(&dir, &projects).load(&id).await.expect("load");
        assert_eq!(board.cards().len(), 24);
    }

    #[tokio::test]
    async fn a_board_held_too_long_is_reported_as_busy() {
        let dir = tempfile::tempdir().expect("temp");
        let (id, projects) = demo(&dir).await;
        let held = repository(&dir, &projects).edit(&id).await.expect("edit");
        let mut waiting = repository(&dir, &projects);
        waiting.lock_wait = Duration::from_millis(60);
        let error = waiting.edit(&id).await.err().expect("busy");
        assert!(matches!(error, PortError::Refused { code: "board.busy", .. }));
        assert!(waiting.load(&id).await.is_ok(), "reading never waits");
        drop(held);
        assert!(waiting.edit(&id).await.is_ok());
    }

    #[tokio::test]
    async fn an_edit_never_drops_a_card_it_cannot_read() {
        let dir = tempfile::tempdir().expect("temp");
        let (id, projects) = demo(&dir).await;
        let orch = dir.path().join("ws").join(ORCH_DIR);
        tokio::fs::create_dir_all(&orch).await.expect("orch");
        let stored = br#"{"project_id":"demo","cards":[
            {"id":"ok","title":"A","description":"","status":"waiting"},
            {"id":"broken","title":" ","description":"","status":"waiting"}]}"#;
        tokio::fs::write(orch.join(BOARD_FILE), stored).await.expect("write");
        let boards = repository(&dir, &projects);
        assert_eq!(boards.load(&id).await.expect("load").cards().len(), 1);
        let error = boards.edit(&id).await.err().expect("refused");
        assert!(matches!(error, PortError::Refused { subject, .. } if subject == "broken"));
    }
}
