//! Settings DTOs.

mod app_settings_dto;
mod attention_shortcut_settings_dto;
mod support_bundle_dto;

pub use app_settings_dto::AppSettingsDto;
pub use attention_shortcut_settings_dto::{
    AttentionShortcutSettingsDto, UpdateAttentionShortcutSettingsBody,
};
pub use support_bundle_dto::SupportBundleDto;
