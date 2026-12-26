import { afterEach, describe, expect, it, vi } from "vitest";
import {
  deleteJson,
  deleteJsonBody,
  getJson,
  patchJson,
  postJson,
  postRaw,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";

const url = "/api/example";
const calls: [string, () => Promise<unknown>][] = [
  ["getJson", () => getJson(url)],
  ["postJson", () => postJson(url, {})],
  ["patchJson", () => patchJson(url, {})],
  ["putJson", () => putJson(url, {})],
  ["deleteJson", () => deleteJson(url)],
  ["deleteJsonBody", () => deleteJsonBody(url)],
  ["postRaw", () => postRaw(url, "x")],
];

describe("http client", () => {
  afterEach(() => vi.unstubAllGlobals());

  it.each(calls)("%s keeps the refusal code of the server", async (_name, call) => {
    const body = { code: "api_access.missing_credential" };
    vi.stubGlobal("fetch", async () => Response.json(body, { status: 401 }));
    await expect(call()).rejects.toMatchObject({ status: 401, body });
  });

  it("returns undefined for an empty reply", async () => {
    vi.stubGlobal("fetch", async () => new Response(null, { status: 204 }));
    await expect(putJson(url, {})).resolves.toBeUndefined();
  });

  it("calls the same origin outside the desktop shell", () => {
    expect(resolveApiBaseUrl()).toBe("");
  });
});
