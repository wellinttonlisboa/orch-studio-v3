import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, renderHook, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { type Gateways, GatewaysContext } from "@/application/gateways";
import { useAttentionNotices } from "@/application/useCases/notifications/useAttentionNotices";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { type AttentionSettings, NO_ATTENTION_CHOICE } from "@/domain/settings/attentionSettings";

function item(id: string, kind = "agent_request"): AttentionItem {
  return {
    id,
    projectId: "p1",
    cardId: "c1",
    subjectId: null,
    kind,
    severity: "critical",
    targetRoute: "/board/c1",
    targetTab: null,
    title: `Card of ${id}`,
    createdAtUnixMs: 1,
    acknowledgedAtUnixMs: null,
  };
}

function bench(
  first: AttentionItem[],
  watching = false,
  projects: AttentionSettings["projects"] = {},
) {
  let items = first;
  let opened: (id: string) => void = () => {};
  const tell = vi.fn(async () => {});
  const open = vi.fn();
  const gateways = {
    notifications: { kind: "fake", listAttentionFeed: async () => items },
    attentionSettings: {
      subjectId: null,
      kind: "fake",
      getAttentionSettings: async () => ({
        notifyOnNeedsYou: true,
        notifyOnGateFailure: false,
        notifyOnAutomationFailure: false,
        projects,
        shortcutBindings: {},
      }),
    },
    personNotices: {
      isWatching: () => watching,
      tell,
      onOpened: (listener: (id: string) => void) => {
        opened = listener;
        return () => {};
      },
    },
  } as unknown as Gateways;
  const client = new QueryClient();
  const wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={client}>
      <GatewaysContext.Provider value={gateways}>{children}</GatewaysContext.Provider>
    </QueryClientProvider>
  );
  const say = (own: AttentionItem) => ({ title: own.kind, text: own.title });
  renderHook(() => useAttentionNotices({ say, open }), { wrapper });
  return {
    tell,
    open,
    click: (id: string) => act(() => opened(id)),
    async changesTo(next: AttentionItem[]) {
      await waitFor(() => expect(client.isFetching()).toBe(0));
      items = next;
      await act(() => client.invalidateQueries({ queryKey: ["attention"] }));
    },
  };
}

describe("useAttentionNotices", () => {
  it("tells only what began to wait after the app opened, and once", async () => {
    const { tell, changesTo, open, click } = bench([item("old")]);
    await changesTo([item("old"), item("new")]);
    await waitFor(() => expect(tell).toHaveBeenCalledTimes(1));
    expect(tell).toHaveBeenCalledWith({ id: "new", title: "agent_request", text: "Card of new" });
    await changesTo([item("old"), item("new")]);
    expect(tell).toHaveBeenCalledTimes(1);
    click("new");
    expect(open).toHaveBeenCalledWith(item("new"));
  });

  it("stays quiet for who is watching, and for what was turned off in general or in the project", async () => {
    const quiet = { p1: { ...NO_ATTENTION_CHOICE, needsYou: false } };
    for (const { tell, changesTo } of [bench([], true), bench([], false, quiet)]) {
      await changesTo([item("new")]);
      expect(tell).not.toHaveBeenCalled();
    }
    const gate = bench([]);
    await gate.changesTo([item("gate", "blocked_gate")]);
    expect(gate.tell).not.toHaveBeenCalled();
    const automation = bench([]);
    await automation.changesTo([item("nightly", "failed_automation")]);
    expect(automation.tell).not.toHaveBeenCalled();
  });

  it("tells what the project wants to hear even if the general settings do not", async () => {
    const loud = bench([], false, { p1: { ...NO_ATTENTION_CHOICE, gateFailure: true } });
    await loud.changesTo([item("gate", "blocked_gate")]);
    await waitFor(() => expect(loud.tell).toHaveBeenCalledTimes(1));
  });
});
