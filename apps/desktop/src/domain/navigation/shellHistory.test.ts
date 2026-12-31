import { describe, expect, it } from "vitest";
import {
  canShellHistoryBack,
  canShellHistoryForward,
  emptyShellHistory,
  pushShellHistory,
  shellHistoryBack,
  shellHistoryForward,
} from "@/domain/navigation/shellHistory";

describe("shellHistory", () => {
  it("walks back and forward without duplicating the current href", () => {
    let history = emptyShellHistory();
    history = pushShellHistory(history, "/board");
    history = pushShellHistory(history, "/board");
    history = pushShellHistory(history, "/board/card-1?view=chat");
    expect(history.entries.map((entry) => entry.href)).toEqual([
      "/",
      "/board",
      "/board/card-1?view=chat",
    ]);
    const back = shellHistoryBack(history);
    expect(back?.href).toBe("/board");
    if (!back) {
      throw new Error("shellHistory.back");
    }
    expect(canShellHistoryBack(back.history)).toBe(true);
    const forward = shellHistoryForward(back.history);
    expect(forward?.href).toBe("/board/card-1?view=chat");
    if (!forward) {
      throw new Error("shellHistory.forward");
    }
    expect(canShellHistoryForward(forward.history)).toBe(false);
  });
});
