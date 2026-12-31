import { describe, expect, it } from "vitest";
import { ptyShellName, ptyWorktreePath } from "@/presentation/features/chat-ide/ptyHeader";

describe("ptyHeader", () => {
  it("keeps the shell basename and the relative worktree path", () => {
    expect(ptyShellName("/bin/zsh")).toBe("zsh");
    expect(ptyShellName("bash")).toBe("bash");
    expect(ptyWorktreePath("/tmp/project/.code/worktrees/card-412", "412")).toBe(
      ".code/worktrees/card-412",
    );
    expect(ptyWorktreePath(".code/worktrees/card-412", "412")).toBe(".code/worktrees/card-412");
  });
});
