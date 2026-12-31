/** A message that waits for the agent of a card. */
export type CardFollowUp = {
  id: string;
  content: string;
  providerSlug: string;
  modelId: string | null;
  reasoningEffort: string | null;
};

/** What a person writes for the agent of a card. */
export type QueueCardFollowUpInput = {
  content: string;
  providerSlug: string;
  modelId: string | null;
  reasoningEffort: string | null;
};
