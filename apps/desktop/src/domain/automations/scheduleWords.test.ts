import { describe, expect, it } from "vitest";
import { scheduleWords } from "@/domain/automations/scheduleWords";

describe("scheduleWords", () => {
  it("reads the common schedules", () => {
    const nine = { hour: 9, minute: 0 };
    expect(scheduleWords("@every 30m")).toEqual({ kind: "every", count: 30, unit: "minute" });
    expect(scheduleWords("*/15 * * * *")).toEqual({ kind: "every", count: 15, unit: "minute" });
    expect(scheduleWords("0 9 * * *")).toEqual({ kind: "daily", ...nine });
    expect(scheduleWords("0 9 * * MON-FRI")).toEqual({ kind: "workdays", ...nine });
    expect(scheduleWords("0 9 * * 1")).toEqual({ kind: "weekly", days: [1], ...nine });
    expect(scheduleWords("0 9 * * 7,sat")).toEqual({ kind: "weekly", days: [0, 6], ...nine });
    expect(scheduleWords("5 0 1 * *")).toEqual({ kind: "monthly", day: 1, hour: 0, minute: 5 });
  });

  it("leaves what it could say wrong as it was written", () => {
    for (const schedule of [
      "",
      "0 9 1 * 1",
      "0 9 * 1 *",
      "0 9,18 * * *",
      "*/7 * * * *",
      "0 25 * * *",
      "0 9 * * 5-1",
      "0 9 * * 8",
      "0 9 32 * *",
    ]) {
      expect(scheduleWords(schedule), schedule).toBeNull();
    }
  });
});
