-- Messages that a person wrote for the agent of a card while it worked.
CREATE TABLE card_follow_ups (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    card_id TEXT NOT NULL,
    place INTEGER NOT NULL,
    provider TEXT NOT NULL,
    model_id TEXT,
    reasoning_effort TEXT,
    content TEXT NOT NULL
);
CREATE INDEX card_follow_ups_of_card ON card_follow_ups (project_id, card_id, place);
