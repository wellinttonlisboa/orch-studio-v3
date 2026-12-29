import {
  type AgentItem,
  type AgentItemKind,
  type AgentItemState,
  type DiffLine,
  type FileChange,
  type PlanStep,
  waitsForPerson,
} from "@/domain/agentRun/agentRun";

/** A line of the timeline: one item, or many that say the same. */
export type TimelineEntry =
  | { type: "item"; id: string; item: AgentItem; children: AgentItem[] }
  /** Files read and searches made in a row. */
  | { type: "explored"; id: string; items: AgentItem[]; state: AgentItemState }
  | { type: "unknown"; id: string; items: AgentItem[]; state: AgentItemState };

type Kind<T extends AgentItemKind["type"]> = Extract<AgentItemKind, { type: T }>;

function isKind<T extends AgentItemKind["type"]>(
  item: AgentItem,
  type: T,
): item is AgentItem & { kind: Kind<T> } {
  return item.kind.type === type;
}

function groupOf(item: AgentItem): "explored" | "unknown" | null {
  if (waitsForPerson(item)) {
    return null;
  }
  const { type } = item.kind;
  if (type === "file_read" || type === "search") {
    return "explored";
  }
  return type === "unknown" ? "unknown" : null;
}

/** What to show, in order. The plan has a place of its own. */
export function runTimeline(items: AgentItem[]): TimelineEntry[] {
  const entries: TimelineEntry[] = [];
  const children = Map.groupBy(
    items.filter((item) => item.parentId && !waitsForPerson(item)),
    (item) => item.parentId as string,
  );
  for (const item of items) {
    const silent = isKind(item, "reasoning") && !item.kind.text.trim();
    // What waits for the person comes to the front, whoever in the team of the agent asked.
    const inside = item.parentId && !waitsForPerson(item);
    if (inside || silent || item.kind.type === "plan") {
      continue;
    }
    const type = groupOf(item);
    const last = entries.at(-1);
    if (!type) {
      entries.push({ type: "item", id: item.id, item, children: children.get(item.id) ?? [] });
    } else if (last?.type === type) {
      last.items.push(item);
      // What is wrong or still happening tells more than what is done.
      last.state = item.state === "completed" ? last.state : item.state;
    } else {
      entries.push({ type, id: item.id, items: [item], state: item.state });
    }
  }
  return entries;
}

/** Splits a run that ended in the work and the answer at its end. */
export function foldWork(entries: TimelineEntry[]): {
  work: TimelineEntry[];
  answer: TimelineEntry[];
} {
  const work = entries.findLastIndex(
    (entry) => entry.type !== "item" || entry.item.kind.type !== "message",
  );
  return { work: entries.slice(0, work + 1), answer: entries.slice(work + 1) };
}

/** Counts actions, subagents' own included; words are not actions. */
export function countActions(items: AgentItem[]): number {
  const words = [
    "message",
    "reasoning",
    "plan",
    "unknown",
    "error",
    "question",
    "context_compaction",
  ];
  return items.filter((item) => !words.includes(item.kind.type)).length;
}

/** The agent's own list as it is now. */
export function planSteps(items: AgentItem[]): PlanStep[] {
  return items.filter((item) => isKind(item, "plan")).at(-1)?.kind.steps ?? [];
}

/** Everything that happened to a file. */
export interface ChangedFile extends Omit<FileChange, "lines"> {
  /** Lines of each change, in order. */
  changes: DiffLine[][];
}

function sum(left: number | null, right: number | null): number | null {
  return left === null || right === null ? null : left + right;
}

/** A file that changed once. */
export function asChangedFile({ lines, ...file }: FileChange): ChangedFile {
  return { ...file, changes: lines.length > 0 ? [lines] : [] };
}

/** Files the agent changed, each once. */
export function changedFiles(items: AgentItem[]): ChangedFile[] {
  const files = new Map<string, ChangedFile>();
  for (const item of items) {
    if (!isKind(item, "file_change") || item.state !== "completed") {
      continue;
    }
    for (const { lines, ...change } of item.kind.files) {
      const known = files.get(change.path);
      const changes = [...(known?.changes ?? []), ...(lines.length > 0 ? [lines] : [])];
      files.set(change.path, {
        path: change.path,
        // A new file stays new however often it changes.
        kind: known?.kind === "created" && change.kind === "modified" ? "created" : change.kind,
        added: known ? sum(known.added, change.added) : change.added,
        removed: known ? sum(known.removed, change.removed) : change.removed,
        changes,
      });
    }
  }
  return [...files.values()];
}

/** The command to show in the output: the one running, or the last one. */
export function lastCommand(items: AgentItem[]): (AgentItem & { kind: Kind<"command"> }) | null {
  const commands = items
    .filter((item) => !waitsForPerson(item))
    .filter((item) => isKind(item, "command"));
  return commands.findLast((item) => item.state === "in_progress") ?? commands.at(-1) ?? null;
}

/** A piece of an answer. The blocks meant for the app are not for reading. */
export type AnswerPart =
  | { type: "text"; text: string }
  | { type: "questions" }
  | { type: "memories"; none: boolean }
  | { type: "merge" }
  | { type: "document"; path: string };

const APP_BLOCK =
  /^```code-(questions|memories|merge|artifact:(\S+))[^\n]*\n[\s\S]*?(?:^```[ \t]*$|$(?![\s\S]))/gm;

/** Splits an answer in what a person reads and what the app took from it. */
export function answerParts(answer: string): AnswerPart[] {
  const parts: AnswerPart[] = [];
  const text = (piece: string) => {
    if (piece.trim()) {
      parts.push({ type: "text", text: piece.trim() });
    }
  };
  let end = 0;
  for (const block of answer.matchAll(APP_BLOCK)) {
    text(answer.slice(end, block.index));
    if (block[2]) {
      parts.push({ type: "document", path: block[2] });
    } else if (block[1] === "memories") {
      parts.push({ type: "memories", none: /\n\s*\[\s*\]\s*(```)?\s*$/.test(block[0]) });
    } else {
      parts.push({ type: block[1] === "merge" ? "merge" : "questions" });
    }
    end = block.index + block[0].length;
  }
  text(answer.slice(end));
  return parts;
}
