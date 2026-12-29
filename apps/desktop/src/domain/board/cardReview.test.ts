import { describe, expect, it } from "vitest";
import { findingsInOrder, otherReviewer, type ReviewFinding } from "@/domain/board/cardReview";

function finding(id: string, change: Partial<ReviewFinding>): ReviewFinding {
  const words = { message: id, explanation: "", suggestion: "", reference: "" };
  return { id, severity: "minor", resolved: false, ...words, ...change };
}

describe("review of a card", () => {
  it("shows what holds the verdict first and what was left out last", () => {
    const all = [
      finding("left out", { severity: "blocker", resolved: true, dismissal: "The API does it" }),
      finding("small", {}),
      finding("serious", { severity: "major" }),
    ];
    expect(findingsInOrder(all).map((own) => own.id)).toEqual(["serious", "small", "left out"]);
  });

  it("suggests another reviewer only when the author would review itself", () => {
    const installed = ["claude_code", "codex"];
    expect(otherReviewer("claude_code", "claude_code", installed)).toBe("codex");
    expect(otherReviewer("codex", "claude_code", installed)).toBeNull();
    expect(otherReviewer("claude_code", "claude_code", ["claude_code"])).toBeNull();
    expect(otherReviewer("claude_code", null, installed)).toBeNull();
  });
});
