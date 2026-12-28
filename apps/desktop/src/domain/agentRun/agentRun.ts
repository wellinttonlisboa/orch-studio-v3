import type { ContextWindow } from "@/domain/agentRun/contextWindow";

export type AgentRunStatus = "idle" | "running" | "completed" | "failed" | "stopped";

/** A run and where it stands. */
export interface AgentRunSnapshot {
  id: string;
  /** Null in a conversation, as is the stage. */
  cardId: string | null;
  stage: string | null;
  providerSlug: string;
  status: AgentRunStatus;
  /** Whether a person may answer while the agent works. */
  takesAnswers: boolean;
  /** Whether the agent stands still until a person answers. */
  waitsForPerson: boolean;
  startedAtUnixMs: number;
  finishedAtUnixMs: number | null;
}

/** Why a run failed: a code to translate, and the name or number it mentions. */
export interface AgentRunFailure {
  code: string;
  subject: string;
}

/** What a CLI does not tell is null, never zero. */
export interface AgentUsage {
  inputTokens: number | null;
  cachedInputTokens: number | null;
  outputTokens: number | null;
  reasoningTokens: number | null;
  costUsd: number | null;
  coverage: "complete" | "partial" | "unavailable";
}

export type AgentItemState = "in_progress" | "completed" | "failed" | "declined" | "interrupted";

export interface PlanStep {
  text: string;
  state: "pending" | "in_progress" | "completed";
}

export interface DiffLine {
  kind: "context" | "added" | "removed";
  number: number | null;
  text: string;
}

export interface FileChange {
  path: string;
  kind: "created" | "modified" | "deleted";
  added: number | null;
  removed: number | null;
  /** Empty when the CLI does not tell them. */
  lines: DiffLine[];
}

export type AgentItemKind =
  | { type: "message"; text: string }
  | { type: "reasoning"; text: string }
  | { type: "plan"; steps: PlanStep[] }
  | { type: "command"; command: string; exitCode: number | null }
  | { type: "file_change"; files: FileChange[] }
  | { type: "file_read"; path: string }
  | { type: "search"; query: string }
  | { type: "web"; query: string }
  | { type: "mcp_tool"; server: string; tool: string; query: string }
  | { type: "subagent"; task: string }
  | { type: "tool"; name: string; subject: string }
  | { type: "question"; texts: string[] }
  /** Tokens before and after, when told. */
  | { type: "context_compaction"; before: number | null; after: number | null }
  | { type: "error"; message: string }
  | { type: "unknown"; line: string };

/** What a permission for the whole run would allow. */
export type RunAllowance =
  | { type: "none" }
  | { type: "same_action" }
  | { type: "every_file_change" }
  /** Patterns as the CLI writes them. */
  | { type: "matching"; patterns: string[] };

export interface AskedQuestion {
  id: string;
  text: string;
  options: { label: string; description: string }[];
  picksMany: boolean;
}

export type AgentAsk =
  /** The reason is in the words of the agent, or empty. */
  | { type: "permission"; reason: string; forRun: RunAllowance }
  | { type: "questions"; questions: AskedQuestion[] };

export interface QuestionAnswer {
  questionId: string;
  /** Labels of the options picked, or what the person wrote. */
  words: string[];
}

export type AgentRequestAnswer =
  | { type: "allow_once" }
  | { type: "allow_for_run" }
  | { type: "deny" }
  | { type: "answer"; answers: QuestionAnswer[] }
  | { type: "leave_to_agent" };

/** What an agent asks a person in the middle of its work. */
export interface AgentRequest {
  ask: AgentAsk;
  askedAtUnixMs: number;
  /** Null while it waits. */
  answer: AgentRequestAnswer | null;
}

/** One thing an agent said or did. */
export interface AgentItem {
  id: string;
  parentId: string | null;
  kind: AgentItemKind;
  state: AgentItemState;
  output: string;
  /** What the agent asked before it went on. */
  request: AgentRequest | null;
  startedAtUnixMs: number;
  finishedAtUnixMs: number | null;
}

/** Whether the agent stands still until a person answers this. */
export function waitsForPerson(
  item: AgentItem,
): item is AgentItem & { request: AgentRequest & { answer: null } } {
  return item.state === "in_progress" && item.request !== null && item.request.answer === null;
}

/** A run and all that it did until now. */
export interface AgentRunOutput {
  run: AgentRunSnapshot;
  items: AgentItem[];
  usage: AgentUsage;
  /** Null when the CLI does not tell. */
  context: ContextWindow | null;
  /** Set when the plan of the person ran out. */
  limit: { resetsAtUnixMs: number | null } | null;
  model: string | null;
  /** The end of what the program wrote. */
  raw: string;
  failure: AgentRunFailure | null;
}

/** A run in a list. */
export interface AgentRunSummary {
  run: AgentRunSnapshot;
  usage: AgentUsage;
  context: ContextWindow | null;
  model: string | null;
  /** Things it did, words aside. */
  actions: number;
  changedFiles: number;
  failure: AgentRunFailure | null;
}

/** Adds up what some runs used. A number that no run told stays null. */
export function sumUsage(all: AgentUsage[]): AgentUsage {
  const total = (pick: (usage: AgentUsage) => number | null) => {
    const told = all.map(pick).filter((value) => value !== null);
    return told.length > 0 ? told.reduce((sum, value) => sum + value, 0) : null;
  };
  const covered = (coverage: AgentUsage["coverage"]) =>
    all.every((usage) => usage.coverage === coverage);
  return {
    inputTokens: total((usage) => usage.inputTokens),
    cachedInputTokens: total((usage) => usage.cachedInputTokens),
    outputTokens: total((usage) => usage.outputTokens),
    reasoningTokens: total((usage) => usage.reasoningTokens),
    costUsd: total((usage) => usage.costUsd),
    coverage: covered("unavailable") ? "unavailable" : covered("complete") ? "complete" : "partial",
  };
}

/** Events of a run that is happening. */
export type AgentRunEvent =
  /** Everything until now, replacing what was known. */
  | { kind: "output"; output: AgentRunOutput }
  | { kind: "status_changed"; status: AgentRunStatus }
  | { kind: "output_chunk"; stream: string; text: string }
  /** It replaces the item with the same id. */
  | { kind: "item"; item: AgentItem }
  | { kind: "usage"; usage: AgentUsage }
  | { kind: "context"; context: ContextWindow }
  | { kind: "limit"; limit: { resetsAtUnixMs: number | null } }
  | { kind: "model"; model: string }
  | { kind: "completed" }
  | { kind: "failed"; failure: AgentRunFailure }
  | { kind: "stopped" };

/** Whether nothing comes after this event. */
export function endsAgentRun(event: AgentRunEvent): boolean {
  return event.kind === "completed" || event.kind === "failed" || event.kind === "stopped";
}

/** Raw output kept on screen, in characters. */
const MAX_RAW = 300_000;

/** Takes the events of a run in. Without its first event nothing is known yet. */
export function followAgentRun(
  known: AgentRunOutput | null,
  events: AgentRunEvent[],
): AgentRunOutput | null {
  let output = known ? { ...known, items: [...known.items] } : null;
  for (const event of events) {
    if (event.kind === "output") {
      output = { ...event.output, items: [...event.output.items] };
    } else if (output) {
      take(output, event);
    }
  }
  return output;
}

function take(output: AgentRunOutput, event: Exclude<AgentRunEvent, { kind: "output" }>): void {
  switch (event.kind) {
    case "item": {
      const place = output.items.findLastIndex((item) => item.id === event.item.id);
      output.items.splice(place < 0 ? output.items.length : place, 1, event.item);
      break;
    }
    case "output_chunk":
      output.raw = (output.raw + event.text).slice(-MAX_RAW);
      break;
    case "status_changed":
      output.run = { ...output.run, status: event.status };
      break;
    case "usage":
      output.usage = event.usage;
      break;
    case "context":
      output.context = event.context;
      break;
    case "limit":
      output.limit = event.limit;
      break;
    case "model":
      output.model = event.model;
      break;
    case "failed":
      output.failure = event.failure;
      break;
    case "completed":
    case "stopped":
      break;
  }
}
