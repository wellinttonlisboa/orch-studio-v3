CREATE TABLE sources (
    project_id TEXT NOT NULL,
    source TEXT NOT NULL,
    place TEXT NOT NULL,
    stamp TEXT NOT NULL,
    PRIMARY KEY (project_id, source, place)
);
CREATE TABLE pieces (
    id INTEGER PRIMARY KEY,
    project_id TEXT NOT NULL,
    source TEXT NOT NULL,
    place TEXT NOT NULL,
    heading TEXT NOT NULL,
    body TEXT NOT NULL
);
CREATE INDEX pieces_of_source ON pieces (project_id, source, place);
-- The words live beside the text, and not twice.
CREATE VIRTUAL TABLE words USING fts5(
    heading, body, content = 'pieces', content_rowid = 'id',
    tokenize = 'unicode61 remove_diacritics 2'
);
CREATE TRIGGER words_of_new AFTER INSERT ON pieces BEGIN
    INSERT INTO words (rowid, heading, body) VALUES (new.id, new.heading, new.body);
END;
CREATE TRIGGER words_of_gone AFTER DELETE ON pieces BEGIN
    INSERT INTO words (words, rowid, heading, body) VALUES ('delete', old.id, old.heading, old.body);
END;
