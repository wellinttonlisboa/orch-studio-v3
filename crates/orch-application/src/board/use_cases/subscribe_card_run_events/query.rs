//! Query for subscribing to a card run event stream.

/// Opens a live event stream for a run on a card.
pub struct SubscribeCardRunEventsQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
}
