import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { TaskPrompt } from "@/domain/board/taskPrompt";
import { TasksPanel } from "@/presentation/features/card-journey/tasks/TasksPanel";

const task = (id: string, change: Partial<TaskPrompt> = {}): TaskPrompt => ({
  id,
  title: `Do ${id}`,
  phase: "Phase 1: Discount",
  parallel: false,
  checked: false,
  lineIndex: 1,
  parts: [{ kind: "task", document: "tasks.md", references: [], text: `Do ${id}` }],
  guidance: "",
  ...change,
});

const listTaskPrompts = vi.fn();
const saveTaskGuidance = vi.fn(async () => undefined);

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    specKit: { kind: "test", readArtifact: async () => ({ relativePath: "", content: "" }) },
    cardOrchestration: { kind: "test", listTaskPrompts, saveTaskGuidance },
  }),
}));

function show() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <TasksPanel projectId="p" cardId="c" />
    </QueryClientProvider>,
  );
}

describe("TasksPanel", () => {
  beforeEach(() => {
    const requirement = {
      kind: "requirements" as const,
      document: "spec.md",
      references: ["FR-004"],
      text: "Round half up",
    };
    listTaskPrompts.mockResolvedValue([
      task("T001", { checked: true }),
      task("T002", { parts: [requirement], parallel: true }),
      task("T003"),
    ]);
  });

  it("begins at the first open task and tells where each part comes from", async () => {
    show();
    expect(await screen.findByRole("heading", { name: /T002/ })).toBeInTheDocument();
    expect(screen.getByText("spec.md · FR-004")).toBeInTheDocument();
    expect(screen.getByText("Round half up")).toBeInTheDocument();
    fireEvent.click(screen.getByTestId("card-task-T003"));
    expect(screen.getByRole("heading", { name: /T003/ })).toBeInTheDocument();
  });

  it("keeps what a person writes for a task", async () => {
    show();
    const field = await screen.findByTestId("card-task-guidance");
    expect(screen.queryByTestId("card-task-guidance-save")).not.toBeInTheDocument();
    fireEvent.change(field, { target: { value: "Use money.ts" } });
    fireEvent.click(screen.getByTestId("card-task-guidance-save"));
    await waitFor(() =>
      expect(saveTaskGuidance).toHaveBeenCalledWith("p", "c", "T002", "Use money.ts"),
    );
  });

  it("offers the document when there is no task yet", async () => {
    listTaskPrompts.mockResolvedValue([]);
    show();
    expect(await screen.findByTestId("card-tasks-document")).toBeInTheDocument();
  });
});
