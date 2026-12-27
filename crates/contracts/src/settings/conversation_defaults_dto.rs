use application::settings::use_cases::GetConversationDefaultsOutput;
use domain::ConversationDefaults;
use serde::{Deserialize, Serialize};
use specta::Type;

/// How a conversation begins. A missing choice follows the next level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ConversationChoicesDto {
    /// Slug of the CLI. Without any, the last one that was used.
    pub provider: Option<String>,
    /// `read_only`, `approval_required`, or `workspace_write`.
    pub permission: Option<String>,
    /// `ask`, `always`, or `never`.
    pub separate_copy: Option<String>,
}

/// Choices of a level, and what comes out of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ConversationDefaultsDto {
    /// What was chosen there.
    pub own: ConversationChoicesDto,
    /// With the general choices below.
    pub in_effect: ConversationChoicesDto,
}

impl From<ConversationDefaults> for ConversationChoicesDto {
    fn from(value: ConversationDefaults) -> Self {
        Self {
            provider: value.provider.map(|own| own.as_str().to_owned()),
            permission: value.permission.map(|own| own.as_str().to_owned()),
            separate_copy: value.separate_copy.map(|own| own.as_str().to_owned()),
        }
    }
}

impl From<GetConversationDefaultsOutput> for ConversationDefaultsDto {
    fn from(value: GetConversationDefaultsOutput) -> Self {
        Self { own: value.own.into(), in_effect: value.in_effect.into() }
    }
}
