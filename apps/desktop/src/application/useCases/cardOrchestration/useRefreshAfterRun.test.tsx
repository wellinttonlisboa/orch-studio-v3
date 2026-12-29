import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useRefreshAfterRun } from "@/application/useCases/cardOrchestration/useRefreshAfterRun";

const getLiveRun = vi.fn();
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({ cardOrchestration: { kind: "test", getLiveRun } }),
}));

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

it("finds the run of the next task, which the app begins by itself", async () => {
  getLiveRun.mockResolvedValueOnce({ id: "r1", status: "running" });
  getLiveRun.mockResolvedValueOnce(null);
  getLiveRun.mockResolvedValue({ id: "r2", status: "running" });
  const client = new QueryClient();
  const { result } = renderHook(
    () => {
      useRefreshAfterRun("p", "c");
      return useCardLiveRun("p", "c").data;
    },
    {
      wrapper: ({ children }) => (
        <QueryClientProvider client={client}>{children}</QueryClientProvider>
      ),
    },
  );
  await act(() => vi.advanceTimersByTimeAsync(100));
  expect(result.current?.id).toBe("r1");
  await act(() => vi.advanceTimersByTimeAsync(2_100));
  expect(result.current).toBeNull();
  await act(() => vi.advanceTimersByTimeAsync(1_100));
  expect(result.current?.id).toBe("r2");
});
