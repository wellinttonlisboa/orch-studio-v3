import type { AgentItem, PlanStep } from "@/domain/agentRun/agentRun";
import { runTimeline } from "@/domain/agentRun/agentRunTimeline";
import type { TaskPrompt } from "@/domain/board/taskPrompt";

/** One row of the Chat IDE transcript. */
export type ChatRow =
  | { type: "thought"; id: string; item: AgentItem; steps: number }
  | { type: "read"; id: string; items: AgentItem[] }
  | { type: "edit"; id: string; item: AgentItem }
  | { type: "bash"; id: string; item: AgentItem }
  | { type: "plan"; id: string }
  | { type: "approval"; id: string; item: AgentItem }
  | { type: "message"; id: string; item: AgentItem }
  | { type: "other"; id: string; item: AgentItem };

function secondsOf(item: AgentItem): number | null {
  if (item.finishedAtUnixMs === null) {
    return null;
  }
  return Math.max(0, (item.finishedAtUnixMs - item.startedAtUnixMs) / 1000);
}

/** How long a tool took, in seconds, or null while it still runs. */
export function toolSeconds(item: AgentItem): number | null {
  return secondsOf(item);
}

/** First line of a thought, without the rest of the block. */
export function thoughtSummary(text: string): string {
  const line = text.trim().split("\n")[0] ?? "";
  return line.replace(/^#+\s*/, "").trim();
}

/** How many steps a thought names, from its lines or its children. */
export function thoughtSteps(item: AgentItem, children: number): number {
  if (children > 0) {
    return children;
  }
  const lines =
    item.kind.type === "reasoning" ? item.kind.text.trim().split("\n").filter(Boolean) : [];
  return Math.max(1, lines.length);
}

/** Targets of a Read & Search group, in order. */
export function readTargets(items: AgentItem[]): string[] {
  return items.flatMap((item) => {
    if (item.kind.type === "file_read") {
      const path = item.kind.path;
      return [path.slice(path.lastIndexOf("/") + 1) || path];
    }
    if (item.kind.type === "search") {
      return [item.kind.query];
    }
    return [];
  });
}

/** Tests that a command reported as passed, when the output says so. */
export function testsPassed(output: string): number | null {
  const found = /Tests run:\s*(\d+)/i.exec(output) ?? /(\d+)\s+passed/i.exec(output);
  return found ? Number(found[1]) : null;
}

/** Builds the transcript rows from a run. The plan has a place of its own. */
export function chatRows(items: AgentItem[], hasPlan: boolean): ChatRow[] {
  const children = Map.groupBy(
    items.filter((item) => item.parentId),
    (item) => item.parentId as string,
  );
  const rows: ChatRow[] = [];
  for (const entry of runTimeline(items)) {
    if (entry.type === "explored") {
      rows.push({ type: "read", id: entry.id, items: entry.items });
      continue;
    }
    if (entry.type === "unknown") {
      for (const item of entry.items) {
        rows.push({ type: "other", id: item.id, item });
      }
      continue;
    }
    const { item } = entry;
    if (item.request && item.request.answer === null && item.state === "in_progress") {
      rows.push({ type: "approval", id: item.id, item });
      continue;
    }
    if (item.kind.type === "reasoning") {
      rows.push({
        type: "thought",
        id: item.id,
        item,
        steps: thoughtSteps(item, (children.get(item.id) ?? []).length),
      });
      continue;
    }
    if (item.kind.type === "file_change") {
      rows.push({ type: "edit", id: item.id, item });
      continue;
    }
    if (item.kind.type === "command") {
      rows.push({ type: "bash", id: item.id, item });
      continue;
    }
    if (item.kind.type === "message") {
      rows.push({ type: "message", id: item.id, item });
      continue;
    }
    rows.push({ type: "other", id: item.id, item });
  }
  if (hasPlan) {
    const at = rows.findIndex((row) => row.type === "approval" || row.type === "message");
    const plan: ChatRow = { type: "plan", id: "plan" };
    if (at < 0) {
      rows.push(plan);
    } else {
      rows.splice(at, 0, plan);
    }
  }
  return rows;
}

/** Checklist shown in the execution plan: card tasks first, then the agent plan. */
export function planChecklist(
  tasks: readonly TaskPrompt[],
  steps: readonly PlanStep[],
): { text: string; done: boolean; active: boolean }[] {
  if (tasks.length > 0) {
    const firstOpen = tasks.findIndex((task) => !task.checked);
    return tasks.map((task, index) => ({
      text: task.title,
      done: task.checked,
      active: index === firstOpen,
    }));
  }
  return steps.map((step) => ({
    text: step.text,
    done: step.state === "completed",
    active: step.state === "in_progress",
  }));
}

/** Tokens as the mockup writes them: 128k. */
export function compactTokens(value: number): string {
  if (value >= 1000) {
    const thousands = value / 1000;
    return `${thousands >= 10 ? Math.round(thousands) : thousands.toFixed(0)}k`;
  }
  return String(value);
}
