import { describe, expect, it } from "vitest";
import { fileChangePatch, patchHunks } from "@/domain/chatIde/fileChangePatch";

describe("fileChangePatch", () => {
  it("keeps the hunk line numbers the CLI told", () => {
    const patch = fileChangePatch({
      path: "src/PixRetryPolicy.java",
      kind: "modified",
      added: 1,
      removed: 1,
      lines: [
        { kind: "context", number: 31, text: "public final class PixRetryPolicy {" },
        { kind: "removed", number: 32, text: "  public Duration nextDelay(int attempt) {" },
        {
          kind: "added",
          number: 32,
          text: "  public Duration nextDelay(int attempt, String idempotencyKey) {",
        },
      ],
    });
    expect(patchHunks(patch)).toEqual(["@@ -31,2 +31,2 @@ public final class PixRetryPolicy {"]);
    expect(patch).toContain("-  public Duration nextDelay(int attempt) {");
    expect(patch).toContain("+  public Duration nextDelay(int attempt, String idempotencyKey) {");
  });
});
