//! Settings and developer profile bounded context.

mod app_settings;
mod attention_choices;
mod attention_preferences;
mod conversation_defaults;
mod developer_profile;
mod error;
mod language_preference;
mod shortcut_overrides;
mod theme_preference;
mod usage_privacy_settings;

pub use app_settings::AppSettings;
pub use attention_choices::AttentionChoices;
pub use attention_preferences::AttentionPreferences;
pub use conversation_defaults::{ConversationDefaults, SeparateCopy};
pub use developer_profile::DeveloperProfile;
pub use error::SettingsError;
pub use language_preference::LanguagePreference;
pub use shortcut_overrides::{SHORTCUT_ACTION_IDS, ShortcutOverrides};
pub use theme_preference::ThemePreference;
pub use usage_privacy_settings::{
    CliHistoryPermission, DEFAULT_QUOTA_POLL_INTERVAL_SECS, UsagePrivacySettings,
};
