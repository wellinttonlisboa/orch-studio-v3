import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type {
  AgentAsk,
  AgentItem,
  AgentItemKind,
  AgentRunOutput,
} from "@/domain/agentRun/agentRun";
import { RunTimeline } from "@/presentation/components/agent-run/RunTimeline";

function item(id: string, kind: AgentItemKind, own: Partial<AgentItem> = {}): AgentItem {
  return {
    id,
    parentId: null,
    kind,
    state: "completed",
    output: "",
    request: null,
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
      takesAnswers: true,
      waitsForPerson: false,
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
    context: null,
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
  it("shows what the agent searched in the project, and what it found", () => {
    const kind = {
      type: "mcp_tool" as const,
      server: "code-studio",
      tool: "knowledge_search",
      query: "refund deadline",
    };
    const piece = { source: "card", place: "c9", heading: "Refunds", kind: null, text: "90 days" };
    show(output({ items: [item("s", kind, { output: JSON.stringify([piece]) })] }, "running"));
    fireEvent.click(screen.getByText("Searched what is known"));
    expect(screen.getByText("refund deadline")).toBeInTheDocument();
    expect(screen.getByText("1 found", { exact: false })).toBeInTheDocument();
    expect(screen.getByTestId("agent-found")).toHaveTextContent("90 days");
  });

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

  describe("while the agent waits", () => {
    const send = vi.fn();
    const ask = (own: AgentItem, takesAnswers = true) => {
      send.mockClear();
      const shown = output({ items: [own] }, "running");
      render(
        <RunTimeline
          output={{ ...shown, run: { ...shown.run, takesAnswers } }}
          loading={false}
          cliName="Grok Build"
          onShowRaw={onShowRaw}
          answer={{ busy: false, send }}
        />,
      );
    };
    const waiting = (kind: AgentItemKind, asked: AgentAsk) =>
      item("w", kind, {
        state: "in_progress",
        finishedAtUnixMs: null,
        request: { ask: asked, askedAtUnixMs: Date.now(), answer: null },
      });
    const question = (id: string, picksMany: boolean) => ({
      id,
      text: `Which ${id}?`,
      options: [
        { label: "Red", description: "Warm" },
        { label: "Blue", description: "" },
      ],
      picksMany,
    });
    const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

    it("shows the whole command, how far a permission goes, and takes the decision", () => {
      const forRun = { type: "matching" as const, patterns: ["pnpm add *"] };
      const kind = { type: "command" as const, command: "pnpm add x", exitCode: null };
      ask(waiting(kind, { type: "permission", reason: "Needs a list", forRun }));
      const card = screen.getByTestId("agent-request");
      for (const text of ["pnpm add x", "Needs a list", "pnpm add *"]) {
        expect(card).toHaveTextContent(text);
      }
      press("Allow once");
      press("Allow in this run");
      press("Refuse");
      expect(send.mock.calls).toEqual([
        ["w", { type: "allow_once" }],
        ["w", { type: "allow_for_run" }],
        ["w", { type: "deny" }],
      ]);
    });

    it("does not offer the whole run when the CLI does not take it", () => {
      const kind = { type: "web" as const, query: "example.com" };
      ask(waiting(kind, { type: "permission", reason: "", forRun: { type: "none" } }));
      expect(screen.queryByRole("button", { name: "Allow in this run" })).toBeNull();
    });

    it("answers every question, with choices or own words", () => {
      const questions = [question("color", false), question("sizes", true)];
      const texts = questions.map((own) => own.text);
      ask(waiting({ type: "question", texts }, { type: "questions", questions }));
      const answer = screen.getByRole("button", { name: "Answer" });
      fireEvent.click(screen.getAllByRole("radio")[0] as HTMLElement);
      expect(answer).toBeDisabled();
      for (const own of screen.getAllByRole("checkbox")) {
        fireEvent.click(own);
      }
      const [color, sizes] = screen.getAllByLabelText("Another answer");
      fireEvent.change(color as HTMLElement, { target: { value: " Green " } });
      expect(screen.getAllByRole("radio")[0]).toHaveAttribute("aria-checked", "false");
      fireEvent.change(sizes as HTMLElement, { target: { value: "Tiny" } });
      fireEvent.click(answer);
      press("Let the agent decide");
      expect(send.mock.calls).toEqual([
        [
          "w",
          {
            type: "answer",
            answers: [
              { questionId: "color", words: ["Green"] },
              { questionId: "sizes", words: ["Red", "Blue", "Tiny"] },
            ],
          },
        ],
        ["w", { type: "leave_to_agent" }],
      ]);
    });

    it("brings what a subagent asks to the front", () => {
      const kind = { type: "command" as const, command: "ls", exitCode: null };
      const asked = { type: "permission" as const, reason: "", forRun: { type: "none" as const } };
      ask({ ...waiting(kind, asked), parentId: "someone" });
      expect(screen.getByTestId("agent-request")).toBeVisible();
    });

    it("says when the CLI does not wait for answers", () => {
      ask(command("1"), false);
      expect(screen.getByTestId("run-no-answers")).toHaveTextContent("Grok Build does not wait");
    });
  });

  it("keeps what the person decided", () => {
    const asked = { type: "permission" as const, reason: "", forRun: { type: "none" as const } };
    const refused = command("push", {
      state: "declined",
      request: { ask: asked, askedAtUnixMs: 0, answer: { type: "deny" } },
    });
    const questions = [{ id: "0", text: "Which color?", options: [], picksMany: false }];
    const answers = [{ questionId: "0", words: ["Green"] }];
    const answered = item(
      "q",
      { type: "question", texts: ["Which color?"] },
      {
        request: {
          ask: { type: "questions", questions },
          askedAtUnixMs: 0,
          answer: { type: "answer", answers },
        },
      },
    );
    show(output({ items: [refused, answered] }, "stopped"));
    expect(screen.getByText("You refused this action.")).toBeVisible();
    expect(screen.getByText("Green")).toBeVisible();
  });
});
