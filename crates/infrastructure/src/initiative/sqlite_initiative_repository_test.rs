use application::initiative::ports::InitiativeRepository;
use domain::{Initiative, InitiativeId, InitiativeTitle};

use super::SqliteInitiativeRepository;
use crate::shared::database::Database;

#[tokio::test]
async fn an_initiative_survives_a_restart() {
    let dir = tempfile::tempdir().expect("temp");
    let database = Database::in_dir(dir.path());
    let repo = SqliteInitiativeRepository::new(database);
    let initiative = Initiative::create(
        InitiativeId::from_sequence(1).expect("id"),
        InitiativeTitle::new("Pix").expect("title"),
        "sansys",
        vec!["sansys-shared".into(), "sansys-pay".into()],
        "Add Pix",
        "claude_code",
        1,
    )
    .expect("initiative");
    repo.save(&initiative).await.expect("save");
    let again = SqliteInitiativeRepository::new(Database::in_dir(dir.path()));
    let found = again
        .find(&InitiativeId::from_sequence(1).expect("id"))
        .await
        .expect("find")
        .expect("present");
    assert_eq!(found.title(), "Pix");
    assert_eq!(again.next_sequence().await.expect("seq"), 2);
}
