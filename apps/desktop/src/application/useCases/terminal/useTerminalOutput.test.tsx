import { renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useTerminalOutput } from "@/application/useCases/terminal/useTerminalOutput";

const subscribeOutput = vi.fn(() => vi.fn());

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    terminal: {
      kind: "test",
      subscribeOutput,
    },
  }),
}));

describe("useTerminalOutput", () => {
  it("subscribes when a session id is present", () => {
    subscribeOutput.mockClear();
    const onChunk = vi.fn();
    const { unmount } = renderHook(() => useTerminalOutput("sess-1", onChunk));
    expect(subscribeOutput).toHaveBeenCalledWith("sess-1", expect.any(Function));
    unmount();
  });

  it("does not subscribe without a session id", () => {
    subscribeOutput.mockClear();
    renderHook(() => useTerminalOutput(null, vi.fn()));
    expect(subscribeOutput).not.toHaveBeenCalled();
  });
});
