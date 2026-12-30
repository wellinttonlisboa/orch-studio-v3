import { afterEach, expect, it, vi } from "vitest";
import { createHttpAgentRunGateway } from "@/infrastructure/transport/http/agentRunGateway";

class FakeEventSource {
  static opened: FakeEventSource[] = [];
  readonly listeners = new Map<string, Set<(event: Event) => void>>();
  closed = false;

  constructor(readonly url: string) {
    FakeEventSource.opened.push(this);
  }

  addEventListener(type: string, listener: (event: Event) => void) {
    const own = this.listeners.get(type) ?? new Set();
    own.add(listener);
    this.listeners.set(type, own);
  }

  close() {
    this.closed = true;
  }

  emit(type: string, data: string) {
    const event = { data } as MessageEvent<string>;
    for (const listener of this.listeners.get(type) ?? []) {
      listener(event);
    }
  }
}

afterEach(() => {
  FakeEventSource.opened = [];
  vi.unstubAllGlobals();
});

it("shares one activity stream across subscribers", () => {
  vi.stubGlobal("EventSource", FakeEventSource);
  const gateway = createHttpAgentRunGateway("http", "");
  const first = vi.fn();
  const second = vi.fn();
  const stopFirst = gateway.subscribeActivity?.(first);
  const stopSecond = gateway.subscribeActivity?.(second);
  expect(FakeEventSource.opened).toHaveLength(1);
  expect(FakeEventSource.opened[0]?.url).toBe("/api/events/activity");

  FakeEventSource.opened[0]?.emit(
    "activity",
    JSON.stringify([
      {
        run: {
          id: "run-1",
          card_id: null,
          conversation_id: "talk",
          stage: null,
          provider_slug: "claude_code",
          status: "running",
          takes_answers: true,
          waits_for_person: false,
          started_at_unix_ms: 1,
          finished_at_unix_ms: null,
        },
        project_id: "shop",
        project_name: "Shop",
        title: "Explain",
        in_project_folder: false,
        doing: null,
      },
    ]),
  );
  expect(first).toHaveBeenCalledTimes(1);
  expect(second).toHaveBeenCalledTimes(1);
  expect(first.mock.calls[0]?.[0]?.[0]?.run.id).toBe("run-1");

  stopFirst?.();
  expect(FakeEventSource.opened[0]?.closed).toBe(false);
  stopSecond?.();
  expect(FakeEventSource.opened[0]?.closed).toBe(true);
});
