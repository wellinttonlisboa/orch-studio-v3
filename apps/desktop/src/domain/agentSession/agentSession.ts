import type { AgentRunSnapshot } from "@/domain/agentRun/agentRun";
import type { MessageAttachment } from "@/domain/agentSession/attachment";
import type { QueuedMessage } from "@/domain/agentSession/queuedMessage";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";

export type AgentSessionMessage = {
  role: string;
  content: string;
  createdAtUnixMs: number;
  /** The run that this message began, or that answered with it. */
  runId: string | null;
  attachments: MessageAttachment[];
  /** What the agent was reminded of with it. */
  recalled: KnownPiece[];
};

/** A conversation with an agent about a project, without a card. */
export type AgentSession = {
  id: string;
  projectId: string;
  title: string;
  providerSlug: string;
  permission: PermissionMode;
  /** Branch of its own copy of the project. Null when it works in the project itself. */
  copyBranch: string | null;
  /** Whether the agent can sum up what it remembers. */
  canSumUp: boolean;
  status: string;
  messages: AgentSessionMessage[];
  /** The agent that is answering now. */
  run: AgentRunSnapshot | null;
  /** Messages that wait for it, the next first. */
  queue: QueuedMessage[];
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
};

export type AgentSessionState = "waiting" | "working" | "failed" | "stopped" | "idle";

/** Where a conversation stands, as the person sees it. */
export function sessionState({ run, status }: AgentSession): AgentSessionState {
  if (run) {
    return run.waitsForPerson ? "waiting" : "working";
  }
  return status === "failed" || status === "stopped" ? status : "idle";
}

const MAX_TITLE = 60;

/** Names a conversation after its first message: its first line, cut between words. */
export function titleOfMessage(message: string): string {
  const line = message.trim().split("\n")[0]?.replace(/\s+/g, " ").trim() ?? "";
  if (line.length <= MAX_TITLE) {
    return line;
  }
  const cut = line.slice(0, MAX_TITLE);
  const space = cut.lastIndexOf(" ");
  return `${(space > MAX_TITLE / 2 ? cut.slice(0, space) : cut).trimEnd()}…`;
}

/** What the person said and what came back. */
export type SessionTurn = {
  id: string;
  question: string | null;
  /** What came with the question. */
  attachments: MessageAttachment[];
  /** What the agent was reminded of with it. */
  recalled: KnownPiece[];
  /** The run that worked on it. */
  runId: string | null;
  answer: string | null;
  /** Whether the answer is a summary for another conversation. */
  handsOff: boolean;
  /** Whether the answer is what is worth to know the next time. */
  learns: boolean;
  /** Whether the answer is how the conflicts of the copy could end. */
  merges: boolean;
};

/** Pairs each message of the person with its answer. */
export function sessionTurns(messages: AgentSessionMessage[]): SessionTurn[] {
  const turns: SessionTurn[] = [];
  messages.forEach((message, place) => {
    const last = turns.at(-1);
    if (message.role === "user") {
      const { content: question, runId, attachments, recalled } = message;
      const own = { id: `${place}`, question, attachments, recalled, runId };
      turns.push({ ...own, answer: null, handsOff: false, learns: false, merges: false });
    } else if (["sum_up", "hand_off", "learn", "merge"].includes(message.role)) {
      turns.push({
        id: `${place}`,
        question: null,
        attachments: [],
        recalled: [],
        runId: message.runId,
        answer: null,
        handsOff: message.role === "hand_off",
        learns: message.role === "learn",
        merges: message.role === "merge",
      });
    } else if (last && last.answer === null) {
      last.answer = message.content;
    } else {
      turns.push({
        id: `${place}`,
        question: null,
        attachments: [],
        recalled: [],
        runId: message.runId,
        answer: message.content,
        handsOff: false,
        learns: false,
        merges: false,
      });
    }
  });
  return turns;
}

/** Whether the agent looks at the conflicts of the copy now. */
export function isAskedToMerge({ run, messages }: AgentSession): boolean {
  return run !== null && messages.findLast((own) => own.role !== "assistant")?.role === "merge";
}

/** The summary that the agent just wrote for another conversation. */
export function handOffSummary(turns: SessionTurn[]): string | null {
  const last = turns.findLast((turn) => !turn.learns && !turn.merges);
  return last?.handsOff ? last.answer : null;
}

export type SessionDay = "today" | "yesterday" | "week" | "older";

/** Midnight, so many days before today. */
function midnight(now: number, daysAgo: number): number {
  const day = new Date(now);
  day.setHours(0, 0, 0, 0);
  day.setDate(day.getDate() - daysAgo);
  return day.getTime();
}

function dayOf(unixMs: number, now: number): SessionDay {
  if (unixMs >= midnight(now, 0)) {
    return "today";
  }
  if (unixMs >= midnight(now, 1)) {
    return "yesterday";
  }
  return unixMs >= midnight(now, 7) ? "week" : "older";
}

/** Conversations by the day of their last message, newest first. */
export function groupSessionsByDay(
  sessions: AgentSession[],
  now: number,
): { day: SessionDay; sessions: AgentSession[] }[] {
  const sorted = sessions.toSorted((left, right) => right.updatedAtUnixMs - left.updatedAtUnixMs);
  const byDay = Map.groupBy(sorted, (session) => dayOf(session.updatedAtUnixMs, now));
  return [...byDay].map(([day, own]) => ({ day, sessions: own }));
}
