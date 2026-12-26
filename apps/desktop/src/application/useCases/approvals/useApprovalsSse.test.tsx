import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { useApprovalsSse } from "@/application/useCases/approvals/useApprovalsSse";

const unsubscribe = vi.fn();
const subscribeApprovalEvents = vi.fn(() => unsubscribe);

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    approvals: {
      kind: "test",
      subscribeApprovalEvents,
    },
  }),
}));

function Wrapper({ children }: { children: ReactNode }) {
  const client = new QueryClient();
  return <QueryClientProvider client={client}>{children}</QueryClientProvider>;
}

describe("useApprovalsSse", () => {
  it("subscribes to approval SSE on mount", async () => {
    subscribeApprovalEvents.mockClear();
    const { unmount } = renderHook(() => useApprovalsSse(), { wrapper: Wrapper });
    await waitFor(() => {
      expect(subscribeApprovalEvents).toHaveBeenCalledWith(expect.any(Function));
    });
    unmount();
    expect(unsubscribe).toHaveBeenCalledTimes(1);
  });
});
