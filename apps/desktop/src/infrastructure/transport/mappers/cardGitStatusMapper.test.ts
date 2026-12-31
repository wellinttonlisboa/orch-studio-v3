import { describe, expect, it } from "vitest";
import { mapCardGitStatus } from "@/infrastructure/transport/mappers/cardGitStatusMapper";

describe("mapCardGitStatus", () => {
  it("maps snake_case git status of a card worktree", () => {
    const status = mapCardGitStatus({
      card_id: "c1",
      human_id: "DE-1",
      branch: "card/de-1-retry",
      base: "main",
      path: ".code/worktrees/card-de-1",
      ahead: 2,
      behind: 0,
      additions: 142,
      deletions: 28,
      files: [{ path: "retry.java", area: "staged", additions: 48, deletions: 11 }],
      commits: [{ sha: "a41c9e2ffff", subject: "retry", author: "a" }],
      pull_request: null,
    });
    expect(status.humanId).toBe("DE-1");
    expect(status.files[0]?.area).toBe("staged");
    expect(status.ahead).toBe(2);
  });
});
