//! Loads persisted attention notification and shortcut override settings.

mod handler;
mod output;
mod query;

pub use handler::GetAttentionAndShortcutSettingsHandler;
pub use output::GetAttentionAndShortcutSettingsOutput;
pub use query::GetAttentionAndShortcutSettingsQuery;
