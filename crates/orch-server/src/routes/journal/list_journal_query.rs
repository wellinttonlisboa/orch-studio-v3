//! Parses list-journal HTTP query strings.

use orch_application::shared::ports::PortError;

/// Raw list-journal query parameters after HTTP decoding.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ListJournalQuery {
    /// Substring search.
    pub search: Option<String>,
    /// Project id filters.
    pub project_ids: Vec<String>,
    /// Card id filters.
    pub card_ids: Vec<String>,
    /// Actor kind filter token.
    pub actor_kind: Option<String>,
    /// Source tokens.
    pub sources: Vec<String>,
    /// CLI provider filter.
    pub cli_provider: Option<String>,
    /// Agent profile id filter.
    pub agent_profile_id: Option<String>,
    /// Journey stage filter token.
    pub stage: Option<String>,
    /// Rolling window token.
    pub window: Option<String>,
    /// Anchor Unix ms for window filtering.
    pub now_unix_ms: Option<i64>,
    /// Sort token.
    pub sort: Option<String>,
    /// Page size.
    pub limit: Option<usize>,
    /// Offset.
    pub offset: Option<usize>,
}

/// Parses a raw query string (without leading `?`).
pub fn parse_list_journal_query(raw: &str) -> Result<ListJournalQuery, PortError> {
    let mut query = ListJournalQuery::default();
    for (key, value) in form_urlencoded::parse(raw.as_bytes()) {
        let value = value.into_owned();
        if value.is_empty() {
            continue;
        }
        match key.as_ref() {
            "search" => query.search = Some(value),
            "project_ids" => query.project_ids.extend(split_values(&value)),
            "card_ids" => query.card_ids.extend(split_values(&value)),
            "actor_kind" => query.actor_kind = Some(value),
            "sources" => query.sources.extend(split_values(&value)),
            "cli_provider" => query.cli_provider = Some(value),
            "agent_profile_id" => query.agent_profile_id = Some(value),
            "stage" => query.stage = Some(value),
            "window" => query.window = Some(value),
            "now_unix_ms" => {
                query.now_unix_ms = Some(
                    value
                        .parse::<i64>()
                        .map_err(|_| PortError::invalid("request.invalid_value", "now_unix_ms"))?,
                );
            }
            "sort" => query.sort = Some(value),
            "limit" => {
                query.limit = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| PortError::invalid("request.invalid_value", "limit"))?,
                );
            }
            "offset" => {
                query.offset = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| PortError::invalid("request.invalid_value", "offset"))?,
                );
            }
            _ => {}
        }
    }
    Ok(query)
}

fn split_values(raw: &str) -> Vec<String> {
    if raw.contains(',') {
        raw.split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(ToOwned::to_owned)
            .collect()
    } else {
        vec![raw.to_owned()]
    }
}

#[cfg(test)]
mod tests {
    use super::{ListJournalQuery, parse_list_journal_query};

    #[test]
    fn parses_single_repeated_and_comma_separated_values() {
        let query = parse_list_journal_query(
            "project_ids=proj-1&project_ids=proj-2&sources=agent,terminal&limit=5",
        )
        .expect("parse");
        assert_eq!(
            query,
            ListJournalQuery {
                project_ids: vec!["proj-1".into(), "proj-2".into()],
                sources: vec!["agent".into(), "terminal".into()],
                limit: Some(5),
                ..ListJournalQuery::default()
            }
        );
    }

    #[test]
    fn parses_scalar_project_id() {
        let query = parse_list_journal_query("project_ids=proj-1").expect("parse");
        assert_eq!(query.project_ids, vec!["proj-1".to_owned()]);
    }
}
