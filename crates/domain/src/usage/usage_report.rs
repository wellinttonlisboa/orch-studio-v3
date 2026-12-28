//! [`UsageReport`].

use super::{ModelPrice, UsageAmount, UsageGap, UsageKinds, UsageRecord, UsageWork};
use crate::agent_session::AgentSessionId;
use crate::board::{CardId, CardStage};
use crate::project::ProjectId;

/// A piece of the period, with what each CLI consumed in it.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageBucket {
    /// When it begins.
    pub starts_at_unix_ms: u64,
    /// Consumption by slug of the CLI.
    pub providers: Vec<(String, UsageAmount)>,
}

/// What a model consumed.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelUsage {
    /// Slug of the CLI.
    pub provider: String,
    /// None when the CLI did not tell it.
    pub model: Option<String>,
    /// What was consumed.
    pub amount: UsageAmount,
}

/// What a CLI consumed in the period, whether or not it is counted in the report.
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderUsage {
    /// Slug of the CLI.
    pub provider: String,
    /// What was consumed.
    pub amount: UsageAmount,
    /// When it worked for the last time.
    pub last_used_at_unix_ms: u64,
}

impl ProviderUsage {
    /// Sums the records by CLI, the largest cost first.
    pub fn of_each(
        records: &[UsageRecord],
        price_of: impl Fn(&str) -> Option<ModelPrice>,
    ) -> Vec<Self> {
        let mut amounts = Vec::new();
        for record in records {
            let amount = amount_of(record, &price_of, &mut Vec::new()).unwrap_or_default();
            add(&mut amounts, record.provider.clone(), &amount);
        }
        largest_first(&mut amounts);
        let last_of = |provider: &str| {
            let own = records.iter().filter(|own| own.provider == provider);
            own.map(|own| own.at_unix_ms).max().unwrap_or_default()
        };
        let sum = |(provider, amount): (String, UsageAmount)| Self {
            last_used_at_unix_ms: last_of(&provider),
            provider,
            amount,
        };
        amounts.into_iter().map(sum).collect()
    }
}

/// What was consumed in a project, or in folders of no project.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectUsage {
    /// None for the folders of no project.
    pub project_id: Option<ProjectId>,
    /// What was consumed.
    pub amount: UsageAmount,
    /// The part of the cost that was not made by this app.
    pub outside_usd: f64,
}

/// What was consumed in a period, seen from each side. Each list has the largest cost first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsageReport {
    /// Everything together.
    pub total: UsageAmount,
    /// The cost by what the tokens were for.
    pub kinds: UsageKinds,
    /// By piece of the period, in order.
    pub buckets: Vec<UsageBucket>,
    /// By card.
    pub cards: Vec<(CardId, UsageAmount)>,
    /// By conversation of the app.
    pub conversations: Vec<(AgentSessionId, UsageAmount)>,
    /// By stage of the cards.
    pub stages: Vec<(CardStage, UsageAmount)>,
    /// By model.
    pub models: Vec<ModelUsage>,
    /// By project.
    pub projects: Vec<ProjectUsage>,
    /// What is missing from the numbers.
    pub gaps: Vec<UsageGap>,
}

/// Adds to the entry of a key, which begins at zero.
fn add<K: PartialEq>(list: &mut Vec<(K, UsageAmount)>, key: K, amount: &UsageAmount) {
    if let Some((_, own)) = list.iter_mut().find(|(own, _)| *own == key) {
        own.add(amount);
    } else {
        list.push((key, *amount));
    }
}

fn largest_first<K>(list: &mut [(K, UsageAmount)]) {
    list.sort_by(|(_, left), (_, right)| {
        let tokens = || right.tokens.total().cmp(&left.tokens.total());
        right.cost_usd.total_cmp(&left.cost_usd).then_with(tokens)
    });
}

impl UsageReport {
    /// Sums the records. `starts` are the beginnings of each piece of the period, in order; what
    /// came before the first one is left out.
    pub fn new(
        records: &[UsageRecord],
        starts: &[u64],
        price_of: impl Fn(&str) -> Option<ModelPrice>,
    ) -> Self {
        let mut report = Self {
            buckets: starts
                .iter()
                .map(|start| UsageBucket { starts_at_unix_ms: *start, providers: Vec::new() })
                .collect(),
            ..Self::default()
        };
        let mut models = Vec::new();
        let mut projects = Vec::new();
        let mut outside = Vec::new();
        let mut silent: Vec<(String, u32)> = Vec::new();
        let mut unpriced: Vec<(String, u64)> = Vec::new();
        for record in records {
            let Some(place) = starts.iter().rposition(|start| *start <= record.at_unix_ms) else {
                continue;
            };
            if record.tokens.is_none() || !record.is_final {
                match silent.iter_mut().find(|(own, _)| *own == record.provider) {
                    Some((_, runs)) => *runs += 1,
                    None => silent.push((record.provider.clone(), 1)),
                }
            }
            let Some(amount) = amount_of(record, &price_of, &mut unpriced) else { continue };
            report.total.add(&amount);
            let price = record.model.as_deref().and_then(&price_of);
            report.kinds.add(&UsageKinds::of(amount.cost_usd, &amount.tokens, price));
            add(&mut report.buckets[place].providers, record.provider.clone(), &amount);
            add(&mut models, (record.provider.clone(), record.model.clone()), &amount);
            add(&mut projects, record.project_id.clone(), &amount);
            match &record.work {
                UsageWork::Card(card, stage) => {
                    add(&mut report.cards, card.clone(), &amount);
                    if let Some(stage) = stage {
                        add(&mut report.stages, *stage, &amount);
                    }
                }
                UsageWork::Conversation(id) => {
                    add(&mut report.conversations, id.clone(), &amount);
                }
                UsageWork::Outside => add(&mut outside, record.project_id.clone(), &amount),
            }
        }
        largest_first(&mut report.cards);
        largest_first(&mut report.conversations);
        largest_first(&mut report.stages);
        largest_first(&mut models);
        largest_first(&mut projects);
        let model = |((provider, model), amount)| ModelUsage { provider, model, amount };
        report.models = models.into_iter().map(model).collect();
        report.projects = projects
            .into_iter()
            .map(|(project_id, amount)| ProjectUsage {
                outside_usd: outside
                    .iter()
                    .find(|(own, _)| *own == project_id)
                    .map_or(0.0, |(_, own)| own.cost_usd),
                project_id,
                amount,
            })
            .collect();
        let runs = silent.into_iter();
        let runs = runs.map(|(provider, runs)| UsageGap::SilentRuns { provider, runs });
        let prices = unpriced.into_iter();
        let prices = prices.map(|(model, tokens)| UsageGap::UnknownPrice { model, tokens });
        report.gaps = runs.chain(prices).collect();
        report
    }
}

fn amount_of(
    record: &UsageRecord,
    price_of: impl Fn(&str) -> Option<ModelPrice>,
    unpriced: &mut Vec<(String, u64)>,
) -> Option<UsageAmount> {
    if record.tokens.is_none() && record.told_cost_usd.is_none() {
        return None;
    }
    let tokens = record.tokens.unwrap_or_default();
    let price = record.model.as_deref().and_then(price_of);
    let cost = record.told_cost_usd.or_else(|| price.map(|own| own.cost(&tokens)));
    if cost.is_none() && tokens.total() > 0 {
        let model = record.model.clone().unwrap_or_default();
        match unpriced.iter_mut().find(|(own, _)| *own == model) {
            Some((_, count)) => *count = count.saturating_add(tokens.total()),
            None => unpriced.push((model, tokens.total())),
        }
    }
    Some(UsageAmount {
        tokens,
        cost_usd: cost.unwrap_or_default(),
        saved_usd: price.map_or(0.0, |own| own.saved(&tokens)),
    })
}
