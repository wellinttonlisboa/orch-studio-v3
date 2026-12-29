import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { CardChecks } from "@/domain/board/cardChecks";
import { ChecklistBox } from "@/presentation/features/card-journey/checks/ChecklistBox";
import { CheckReportBox } from "@/presentation/features/card-journey/checks/CheckReportBox";

const gateway = vi.hoisted(() => ({ getChecks: vi.fn(), tickChecklistItem: vi.fn() }));
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({ cardOrchestration: gateway }),
}));

const NOTHING: CardChecks = { checklist: [], analysis: null, convergence: null };
const run = vi.fn();
const go = vi.fn();
const place = { projectId: "p", cardId: "c", runs: { busy: false, current: null, run } };
const show = (what: React.ReactNode) =>
  render(<QueryClientProvider client={new QueryClient()}>{what}</QueryClientProvider>);

describe("checks of a card", () => {
  beforeEach(() => vi.clearAllMocks());

  it("asks for a check that did not run", async () => {
    gateway.getChecks.mockResolvedValue(NOTHING);
    show(<CheckReportBox {...place} check="converge" onGoTo={go} />);
    fireEvent.click(await screen.findByTestId("card-check-run-converge"));
    expect(run).toHaveBeenCalledWith("converge");
  });

  it("lets a person tick each requirement, and leads to the spec for what it misses", async () => {
    const checklist = [
      { id: "CHK001", text: "Who?", about: "FR-002", gap: false, checked: false },
      { id: "CHK002", text: "How long?", about: "", gap: true, checked: false },
    ];
    gateway.getChecks.mockResolvedValue({ ...NOTHING, checklist });
    gateway.tickChecklistItem.mockResolvedValue(undefined);
    show(<ChecklistBox {...place} onSolve={go} />);
    const box = await screen.findByTestId("card-check-checklist");
    fireEvent.click(within(box).getByRole("checkbox", { name: "Who?" }));
    await waitFor(() =>
      expect(gateway.tickChecklistItem).toHaveBeenCalledWith("p", "c", "CHK001", true),
    );
    fireEvent.click(within(box).getByRole("button", { name: "Solve" }));
    expect(go).toHaveBeenCalled();
  });

  it("leads each conflict to the document where it is solved", async () => {
    gateway.getChecks.mockResolvedValue({
      ...NOTHING,
      analysis: {
        summary: "One conflict",
        outdated: false,
        items: [
          { level: "conflict", title: "T014", text: "Rounds the total", solvedIn: "tasks" },
          { level: "fine", title: "Constitution", text: "Nothing", solvedIn: "plan" },
        ],
      },
    });
    show(<CheckReportBox {...place} check="analyze" onGoTo={go} />);
    expect(await screen.findByText("1 to solve")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Solve in/ }));
    expect(go).toHaveBeenCalledWith("tasks");
  });
});
