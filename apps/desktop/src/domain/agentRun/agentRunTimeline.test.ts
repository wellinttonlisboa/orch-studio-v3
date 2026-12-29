import { describe, expect, it } from "vitest";
import {
  type AgentItem,
  type AgentItemKind,
  type AgentRunOutput,
  type FileChange,
  followAgentRun,
} from "@/domain/agentRun/agentRun";
import {
  answerParts,
  changedFiles,
  countActions,
  foldWork,
  lastCommand,
  planSteps,
  runTimeline,
} from "@/domain/agentRun/agentRunTimeline";

let count = 0;

function item(kind: AgentItemKind, own: Partial<AgentItem> = {}): AgentItem {
  count += 1;
  return {
    id: `item-${count}`,
    parentId: null,
    kind,
    state: "completed",
    output: "",
    request: null,
    startedAtUnixMs: 0,
    finishedAtUnixMs: 1,
    ...own,
  };
}

const read = (path: string) => item({ type: "file_read", path });
const say = (text: string) => item({ type: "message", text });
const run = (command: string, own?: Partial<AgentItem>) =>
  item({ type: "command", command, exitCode: null }, own);

function change(own: Partial<FileChange>): AgentItem {
  const file: FileChange = {
    path: "a.ts",
    kind: "modified",
    added: 1,
    removed: 0,
    lines: [],
    ...own,
  };
  return item({ type: "file_change", files: [file] });
}

describe("runTimeline", () => {
  it("joins what was read in a row and leaves the plan to its own place", () => {
    const entries = runTimeline([
      read("a"),
      item({ type: "search", query: "b" }, { state: "in_progress" }),
      item({ type: "plan", steps: [] }),
      item({ type: "reasoning", text: " " }),
      read("c"),
      run("ls"),
      read("d"),
    ]);
    expect(entries.map((entry) => entry.type)).toEqual(["explored", "item", "explored"]);
    const [first] = entries;
    expect(first?.type === "explored" && [first.items.length, first.state]).toEqual([
      3,
      "in_progress",
    ]);
  });

  it("puts what a subagent did under it", () => {
    const agent = item({ type: "subagent", task: "check" }, { id: "agent" });
    const entries = runTimeline([agent, run("ls", { parentId: "agent" }), say("ok")]);
    expect(entries).toHaveLength(2);
    expect(entries[0]?.type === "item" && entries[0].children).toHaveLength(1);
  });

  it("splits the work from the answer at the end", () => {
    const items = [say("I will look"), run("ls"), say("Done."), say("Bye.")];
    const { work, answer } = foldWork(runTimeline(items));
    expect([work.length, answer.length, countActions(items)]).toEqual([2, 2, 1]);
  });
});

describe("changedFiles", () => {
  it("shows each file once and never makes up a count", () => {
    const line = { kind: "added", number: 1, text: "x" } as const;
    const files = changedFiles([
      change({ kind: "created", added: 5, lines: [line] }),
      change({ added: 2, removed: 1, lines: [line] }),
      change({ path: "b.ts", added: null, removed: null }),
      { ...change({ path: "refused.ts" }), state: "declined" },
    ]);
    expect(files.map((file) => [file.path, file.kind, file.added, file.changes.length])).toEqual([
      ["a.ts", "created", 7, 2],
      ["b.ts", "modified", null, 0],
    ]);
  });
});

describe("what is on the side", () => {
  it("uses the last plan and the command that is running", () => {
    const steps = [{ text: "Do", state: "pending" as const }];
    expect(planSteps([item({ type: "plan", steps: [] }), item({ type: "plan", steps })])).toBe(
      steps,
    );
    const running = run("sleep 9", { state: "in_progress" });
    expect(lastCommand([running, run("ls")])).toBe(running);
    expect(lastCommand([run("ls"), run("pwd")])?.kind.command).toBe("pwd");
    expect(lastCommand([])).toBeNull();
  });

  it("tells the blocks for the app apart from the words", () => {
    const answer = [
      "Two things.",
      "```code-questions",
      '[{"question":"x"}]',
      "```",
      "And the spec:",
      "```code-artifact:spec.md",
      "# Spec",
    ].join("\n");
    expect(answerParts(answer)).toEqual([
      { type: "text", text: "Two things." },
      { type: "questions" },
      { type: "text", text: "And the spec:" },
      { type: "document", path: "spec.md" },
    ]);
    expect(answerParts("```ts\nconst a = 1;\n```")).toHaveLength(1);
  });
});

describe("followAgentRun", () => {
  const output: AgentRunOutput = {
    run: {
      id: "r",
      cardId: "c",
      stage: "implement",
      providerSlug: "claude_code",
      status: "running",
      takesAnswers: true,
      waitsForPerson: false,
      startedAtUnixMs: 0,
      finishedAtUnixMs: null,
    },
    items: [],
    usage: {
      inputTokens: null,
      cachedInputTokens: null,
      outputTokens: null,
      reasoningTokens: null,
      costUsd: null,
      coverage: "unavailable",
    },
    context: null,
    limit: null,
    model: null,
    raw: "",
    failure: null,
  };

  it("knows nothing before the first event, and then keeps each item once", () => {
    const working = run("ls", { id: "1", state: "in_progress" });
    expect(followAgentRun(null, [{ kind: "item", item: working }])).toBeNull();
    const known = followAgentRun(null, [
      { kind: "output", output },
      { kind: "item", item: working },
      { kind: "output_chunk", stream: "stdout", text: "a\n" },
    ]);
    const after = followAgentRun(known, [
      { kind: "item", item: { ...working, state: "completed" } },
      { kind: "status_changed", status: "completed" },
    ]);
    expect(after?.items.map((own) => own.state)).toEqual(["completed"]);
    expect([after?.run.status, after?.raw]).toEqual(["completed", "a\n"]);
    // What is on screen is never changed in place.
    expect(known?.items[0]?.state).toBe("in_progress");
  });
});

describe("what an agent proposed for a conflict", () => {
  it("is not for reading, also with a fence in the lines", () => {
    const answer = 'Kept both.\n\n```code-merge\n[{"id":"a","text":"```sh\\nls\\n```"}]\n```';
    expect(answerParts(answer)).toEqual([{ type: "text", text: "Kept both." }, { type: "merge" }]);
  });
});

describe("what an agent learned", () => {
  it("is not for reading, and says when there is nothing", () => {
    const block = (list: string) => `Done.\n\n\`\`\`code-memories\n${list}\n\`\`\``;
    expect(answerParts(block('[{"text":"a"}]'))).toEqual([
      { type: "text", text: "Done." },
      { type: "memories", none: false },
    ]);
    expect(answerParts(block("[]"))[1]).toEqual({ type: "memories", none: true });
  });
});
