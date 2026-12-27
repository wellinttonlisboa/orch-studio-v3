use std::sync::Arc;

use application::board::ports::LabelGroupRepository;
use application::project::ports::{ProjectRepository, TrustedCommands};
use application::stage_hook::ports::StageHookRepository;
use application::verification::ports::VerificationGateRepository;
use domain::{DisplayName, Project, ProjectId, ProjectPath};

use super::persistence::SqliteProjectRepository;
use super::{ProjectFiles, SqliteTrustedCommands, move_team_settings};
use crate::board::SharedLabelGroupRepository;
use crate::shared::database::Database;
use crate::stage_hook::SharedStageHookRepository;
use crate::verification::FileVerificationGateRepository;

const ROWS: &str = r##"
INSERT INTO stage_hooks VALUES ('h', 'demo', 'implement', 'pre_stage', 'Own', 'make a', 9, 1, 0);
INSERT INTO stage_hooks VALUES ('g', NULL, 'implement', 'pre_stage', 'General', 'make g', 9, 0, 1);
INSERT INTO verification_gates
    VALUES ('v', 'demo', 'review', 'Tests', 'make t', 3, 2, 30, 1, 1, '["clean"]');
INSERT INTO label_groups (id, name, project_id, ordinal, labels_json)
    VALUES ('l', 'Area', 'demo', 1, '[{"id":"a","name":"Web","swatch":"#112233"}]');
"##;

#[tokio::test]
async fn what_was_in_the_database_goes_to_the_folder_of_the_project_and_still_runs() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path().join("demo");
    std::fs::create_dir_all(&root).expect("root");
    let database = Database::in_dir(&dir.path().join("config"));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::new(database.clone()));
    let id = ProjectId::new("demo").expect("id");
    let project = Project::with_default_catalog(
        id.clone(),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(root.display().to_string()).expect("path"),
    );
    projects.save(&project.expect("project")).await.expect("save");
    database.open().expect("open").execute_batch(ROWS).expect("rows");
    let files = ProjectFiles::new(Arc::clone(&projects));
    let trusted: Arc<dyn TrustedCommands> = Arc::new(SqliteTrustedCommands::new(database.clone()));
    let left = || {
        let conn = database.open().expect("open");
        let sql = "SELECT count(*) FROM stage_hooks WHERE project_id = 'demo'";
        conn.query_row(sql, [], |row| row.get::<_, u32>(0)).expect("count")
    };

    // Without the folder of the app nothing is written to the repository.
    move_team_settings(&database, &*projects, &files, &*trusted).await.expect("move");
    assert!(left() == 1 && !root.join(".code").exists());

    std::fs::create_dir(root.join(".code")).expect("prepare");
    move_team_settings(&database, &*projects, &files, &*trusted).await.expect("move");
    assert_eq!(left(), 0);
    let hooks =
        SharedStageHookRepository::new(database.clone(), files.clone(), Arc::clone(&trusted));
    let hooks = hooks.list(Some(&id), None, None).await.expect("hooks");
    let seen: Vec<_> =
        hooks.iter().map(|own| (own.name(), own.confirmed(), own.enabled())).collect();
    assert_eq!(seen, [("General", true, true), ("Own", true, false)]);
    let gates = FileVerificationGateRepository::new(files.clone(), Arc::clone(&trusted));
    let gates = gates.list(&id, None).await.expect("gates");
    assert!(gates[0].confirmed() && gates[0].rubric_criteria() == ["clean"]);
    let labels = SharedLabelGroupRepository::new(database.clone(), files.clone());
    let labels = labels.list_for_scope(Some(&id)).await.expect("labels");
    assert_eq!(labels[0].labels()[0].name(), "Web");
}
