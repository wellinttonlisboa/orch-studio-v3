import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { AgentItem, AgentItemKind, AgentRunOutput } from "@/domain/board/agentRun";
import { RunTimeline } from "@/presentation/features/card-journey/run/RunTimeline";

function item(id: string, kind: AgentItemKind, own: Partial<AgentItem> = {}): AgentItem {
  return {
    id,
    parentId: null,
    kind,
    state: "completed",
    output: "",
    startedAtUnixMs: 0,
    finishedAtUnixMs: 5_000,
    ...own,
  };
}

function output(own: Partial<AgentRunOutput>, status: AgentRunOutput["run"]["status"]) {
  return {
    run: {
      id: "r",
      cardId: "c",
      stage: "implement",
      providerSlug: "codex_cli",
      status,
      startedAtUnixMs: 0,
      finishedAtUnixMs: 75_000,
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
    limit: null,
    model: null,
    raw: "",
    failure: null,
    ...own,
  } satisfies AgentRunOutput;
}

const onShowRaw = vi.fn();
const show = (own: AgentRunOutput) =>
  render(
    <RunTimeline
      output={own}
      loading={false}
      cliName="Codex"
      onShowRaw={onShowRaw}
      nextStep={<p>what now</p>}
    />,
  );

const command = (id: string, own?: Partial<AgentItem>) =>
  item(id, { type: "command", command: `do ${id}`, exitCode: null }, own);

describe("RunTimeline", () => {
  it("folds the work of a run that went well and leaves the answer", () => {
    const items = ["1", "2", "3", "4"].map((id) => command(id));
    show(
      output(
        { items: [...items, item("5", { type: "message", text: "All **ready**." })] },
        "completed",
      ),
    );
    expect(screen.getByText("ready")).toBeVisible();
    expect(screen.getByText("what now")).toBeVisible();
    expect(screen.queryByText("do 1")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /Worked for 1 min 15 s/ }));
    expect(screen.getByText("do 1")).toBeVisible();
  });

  it("tells a refusal and a limit apart from a failure", () => {
    const items = [command("push", { state: "declined", output: "denied" })];
    show(output({ items, limit: { resetsAtUnixMs: null } }, "failed"));
    expect(screen.getByText(/no permission for this action/)).toBeVisible();
    expect(screen.getByTestId("run-limit")).toHaveTextContent("usage limit of Codex");
    expect(screen.queryByTestId("run-failed")).toBeNull();
    expect(screen.queryByText("what now")).toBeNull();
  });

  it("says why a run failed and leads to the raw output", () => {
    show(output({ failure: { code: "agent_run.exited", subject: "3" } }, "failed"));
    expect(screen.getByRole("alert")).toHaveTextContent("exit code 3");
    fireEvent.click(screen.getByRole("button", { name: "Show raw output" }));
    expect(onShowRaw).toHaveBeenCalled();
  });
});
