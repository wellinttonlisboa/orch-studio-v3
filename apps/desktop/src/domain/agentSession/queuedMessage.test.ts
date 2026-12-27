import { describe, expect, it } from "vitest";
import {
  movedTo,
  type QueueChange,
  type QueuedMessage,
  withQueueChange,
} from "@/domain/agentSession/queuedMessage";

const queue: QueuedMessage[] = ["a", "b", "c"].map((id) => ({
  id,
  content: id,
  providerSlug: "codex_cli",
  permission: "read_only",
  attachments: [],
}));
const texts = (change: QueueChange) => withQueueChange(queue, change).map((own) => own.content);

describe("queued messages", () => {
  it("shows a change before the server answers", () => {
    expect(texts({ type: "rewrite", id: "b", content: " new " })).toEqual(["a", "new", "c"]);
    expect(texts({ type: "remove", id: "a" })).toEqual(["b", "c"]);
    expect(texts({ type: "reorder", ids: ["c", "a"] })).toEqual(["c", "a", "b"]);
    expect(texts({ type: "send", id: "c" })).toEqual(["a", "b", "c"]);
  });

  it("moves a message without leaving the queue", () => {
    expect(movedTo(["a", "b", "c"], "c", 0)).toEqual(["c", "a", "b"]);
    expect(movedTo(["a", "b", "c"], "a", 9)).toEqual(["b", "c", "a"]);
    expect(movedTo(["a", "b", "c"], "a", -1)).toEqual(["a", "b", "c"]);
  });
});
