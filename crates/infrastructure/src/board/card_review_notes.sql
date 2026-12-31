-- Inline review notes of a card worktree.
CREATE TABLE card_review_notes (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    card_id TEXT NOT NULL,
    path TEXT NOT NULL,
    line INTEGER NOT NULL,
    content TEXT NOT NULL,
    resolved INTEGER NOT NULL
);
CREATE INDEX card_review_notes_of_card ON card_review_notes (project_id, card_id);
