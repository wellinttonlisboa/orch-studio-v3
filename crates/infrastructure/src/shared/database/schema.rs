//! Versions of the database.

/// Tables of each context, by the version that created them. Never change an entry that was
/// released: add one.
pub(super) const VERSIONS: [&[&str]; 22] = [
    &[
        include_str!("records.sql"),
        include_str!("../../agent_profile/schema.sql"),
        include_str!("../../agent_session/schema.sql"),
        include_str!("../../automations/schema.sql"),
        include_str!("../../board/schema.sql"),
        include_str!("../../journal/schema.sql"),
        include_str!("../../permissions/schema.sql"),
        include_str!("../../stage_hook/schema.sql"),
        include_str!("../../vault/schema.sql"),
        include_str!("../../verification/schema.sql"),
    ],
    &[include_str!("../../agent_run/schema.sql")],
    &[
        include_str!("../../agent_run/owners.sql"),
        // Settings of a conversation that nothing read.
        "DROP TABLE session_behavior;",
    ],
    &[include_str!("../../agent_run/keeper.sql")],
    // Nothing ever sent a push.
    &["DELETE FROM records WHERE kind = 'push_subscription';"],
    &[include_str!("../../agent_profile/described_by_the_app.sql")],
    &[include_str!("../../agent_run/pieces.sql"), include_str!("../../journal/ages.sql")],
    &[include_str!("../../automations/confirmed_routines.sql")],
    &[include_str!("../../usage/schema.sql")],
    &[include_str!("../../project/trusted_commands.sql")],
    &[include_str!("../../agent_session/queue.sql")],
    &[include_str!("../../agent_session/queued_attachments.sql")],
    &[include_str!("../../knowledge/schema.sql")],
    &[include_str!("../../knowledge/proposals.sql")],
    &[include_str!("../../knowledge/unanswered.sql")],
    &[include_str!("../../board/six_stages.sql")],
    &[include_str!("../../request_queue/schema.sql")],
    &[include_str!("../../request_queue/choice.sql")],
    &[include_str!("../../activity/schema.sql")],
    &[include_str!("../../initiative/schema.sql")],
    &[include_str!("../../board/card_follow_ups.sql")],
    &[include_str!("../../board/card_review_notes.sql")],
];
