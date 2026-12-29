import { describe, expect, it } from "vitest";
import {
  nextCardStage,
  parseCardStage,
  parseCardWorkStage,
  previousCardStage,
} from "@/domain/board/cardStage";

describe("card stages", () => {
  it("go one at a time, both ways", () => {
    expect(nextCardStage("specify")).toBe("plan");
    expect(previousCardStage("tasks")).toBe("plan");
    expect(previousCardStage("specify")).toBeNull();
  });

  it("does not deliver by hand but reopens a delivered card", () => {
    expect(nextCardStage("release")).toBeNull();
    expect(nextCardStage("done")).toBeNull();
    expect(previousCardStage("done")).toBe("release");
  });

  it("only accepts current tokens", () => {
    expect(parseCardStage("done")).toBe("done");
    expect(parseCardWorkStage("done")).toBeNull();
    expect(parseCardStage("analysis")).toBeNull();
    expect(parseCardStage("homolog")).toBeNull();
  });
});
