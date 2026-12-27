//! [`move_team_settings`].

use application::project::ports::{ProjectRepository, TrustedCommands};
use application::shared::ports::PortError;
use domain::ProjectId;
use rusqlite::Connection;
use serde_json::{Map, Value};
use tracing::{info, warn};

use super::ProjectFiles;
use crate::board::LABELS_FILE;
use crate::shared::database::Database;
use crate::stage_hook::STAGE_HOOKS_FILE;
use crate::verification::VERIFICATION_GATES_FILE;

/// Table, file, list inside of the file, and a row as the file has it.
const MOVED: [(&str, &str, &str, &str); 3] = [
    (
        "stage_hooks",
        STAGE_HOOKS_FILE,
        "hooks",
        "json_object('id', id, 'stage', stage, 'timing', timing, 'name', name, 'command', command,
            'timeout_secs', timeout_secs, 'fail_closed', json(iif(fail_closed, 'true', 'false')),
            'enabled', json(iif(enabled, 'true', 'false')))",
    ),
    (
        "verification_gates",
        VERIFICATION_GATES_FILE,
        "gates",
        "json_object('id', id, 'stage', stage, 'name', name, 'command', command,
            'max_attempts', max_attempts, 'no_progress_window', no_progress_window,
            'timeout_secs', timeout_secs, 'enabled', json(iif(enabled, 'true', 'false')),
            'blocking', json(iif(blocking, 'true', 'false')), 'rubric', json(rubric_json))",
    ),
    (
        "label_groups",
        LABELS_FILE,
        "groups",
        "json_object('id', id, 'name', name, 'ordinal', ordinal, 'labels', json(labels_json))",
    ),
];

/// Takes hooks, checks, and labels from the database, where they were, to the folder of each project.
///
/// What a person had there may already run. A project that was not prepared, or that
/// cannot be written, keeps them for the next time.
pub async fn move_team_settings(
    database: &Database,
    projects: &dyn ProjectRepository,
    files: &ProjectFiles,
    trusted: &dyn TrustedCommands,
) -> Result<(), PortError> {
    for project in projects.list().await? {
        for moved in MOVED {
            match move_table(database, project.id(), files, trusted, moved).await {
                Ok(0) | Err(PortError::Refused { code: "project.not_prepared", .. }) => {}
                Ok(rows) => info!(rows, file = moved.1, "settings moved to the project"),
                Err(error) => warn!(%error, file = moved.1, "settings stay in the database"),
            }
        }
    }
    Ok(())
}

async fn move_table(
    database: &Database,
    project_id: &ProjectId,
    files: &ProjectFiles,
    trusted: &dyn TrustedCommands,
    (table, file, list, row): (&'static str, &str, &str, &'static str),
) -> Result<usize, PortError> {
    let project = project_id.as_str().to_owned();
    let failed = move |e: rusqlite::Error| PortError::Repository(format!("{table}: {e}"));
    let select = format!("SELECT {row} FROM {table} WHERE project_id = ?1");
    let read = move |conn: &Connection| {
        let mut found = conn.prepare(&select)?;
        found.query_map([project], |row| row.get(0))?.collect::<Result<Vec<String>, _>>()
    };
    let rows = database.run(move |conn| read(conn).map_err(failed)).await?;
    let rows: Vec<Value> = rows
        .iter()
        .map(|row| serde_json::from_str(row))
        .collect::<Result<_, _>>()
        .map_err(|e| PortError::Repository(format!("{table}: {e}")))?;
    if rows.is_empty() {
        return Ok(0);
    }
    let commands: Vec<String> =
        rows.iter().filter_map(|own| own["command"].as_str().map(str::to_owned)).collect();
    let count = rows.len();
    files
        .change(project_id, file, |content: &mut Map<String, Value>| {
            let own = content.entry(list).or_insert_with(|| Value::Array(Vec::new()));
            let own = own
                .as_array_mut()
                .ok_or_else(|| PortError::Repository(format!("{list} is not a list")))?;
            for row in rows {
                // One with the same name is newer.
                if !own.iter().any(|known| known["id"] == row["id"]) {
                    own.push(row);
                }
            }
            Ok(())
        })
        .await?;
    for command in commands {
        trusted.trust(project_id, &command).await?;
    }
    let project = project_id.as_str().to_owned();
    let delete = format!("DELETE FROM {table} WHERE project_id = ?1");
    database.run(move |conn| conn.execute(&delete, [project]).map_err(failed)).await?;
    Ok(count)
}
