//! HTTP routes: every path starts with `/api` and is written out in its context.

pub mod api_error;

mod activity;
mod agent_profiles;
mod agent_runs;
mod agent_sessions;
mod agent_updates;
mod agents;
mod attachments;
mod automations;
mod board;
mod card_follow_ups;
mod card_git;
mod card_orchestration;
mod card_review_notes;
mod card_worktree;
mod closing;
mod copy_merge;
mod devices;
mod doctor;
mod flow;
mod git;
mod global_skills;
mod health;
mod index;
mod initiatives;
mod issues;
mod journal;
mod knowledge;
mod labels;
mod mcp;
mod merge_requests;
mod message_queue;
mod notifications;
mod overview;
mod permissions;
mod project_actions;
mod project_files;
mod project_init;
mod project_workspaces;
mod projects;
mod provider_models;
mod quality;
mod registry;
mod request_queue;
mod sdd;
mod session_durable;
mod settings;
mod skills;
mod sprints;
mod stage_agents;
mod stage_hooks;
mod support_bundle;
mod terminal_command;
mod terminals;
mod usage;
mod vault;
mod verification;
mod worktree_policy;

use axum::Router;
use axum::middleware;
use tower_http::trace::TraceLayer;

use crate::api_access::{api_access_middleware, cors_layer};
use crate::state::AppState;

/// Builds the API router.
pub fn router(state: AppState) -> Router {
    let cors = cors_layer(&state.access_policy);

    Router::new()
        .merge(health::routes())
        .merge(agents::routes())
        .merge(agent_updates::routes())
        .merge(agent_profiles::routes())
        .merge(provider_models::routes())
        .merge(usage::routes())
        .merge(projects::routes())
        .merge(doctor::routes())
        .merge(flow::routes())
        .merge(project_init::routes())
        .merge(git::routes())
        .merge(project_files::routes())
        .merge(agent_runs::routes())
        .merge(agent_sessions::routes())
        .merge(board::routes())
        .merge(labels::routes())
        .merge(issues::routes())
        .merge(merge_requests::routes())
        .merge(message_queue::routes())
        .merge(card_orchestration::routes())
        .merge(card_follow_ups::routes())
        .merge(card_review_notes::routes())
        .merge(sdd::routes())
        .merge(session_durable::routes())
        .merge(copy_merge::routes())
        .merge(sprints::routes())
        .merge(stage_agents::routes())
        .merge(knowledge::routes())
        .merge(mcp::routes())
        .merge(settings::routes())
        .merge(skills::routes())
        .merge(global_skills::routes())
        .merge(quality::routes())
        .merge(registry::routes())
        .merge(project_workspaces::routes())
        .merge(initiatives::routes())
        .merge(closing::routes())
        .merge(activity::routes())
        .merge(terminal_command::routes())
        .merge(terminals::routes())
        .merge(journal::routes())
        .merge(index::routes())
        .merge(devices::routes())
        .merge(notifications::routes())
        .merge(overview::routes())
        .merge(request_queue::routes())
        .merge(permissions::routes())
        .merge(vault::routes())
        .merge(worktree_policy::routes())
        .merge(card_worktree::routes())
        .merge(card_git::routes())
        .merge(verification::routes())
        .merge(stage_hooks::routes())
        .merge(project_actions::routes())
        .merge(attachments::routes())
        .merge(automations::routes())
        .merge(support_bundle::routes())
        .layer(middleware::from_fn_with_state(state.clone(), api_access_middleware))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
