//! File-backed [`BoardRepository`].

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use application::board::ports::{BoardEdit, BoardRepository};
use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::{
    ApprovedHumanGates, Board, Card, CardHumanId, CardId, CardSize, HumanGate, PROJECT_DIR,
    ProjectId, RestoreCardParams, canonical_spec_dir, card_prefix_of, next_card_human_id,
};
use tracing::warn;

use super::board_file_schema::{BoardFile, StoredCard};
use super::board_lock::BoardLock;
use super::labels_of_types::{keep_labels_of_types, label_of_type};
use crate::board::shared_label_group_repository::LABELS_FILE;
use crate::shared::safe_project_path::atomic_write;
use crate::shared::stored_stage::stored_stage;

const BOARD_FILE: &str = "board.json";
const UNREADABLE_CARD: &str = "board.unreadable_card";
/// Longer than starting an agent takes, which happens inside an edit.
const LOCK_WAIT: Duration = Duration::from_secs(30);

/// Persists boards under each project's `.code/board.json`.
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
        project_root.join(PROJECT_DIR).join(BOARD_FILE)
    }

    async fn project_of(&self, project_id: &ProjectId) -> Result<domain::Project, PortError> {
        self.projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))
    }
}

fn assign_missing_human_ids(board: &mut Board, project_name: &str) {
    let prefix = card_prefix_of(project_name);
    let missing: Vec<CardId> = board
        .cards()
        .iter()
        .filter(|card| card.human_id().is_none())
        .map(|card| card.id().clone())
        .collect();
    for id in missing {
        let Ok(human) = next_card_human_id(&prefix, board.cards()) else {
            continue;
        };
        if let Some(card) = board.card_mut(&id) {
            card.set_human_id(human);
        }
    }
}

#[async_trait::async_trait]
impl BoardRepository for FileBoardRepository {
    async fn load(&self, project_id: &ProjectId) -> Result<Board, PortError> {
        let project = self.project_of(project_id).await?;
        let mut read =
            read_board(&Self::board_path(Path::new(project.path().as_str())), project_id).await?;
        for card in read.unreadable {
            warn!(card, "skip invalid stored card");
        }
        assign_missing_human_ids(&mut read.board, project.display_name().as_str());
        Ok(read.board)
    }

    async fn edit(&self, project_id: &ProjectId) -> Result<Box<dyn BoardEdit>, PortError> {
        let project = self.project_of(project_id).await?;
        let path = Self::board_path(Path::new(project.path().as_str()));
        let lock = BoardLock::acquire(&self.locks_dir, &path, project_id, self.lock_wait).await?;
        let mut read = read_board(&path, project_id).await?;
        assign_missing_human_ids(&mut read.board, project.display_name().as_str());
        // Saving would drop what could not be read.
        if let Some(card) = read.unreadable.into_iter().next() {
            return Err(PortError::Refused { code: UNREADABLE_CARD, subject: card });
        }
        Ok(Box::new(FileBoardEdit { path, board: read.board, types: read.types, _lock: lock }))
    }
}

struct FileBoardEdit {
    path: PathBuf,
    board: Board,
    /// Types that the cards had until now.
    types: BTreeSet<String>,
    _lock: BoardLock,
}

#[async_trait::async_trait]
impl BoardEdit for FileBoardEdit {
    fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    async fn save(self: Box<Self>) -> Result<(), PortError> {
        // Before the board forgets them.
        keep_labels_of_types(&self.path.with_file_name(LABELS_FILE), &self.types).await?;
        let file = BoardFile {
            project_id: self.board.project_id().as_str().to_owned(),
            cards: self.board.cards().iter().map(stored_card).collect(),
        };
        let bytes = serde_json::to_vec_pretty(&file)
            .map_err(|e| PortError::Repository(format!("encode board: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

/// What a file has.
struct ReadBoard {
    board: Board,
    /// Ids of stored cards that do not form a valid one.
    unreadable: Vec<String>,
    /// Types that the cards have, when it was written with them.
    types: BTreeSet<String>,
}

async fn read_board(path: &Path, project_id: &ProjectId) -> Result<ReadBoard, PortError> {
    let mut read = ReadBoard {
        board: Board::new(project_id.clone()),
        unreadable: Vec::new(),
        types: BTreeSet::new(),
    };
    let bytes = match tokio::fs::read(path).await {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(read),
        Err(e) => return Err(PortError::Repository(format!("read {}: {e}", path.display()))),
    };
    let file: BoardFile = serde_json::from_slice(&bytes)
        .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
    for row in file.cards {
        let id = row.id.clone();
        read.types.extend(row.card_type.clone().filter(|own| label_of_type(own).is_some()));
        let added = restore_card(row).is_some_and(|card| read.board.add_card(card).is_ok());
        if !added {
            read.unreadable.push(id);
        }
    }
    Ok(read)
}

fn restore_card(row: StoredCard) -> Option<Card> {
    let id = CardId::new(row.id).ok()?;
    let spec_dir = row.spec_dir.unwrap_or_else(|| canonical_spec_dir(&id));
    let stage = stored_stage(&row.stage)?;
    let mut label_ids = row.label_ids;
    let mut approved_gates = ApprovedHumanGates::from_tokens(&row.approved_gates);
    if let Some(card_type) = row.card_type {
        label_ids.extend(label_of_type(&card_type).filter(|own| !label_ids.contains(own)));
        // Some types and sizes went by without a plan or prompts to approve.
        if approved_gates.is_approved(HumanGate::Spec) {
            for gate in [HumanGate::Plan, HumanGate::Prompts] {
                if gate.stage().is_some_and(|closed| closed < stage) {
                    approved_gates.approve(gate);
                }
            }
        }
    }
    Card::restore(RestoreCardParams {
        id,
        human_id: row.human_id.and_then(|raw| CardHumanId::new(raw).ok()),
        title: row.title,
        description: row.description,
        card_size: CardSize::from_str_token(&row.card_size).unwrap_or_default(),
        stage,
        sprint_id: row.sprint_id,
        spec_dir,
        approved_gates,
        owner_handle: row.owner_handle,
        label_ids,
    })
    .ok()
}

fn stored_card(card: &Card) -> StoredCard {
    StoredCard {
        id: card.id().as_str().to_owned(),
        human_id: card.human_id().map(|id| id.as_str().to_owned()),
        title: card.title().to_owned(),
        description: card.description().to_owned(),
        card_type: None,
        card_size: card.card_size().as_str().to_owned(),
        stage: card.stage().as_str().to_owned(),
        sprint_id: card.sprint_id().map(str::to_owned),
        spec_dir: Some(card.spec_dir().to_owned()),
        approved_gates: card.approved_gates().tokens().into_iter().map(str::to_owned).collect(),
        owner_handle: card.owner_handle().map(str::to_owned),
        label_ids: card.label_ids().to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use domain::{CardStage, DisplayName, Project, ProjectId, ProjectPath};

    use super::*;
    use crate::project::persistence::SqliteProjectRepository;
    use crate::shared::database::Database;

    #[tokio::test]
    async fn reloads_cards_in_every_stage() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let own_dir = ws.join(".code");
        tokio::fs::create_dir_all(&own_dir).await.expect("folder");
        let board_json = serde_json::json!({
            "project_id": "demo",
            "cards": CardStage::WORK.into_iter().chain([CardStage::Done]).map(|stage| {
                serde_json::json!({"id": stage.as_str(), "title": "C", "stage": stage.as_str()})
            }).collect::<Vec<_>>()
        });
        tokio::fs::write(
            own_dir.join("board.json"),
            serde_json::to_vec_pretty(&board_json).expect("json"),
        )
        .await
        .expect("write board");

        let projects = SqliteProjectRepository::new(Database::in_dir(&config));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save project");
        let boards = FileBoardRepository::new(Arc::new(projects), dir.path().join("locks"));

        let board = boards.load(project.id()).await.expect("load");
        assert_eq!(board.cards().len(), 7);
        assert!(board.cards().iter().all(|card| card.id().as_str() == card.stage().as_str()));
    }

    async fn demo(dir: &tempfile::TempDir) -> (ProjectId, Arc<dyn ProjectRepository>) {
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = SqliteProjectRepository::new(Database::in_dir(&dir.path().join("cfg")));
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
        let own_dir = dir.path().join("ws").join(PROJECT_DIR);
        tokio::fs::create_dir_all(&own_dir).await.expect("folder");
        let stored = br#"{"project_id":"demo","cards":[
            {"id":"ok","title":"A","stage":"tasks"},
            {"id":"broken","title":"B","stage":"nowhere"}]}"#;
        tokio::fs::write(own_dir.join(BOARD_FILE), stored).await.expect("write");
        let boards = repository(&dir, &projects);
        assert_eq!(boards.load(&id).await.expect("load").cards().len(), 1);
        let error = boards.edit(&id).await.err().expect("refused");
        assert!(matches!(error, PortError::Refused { subject, .. } if subject == "broken"));
    }

    #[tokio::test]
    async fn a_board_with_types_and_nine_stages_becomes_one_with_labels_and_six() {
        let dir = tempfile::tempdir().expect("temp");
        let (id, projects) = demo(&dir).await;
        let own_dir = dir.path().join("ws").join(PROJECT_DIR);
        tokio::fs::create_dir_all(&own_dir).await.expect("folder");
        let stored = br#"{"project_id":"demo","cards":[
            {"id":"a","title":"A","card_type":"feature","stage":"test_design",
             "approved_gates":["spec","plan"]},
            {"id":"b","title":"B","card_type":"hotfix","card_size":"large","stage":"verdict",
             "approved_gates":["spec"],"label_ids":["mine"]},
            {"id":"c","title":"C","card_type":"bug","stage":"prompts"}]}"#;
        tokio::fs::write(own_dir.join(BOARD_FILE), stored).await.expect("write");
        let boards = repository(&dir, &projects);

        for saved in [false, true] {
            let board = boards.load(&id).await.expect("load");
            let card = |name: &str| board.card(&CardId::new(name).expect("id")).expect("card");
            assert_eq!(card("a").stage(), CardStage::Plan);
            assert!(card("a").label_ids().is_empty());
            assert_eq!(card("b").stage(), CardStage::Review);
            assert_eq!(card("b").label_ids(), ["mine", "card-type-hotfix"]);
            assert_eq!(card("b").overdue_gate(), None, "a hotfix had no plan to approve");
            assert_eq!(card("c").stage(), CardStage::Tasks);
            assert_eq!(card("c").overdue_gate(), Some(HumanGate::Spec), "nobody decided it");
            if !saved {
                boards.edit(&id).await.expect("edit").save().await.expect("save");
            }
        }
        let board = std::fs::read_to_string(own_dir.join(BOARD_FILE)).expect("board");
        assert!(!board.contains("card_type") && !board.contains("verdict"), "{board}");
        let labels = std::fs::read_to_string(own_dir.join(LABELS_FILE)).expect("labels");
        assert!(labels.contains("card-type-bug") && labels.contains("card-type-hotfix"));
        assert!(!labels.contains("feature"));
    }
}
