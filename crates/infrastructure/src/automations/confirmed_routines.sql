-- Routines never ran by themselves before this version. The ones that exist, and the ones that come
-- from earlier storage, wait for a person to say so.
ALTER TABLE scheduled_routines ADD COLUMN confirmed INTEGER NOT NULL DEFAULT 0;
