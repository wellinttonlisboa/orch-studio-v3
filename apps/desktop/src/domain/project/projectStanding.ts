import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import type { AttentionItem } from "@/domain/notifications/attentionItem";

/** What happens in a project now. */
export type ProjectStanding = {
  /** What stands still until the person does something, newest first. */
  waiting: AttentionItem[];
  working: WorkingAgent[];
};
