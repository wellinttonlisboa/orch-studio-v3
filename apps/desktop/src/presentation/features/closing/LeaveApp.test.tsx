import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import { LeaveApp } from "@/presentation/features/closing/LeaveApp";

const agent = (id: string, waitsForPerson = false): WorkingAgent => ({
  run: {
    id,
    cardId: `card-${id}`,
    stage: "implement",
    providerSlug: "codex_cli",
    status: "running",
    takesAnswers: true,
    waitsForPerson,
    startedAtUnixMs: Date.now() - 60_000,
    finishedAtUnixMs: null,
  },
  conversationId: null,
  projectId: "p",
  projectName: "Portal",
  title: `Work ${id}`,
  inProjectFolder: true,
  doing: null,
});

let working: WorkingAgent[] = [];
let ask = () => {};
const answer = vi.fn(async () => {});
const setClosing = vi.fn(async () => {});
const navigate = vi.fn();
const gateways = {
  appQuit: {
    onAsked: (listener: () => void) => {
      ask = listener;
      return () => {};
    },
    answer,
  },
  system: { setClosing },
  agentRun: { listWorkingAgents: async () => working },
};
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));
vi.mock("@/presentation/hooks/useCliName", () => ({ useCliName: () => () => "Codex" }));
vi.mock("@tanstack/react-router", () => ({ useNavigate: () => navigate }));

let client: QueryClient;
async function leaving(agents: WorkingAgent[]) {
  working = agents;
  client = new QueryClient();
  render(
    <QueryClientProvider client={client}>
      <LeaveApp />
    </QueryClientProvider>,
  );
  expect(screen.queryByRole("dialog")).toBeNull();
  act(() => ask());
  await screen.findByText(agents[0]?.title ?? "");
}
const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
const nowWork = (agents: WorkingAgent[]) => {
  working = agents;
  return act(() => client.invalidateQueries());
};

describe("LeaveApp", () => {
  beforeEach(() => vi.clearAllMocks());

  it("stops the agents only when the person says so", async () => {
    await leaving([agent("1"), agent("2")]);
    expect(screen.getByText("2 agents are still working")).toBeVisible();
    press("Cancel");
    expect(answer).toHaveBeenLastCalledWith(false);
    expect(screen.queryByRole("dialog")).toBeNull();
    act(() => ask());
    press("Stop and quit");
    expect(answer).toHaveBeenLastCalledWith(true);
  });

  it("waits for all of them, holds new work back, and leaves by itself", async () => {
    await leaving([agent("1"), agent("2", true)]);
    press("Wait for them");
    expect(await screen.findByText("Code Studio closes when they end")).toBeVisible();
    expect(setClosing).toHaveBeenCalledWith(true);
    await nowWork([agent("2", true)]);
    expect(await screen.findByText("Ended")).toBeVisible();
    expect(answer).not.toHaveBeenCalled();

    // The person goes to answer, and it still waits.
    press("Answer");
    expect(navigate).toHaveBeenCalledWith(
      expect.objectContaining({ params: { cardId: "card-2" }, search: { tab: "live" } }),
    );
    expect(screen.getByText("Code Studio closes when 1 agent ends")).toBeVisible();
    await nowWork([]);
    await waitFor(() => expect(answer).toHaveBeenCalledExactlyOnceWith(true));
  });

  it("lets the person go on using the app", async () => {
    await leaving([agent("1")]);
    press("Wait for them");
    fireEvent.click(await screen.findByRole("button", { name: "Go on using it" }));
    expect(setClosing).toHaveBeenLastCalledWith(false);
    expect(answer).toHaveBeenCalledExactlyOnceWith(false);
  });
});
