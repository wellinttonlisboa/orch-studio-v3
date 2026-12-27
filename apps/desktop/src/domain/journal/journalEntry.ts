import type { ActivityText } from "@/domain/journal/activityText";

/** Persisted journal row for terminal and agent activity. */
export interface JournalEntry {
  id: string;
  source: string;
  actorKind: string;
  actorName: string;
  commandOrTitle: ActivityText;
  workingDirectory: string;
  gitBranch: string | null;
  cliProvider: string | null;
  scope: string | null;
  projectId: string | null;
  cardId: string | null;
  terminalId: string | null;
  agentProfileId: string | null;
  stage: string | null;
  status: string;
  exitCode: number | null;
  durationMs: number | null;
  costUsd: number | null;
  costUsdMicros: number | null;
  inputTokens: number | null;
  outputTokens: number | null;
  cacheReadTokens: number | null;
  outputSummary: ActivityText | null;
  createdAtUnixMs: number;
}
