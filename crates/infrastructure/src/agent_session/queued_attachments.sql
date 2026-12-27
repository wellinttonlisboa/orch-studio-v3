-- What the person attached to a message that waits, as JSON.
ALTER TABLE queued_messages ADD COLUMN attachments TEXT NOT NULL DEFAULT '[]';
