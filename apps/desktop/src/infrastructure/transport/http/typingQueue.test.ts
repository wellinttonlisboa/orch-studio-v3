import { expect, it } from "vitest";
import { createTypingQueue } from "@/infrastructure/transport/http/typingQueue";

it("sends in order, and together what was typed meanwhile", async () => {
  const sent: string[] = [];
  const done: (() => void)[] = [];
  const type = createTypingQueue((data) => {
    sent.push(data);
    return new Promise((resolve) => done.push(resolve));
  });
  const all = [type("l"), type("s"), type("\r")];
  expect(sent).toEqual(["l"]);
  done.shift()?.();
  await Promise.resolve();
  expect(sent).toEqual(["l", "s\r"]);
  done.shift()?.();
  await Promise.all(all);
});

it("goes on after a failure, without what was lost", async () => {
  const sent: string[] = [];
  const type = createTypingQueue(async (data) => {
    sent.push(data);
    if (sent.length === 1) {
      throw new Error("offline");
    }
  });
  await expect(type("a")).rejects.toThrow("offline");
  await type("b");
  expect(sent).toEqual(["a", "b"]);
});
