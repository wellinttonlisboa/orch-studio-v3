use application::usage::use_cases::GetUsageReportOutput;
use domain::{UsageAmount, UsageReport};
use serde::Serialize;
use specta::Type;

use super::{CliHistoryDto, UsageAmountDto, UsageGapDto, UsageKindDto};

/// Consumption of one CLI, card, conversation or stage.
#[derive(Debug, Clone, Serialize, Type)]
pub struct NamedUsageDto {
    /// Slug or id.
    pub id: String,
    /// What was consumed.
    pub amount: UsageAmountDto,
}

/// Consumption of a CLI, counted in the report or not.
#[derive(Debug, Clone, Serialize, Type)]
pub struct ProviderUsageDto {
    /// Slug of the CLI.
    pub id: String,
    /// What was consumed.
    pub amount: UsageAmountDto,
    /// When it worked for the last time in the period.
    #[specta(type = f64)]
    pub last_used_at_unix_ms: u64,
}

/// A day or an hour of the period.
#[derive(Debug, Clone, Serialize, Type)]
pub struct UsageBucketDto {
    /// When it begins.
    #[specta(type = f64)]
    pub starts_at_unix_ms: u64,
    /// By CLI. Empty when nothing was consumed.
    pub providers: Vec<NamedUsageDto>,
}

/// Consumption of a model.
#[derive(Debug, Clone, Serialize, Type)]
pub struct ModelUsageDto {
    /// Slug of the CLI.
    pub provider: String,
    /// None when the CLI did not tell it.
    pub model: Option<String>,
    /// What was consumed.
    pub amount: UsageAmountDto,
}

/// Consumption of a project.
#[derive(Debug, Clone, Serialize, Type)]
pub struct ProjectUsageDto {
    /// None for the folders of no project.
    pub project_id: Option<String>,
    /// None when the project is not on the list anymore.
    pub name: Option<String>,
    /// What was consumed.
    pub amount: UsageAmountDto,
    /// The part of the cost that was not made by this app, in US dollars.
    pub outside_usd: f64,
}

/// What was consumed in a period. Each list has the largest cost first.
#[derive(Debug, Clone, Serialize, Type)]
pub struct UsageReportDto {
    /// Everything together.
    pub total: UsageAmountDto,
    /// By what the tokens were for.
    pub kinds: Vec<UsageKindDto>,
    /// Every CLI with something in the period, also the ones that were left out.
    pub providers: Vec<ProviderUsageDto>,
    /// By day or by hour, in order.
    pub buckets: Vec<UsageBucketDto>,
    /// By card.
    pub cards: Vec<NamedUsageDto>,
    /// By conversation of the app.
    pub conversations: Vec<NamedUsageDto>,
    /// By stage of the cards.
    pub stages: Vec<NamedUsageDto>,
    /// By model.
    pub models: Vec<ModelUsageDto>,
    /// By project.
    pub projects: Vec<ProjectUsageDto>,
    /// What is missing from the numbers.
    pub gaps: Vec<UsageGapDto>,
    /// Day of the prices of the estimate, as `YYYY-MM-DD`.
    pub prices_taken_on: String,
    /// What was read of the history of the CLIs.
    pub history: CliHistoryDto,
}

fn named<'a>(list: impl Iterator<Item = (&'a str, &'a UsageAmount)>) -> Vec<NamedUsageDto> {
    list.map(|(id, amount)| NamedUsageDto { id: id.to_owned(), amount: amount.into() }).collect()
}

impl From<&GetUsageReportOutput> for UsageReportDto {
    fn from(value: &GetUsageReportOutput) -> Self {
        let UsageReport {
            total,
            kinds,
            buckets,
            cards,
            conversations,
            stages,
            models,
            projects,
            gaps,
        } = &value.report;
        let name_of = |id: &str| {
            let own = value.projects.iter().find(|own| own.id().as_str() == id);
            own.map(|own| own.display_name().as_str().to_owned())
        };
        Self {
            total: total.into(),
            kinds: UsageKindDto::all(&total.tokens, kinds),
            providers: value
                .providers
                .iter()
                .map(|own| ProviderUsageDto {
                    id: own.provider.clone(),
                    amount: (&own.amount).into(),
                    last_used_at_unix_ms: own.last_used_at_unix_ms,
                })
                .collect(),
            buckets: buckets
                .iter()
                .map(|bucket| UsageBucketDto {
                    starts_at_unix_ms: bucket.starts_at_unix_ms,
                    providers: named(bucket.providers.iter().map(|(id, own)| (id.as_str(), own))),
                })
                .collect(),
            cards: named(cards.iter().map(|(id, own)| (id.as_str(), own))),
            conversations: named(conversations.iter().map(|(id, own)| (id.as_str(), own))),
            stages: named(stages.iter().map(|(stage, own)| (stage.as_str(), own))),
            models: models
                .iter()
                .map(|own| ModelUsageDto {
                    provider: own.provider.clone(),
                    model: own.model.clone(),
                    amount: (&own.amount).into(),
                })
                .collect(),
            projects: projects
                .iter()
                .map(|own| ProjectUsageDto {
                    project_id: own.project_id.as_ref().map(|id| id.as_str().to_owned()),
                    name: own.project_id.as_ref().and_then(|id| name_of(id.as_str())),
                    amount: (&own.amount).into(),
                    outside_usd: own.outside_usd,
                })
                .collect(),
            gaps: gaps.iter().map(UsageGapDto::from).collect(),
            prices_taken_on: value.prices_taken_on.clone(),
            history: CliHistoryDto::new(value.history, value.history_status.clone()),
        }
    }
}
