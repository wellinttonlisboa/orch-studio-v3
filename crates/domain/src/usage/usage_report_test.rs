use super::{
    ModelPrice, ProviderUsage, TokenCounts, UsageGap, UsageRecord, UsageReport, UsageWork,
};
use crate::agent_session::AgentSessionId;
use crate::board::{CardId, CardStage};
use crate::project::ProjectId;

const MILLION: u64 = 1_000_000;

fn price(model: &str) -> Option<ModelPrice> {
    (model == "known").then_some(ModelPrice {
        input: 4.0,
        output: 20.0,
        cached: 0.5,
        written: 5.0,
        written_long: 8.0,
    })
}

fn record(at_unix_ms: u64, model: &str, work: UsageWork) -> UsageRecord {
    UsageRecord {
        at_unix_ms,
        provider: "codex_cli".to_owned(),
        model: Some(model.to_owned()),
        project_id: Some(ProjectId::new("demo").expect("id")),
        work,
        tokens: Some(TokenCounts { input: MILLION, cached: 2 * MILLION, ..Default::default() }),
        told_cost_usd: None,
        is_final: true,
    }
}

fn card(id: &str) -> UsageWork {
    UsageWork::Card(CardId::new(id).expect("card"), Some(CardStage::Implement))
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[test]
fn what_was_consumed_is_seen_from_each_side() {
    let told = UsageRecord { told_cost_usd: Some(9.0), ..record(25, "known", card("b")) };
    let session = AgentSessionId::new("s").expect("id");
    let elsewhere = UsageRecord { project_id: None, ..record(12, "known", UsageWork::Outside) };
    let records = [
        record(5, "known", card("too-old")),
        record(10, "known", card("a")),
        told,
        record(26, "known", UsageWork::Conversation(session)),
        record(27, "known", UsageWork::Outside),
        elsewhere,
    ];
    let report = UsageReport::new(&records, &[10, 20], price);
    // Four by the price of 5 dollars, and one with the price that the CLI told.
    assert!(close(report.total.cost_usd, 29.0), "{report:?}");
    assert!(close(report.total.saved_usd, 35.0));
    // Four fifths of each cost are of the input, also of the one that was told.
    assert!(close(report.kinds.input, 23.2) && close(report.kinds.cached, 5.8));
    assert!(close(report.kinds.untold, 0.0));
    assert_eq!(report.total.tokens.total(), 15 * MILLION);
    let by_bucket: Vec<f64> =
        report.buckets.iter().map(|own| own.providers[0].1.cost_usd).collect();
    assert!(close(by_bucket[0], 10.0) && close(by_bucket[1], 19.0));
    assert_eq!(report.cards[0].0.as_str(), "b");
    assert_eq!(report.cards.len(), 2);
    assert!(close(report.stages[0].1.cost_usd, 14.0));
    assert_eq!(report.conversations.len(), 1);
    let (demo, other) = (&report.projects[0], &report.projects[1]);
    assert!(close(demo.amount.cost_usd, 24.0) && close(demo.outside_usd, 5.0));
    assert!(other.project_id.is_none() && close(other.outside_usd, 5.0));
    assert!(report.gaps.is_empty());
}

#[test]
fn what_is_missing_is_told() {
    let silent = UsageRecord { tokens: None, ..record(1, "known", card("a")) };
    let stopped = UsageRecord { is_final: false, ..record(1, "known", card("a")) };
    let new = record(1, "brand-new", card("a"));
    let report = UsageReport::new(&[silent, stopped, new.clone(), new], &[0], price);
    assert_eq!(
        report.gaps,
        [
            UsageGap::SilentRuns { provider: "codex_cli".to_owned(), runs: 2 },
            UsageGap::UnknownPrice { model: "brand-new".to_owned(), tokens: 6 * MILLION },
        ]
    );
    assert!(close(report.total.cost_usd, 5.0));
    assert_eq!(report.total.tokens.total(), 9 * MILLION);
}

#[test]
fn each_cli_tells_its_amount_and_its_last_use() {
    let of = |provider: &str, own| UsageRecord { provider: provider.to_owned(), ..own };
    let silent = UsageRecord { tokens: None, ..record(9, "known", UsageWork::Outside) };
    let records = [
        of("kiro", silent),
        of("claude_code", record(20, "known", UsageWork::Outside)),
        of("claude_code", record(10, "known", card("a"))),
    ];
    let clis = ProviderUsage::of_each(&records, price);
    let told: Vec<_> = clis.iter().map(|own| (&*own.provider, own.last_used_at_unix_ms)).collect();
    assert_eq!(told, [("claude_code", 20), ("kiro", 9)]);
    assert!(close(clis[0].amount.cost_usd, 10.0) && close(clis[1].amount.cost_usd, 0.0));
}
