import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { AgentRunSnapshot } from "@/domain/agentRun/agentRun";
import { RunLimit } from "@/presentation/components/agent-run/RunLimit";

const change = vi.fn();
const reminder = { wanted: false, changing: false, change };
vi.mock("@/application/useCases/agentRun/usePlanReminder", () => ({
  usePlanReminder: () => reminder,
}));
vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({
    data: {
      agents: [
        { kind: "claude_code", displayName: "Claude Code", installed: true },
        { kind: "codex_cli", displayName: "Codex", installed: true },
        { kind: "kiro_cli", displayName: "Kiro", installed: false },
        { kind: "gemini_cli", displayName: "Gemini", installed: true },
      ],
    },
  }),
}));

const run = { id: "r", providerSlug: "claude_code", status: "failed" } as AgentRunSnapshot;
const goOnWith = vi.fn();
const show = (resetsAtUnixMs: number | null, last = true) =>
  render(
    <RunLimit
      run={run}
      resetsAtUnixMs={resetsAtUnixMs}
      cliName="Claude Code"
      text="It stays."
      goOn={last ? { projectId: "p", busy: false, with: goOnWith } : null}
    />,
  );
const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

describe("RunLimit", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    reminder.wanted = false;
  });

  it("waits for the plan or goes on with another agent that is installed", () => {
    show(Date.now() + 3_600_000);
    press("Tell me when it is back");
    expect(change).toHaveBeenCalledWith(true);
    const select = screen.getByRole("combobox");
    expect(select).toHaveTextContent("CodexGemini");
    fireEvent.change(select, { target: { value: "gemini_cli" } });
    press("Go on");
    expect(goOnWith).toHaveBeenCalledExactlyOnceWith("gemini_cli");
  });

  it("cancels a notice, and offers none without a time", () => {
    reminder.wanted = true;
    const { unmount } = show(Date.now() + 3_600_000);
    press("Cancel the notice");
    expect(change).toHaveBeenCalledWith(false);
    unmount();
    show(null);
    expect(screen.queryByTestId("run-limit-wait")).toBeNull();
    expect(screen.getByTestId("run-limit-other")).toBeVisible();
  });

  it("goes on with the same agent when the plan is back", () => {
    show(Date.now() - 1);
    press("Go on now");
    expect(goOnWith).toHaveBeenCalledWith("claude_code");
  });

  it("only tells about a run that is not the last one", () => {
    show(Date.now() - 1, false);
    expect(screen.getByTestId("run-limit")).toHaveTextContent("It stays.");
    expect(screen.queryByRole("button")).toBeNull();
  });
});
