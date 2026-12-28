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
    body TEXT NOT NULL,
    -- The same words have the same mark, in every project.
    mark TEXT NOT NULL
);
-- What a model told about a text. It stays when the text only moves.
CREATE TABLE subjects (
    mark TEXT NOT NULL,
    reader TEXT NOT NULL,
    numbers BLOB NOT NULL,
    PRIMARY KEY (mark, reader)
);
-- What a CLI told that a person could also say about a text.
CREATE TABLE other_words (
    id INTEGER PRIMARY KEY,
    mark TEXT NOT NULL UNIQUE,
    said TEXT NOT NULL
);
CREATE INDEX pieces_by_mark ON pieces (mark);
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
CREATE VIRTUAL TABLE others USING fts5(
    said, content = 'other_words', content_rowid = 'id',
    tokenize = 'unicode61 remove_diacritics 2'
);
CREATE TRIGGER others_of_new AFTER INSERT ON other_words BEGIN
    INSERT INTO others (rowid, said) VALUES (new.id, new.said);
END;
CREATE TRIGGER others_of_gone AFTER DELETE ON other_words BEGIN
    INSERT INTO others (others, rowid, said) VALUES ('delete', old.id, old.said);
END;
