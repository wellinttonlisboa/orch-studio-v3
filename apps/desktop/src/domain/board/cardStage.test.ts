import { describe, expect, it } from "vitest";
import {
  CARD_WORK_STAGES,
  type CardStage,
  nextCardStage,
  parseCardStage,
  parseCardWorkStage,
  previousCardStage,
} from "@/domain/board/cardStage";

const SMALL: CardStage[] = CARD_WORK_STAGES.filter(
  (stage) => stage !== "analysis" && stage !== "test_design",
);

describe("card stages", () => {
  it("skips what the track leaves out, both ways", () => {
    expect(nextCardStage("specify", SMALL)).toBe("tasks");
    expect(previousCardStage("tasks", SMALL)).toBe("specify");
  });

  it("does not deliver by hand but reopens a delivered card", () => {
    expect(nextCardStage("release", SMALL)).toBeNull();
    expect(nextCardStage("done", SMALL)).toBeNull();
    expect(previousCardStage("done", SMALL)).toBe("release");
  });

  it("only accepts current tokens", () => {
    expect(parseCardStage("done")).toBe("done");
    expect(parseCardWorkStage("done")).toBeNull();
    expect(parseCardStage("refinement")).toBeNull();
    expect(parseCardStage("homolog")).toBeNull();
  });
});
