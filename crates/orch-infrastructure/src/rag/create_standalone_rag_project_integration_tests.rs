//! End-to-end test for standalone RAG project creation.

use std::sync::Arc;

use crate::git::CliGitWorkspaceInspector;
use crate::project::FsProjectInitializer;
use crate::project::LocalProjectWorkspace;
use crate::project::persistence::SqliteProjectRepository;
use crate::rag::FileRagRepository;
use crate::rag::FsStandaloneRagProjectWorkspace;
use crate::shared::database::Database;
use crate::system::SystemClock;
use orch_application::project::ports::ProjectInitializer;
use orch_application::rag::use_cases::{
    CreateStandaloneRagProjectHandler, CreateStandaloneRagProjectQuery,
};
use orch_domain::ProjectId;

#[tokio::test]
async fn creates_registered_project_with_rag_enabled() {
    let config_dir = tempfile::tempdir().expect("config dir");
    let parent = tempfile::tempdir().expect("parent");
    let folder_name = "my_knowledge_base";

    let projects: Arc<dyn orch_application::project::ports::ProjectRepository> =
        Arc::new(SqliteProjectRepository::new(Database::in_dir(config_dir.path())));
    let rag: Arc<dyn orch_application::rag::ports::RagRepository> =
        Arc::new(FileRagRepository::new(Arc::clone(&projects)));
    let workspace = LocalProjectWorkspace;
    let standalone = FsStandaloneRagProjectWorkspace;
    let git_inspector: Arc<dyn orch_application::git::ports::GitWorkspaceInspector> =
        Arc::new(CliGitWorkspaceInspector);
    let initializer = FsProjectInitializer::new(Arc::clone(&git_inspector));
    let initializer: &dyn ProjectInitializer = &initializer;

    let clock = SystemClock;
    let out = CreateStandaloneRagProjectHandler::new(
        projects.as_ref(),
        &workspace,
        &standalone,
        initializer,
        rag.as_ref(),
        &clock,
    )
    .handle(CreateStandaloneRagProjectQuery {
        parent_path: parent.path().to_string_lossy().into_owned(),
        folder_name: folder_name.to_owned(),
        display_name: Some("Knowledge".to_owned()),
        init_git: false,
    })
    .await
    .expect("create standalone rag project");

    let project_root = parent.path().join(folder_name);
    assert!(project_root.is_dir());
    assert!(project_root.join(".orch-v3").is_dir());

    let id = ProjectId::new("my_knowledge_base").expect("id");
    let stored = projects.find_by_id(&id).await.expect("find").expect("registered");
    assert_eq!(stored.id().as_str(), out.project.id().as_str());

    let rag_config = rag.get_config(&id).await.expect("rag config");
    assert!(rag_config.enabled());
    assert!(out.rag_config.enabled());
}
