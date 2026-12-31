import { QueryClient, QueryObserver } from "@tanstack/react-query";
import { expect, it } from "vitest";
import { refreshQueries } from "@/application/refreshQueries";

it("reloads a query that is still on its first fetch", async () => {
  const client = new QueryClient();
  let releaseFirst: (() => void) | undefined;
  let calls = 0;
  const observer = new QueryObserver(client, {
    queryKey: ["boardProjection"],
    queryFn: () =>
      new Promise<string[]>((resolve) => {
        calls += 1;
        if (calls === 1) {
          releaseFirst = () => resolve(["old"]);
          return;
        }
        resolve(["old", "new"]);
      }),
  });
  const stop = observer.subscribe(() => {});
  await Promise.resolve();

  const pending = refreshQueries(client, ["boardProjection"]);
  releaseFirst?.();
  await pending;
  await Promise.resolve();

  expect(calls).toBe(2);
  expect(client.getQueryData(["boardProjection"])).toEqual(["old", "new"]);
  stop();
});
