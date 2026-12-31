CREATE TABLE initiatives (
    id TEXT PRIMARY KEY NOT NULL,
    sequence INTEGER NOT NULL,
    payload TEXT NOT NULL
);
CREATE INDEX idx_initiatives_sequence ON initiatives(sequence);
