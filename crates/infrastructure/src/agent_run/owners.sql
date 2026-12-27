-- A run belongs to a card or to a conversation.
ALTER TABLE agent_runs RENAME COLUMN card_id TO owner;
UPDATE agent_runs SET owner = 'card:' || owner;
