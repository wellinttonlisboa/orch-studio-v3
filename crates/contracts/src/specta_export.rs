//! Specta type collection for TypeScript bindings export.

use specta::Types;

use crate::activity::*;
use crate::agent::*;
use crate::agent_profile::*;
use crate::agent_run::*;
use crate::agent_session::*;
use crate::agent_update::*;
use crate::automations::*;
use crate::board::*;
use crate::card_git::*;
use crate::devices::*;
use crate::doctor::*;
use crate::flow::*;
use crate::git::*;
use crate::initiative::*;
use crate::issue::*;
use crate::journal::*;
use crate::knowledge::*;
use crate::mcp::*;
use crate::merge_request::*;
use crate::notifications::*;
use crate::overview::*;
use crate::permissions::*;
use crate::project::*;
use crate::project_action::*;
use crate::project_files::*;
use crate::quality::*;
use crate::read_model::*;
use crate::registry::*;
use crate::request_queue::*;
use crate::sdd::*;
use crate::settings::*;
use crate::skills::*;
use crate::sprints::*;
use crate::stage_hook::*;
use crate::system::*;
use crate::terminal::*;
use crate::usage::*;
use crate::vault::*;
use crate::verification::*;
use crate::workspace::*;
use crate::worktree::*;

/// Registers every `#[derive(Type)]` contract for `specta-typescript` export.
#[must_use]
pub fn type_collection() -> Types {
    let mut types = Types::default();
    register_exported_types(&mut types);
    types
}

include!(concat!(env!("OUT_DIR"), "/specta_type_regs.rs"));

fn register_exported_types(types: &mut Types) {
    specta_type_regs!(types);
}
