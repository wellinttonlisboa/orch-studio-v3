import { describe, expect, it } from "vitest";
import {
  mapRewindPreview,
  mapSessionBehavior,
  mapSessionCheckpoint,
  mapSessionHealth,
  toSessionBehaviorDto,
} from "@/infrastructure/transport/mappers/sessionDurableMapper";

describe("sessionDurableMapper", () => {
  it("maps checkpoint wire fields", () => {
    const cp = mapSessionCheckpoint({
      id: "cp1",
      session_id: "s1",
      turn_index: 3,
      label: "Before refactor",
      git_tree_sha: "abc",
      changed_files: ["a.ts"],
      created_at_unix_ms: 100,
    });
    expect(cp.sessionId).toBe("s1");
    expect(cp.changedFiles).toEqual(["a.ts"]);
  });

  it("maps health and behavior tokens", () => {
    expect(mapSessionHealth({ health: "stalled" }).health).toBe("stalled");
    const behavior = mapSessionBehavior({
      quiet_after_secs: 30,
      stop_grace_secs: 5,
      input_mode: "queue",
    });
    expect(behavior.inputMode).toBe("queue");
    expect(toSessionBehaviorDto(behavior).input_mode).toBe("queue");
  });

  it("maps rewind preview nested messages", () => {
    const preview = mapRewindPreview({
      messages_to_remove: [{ role: "assistant", content: "hi", created_at_unix_ms: 1 }],
      file_changes: [{ path: "x", change_kind: "restore" }],
    });
    expect(preview.messagesToRemove[0]?.content).toBe("hi");
    expect(preview.fileChanges[0]?.changeKind).toBe("restore");
  });
});
