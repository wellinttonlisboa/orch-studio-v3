import { describe, expect, it } from "vitest";
import { joinCommandLine, splitCommandLine } from "@/domain/mcp/commandLine";
import type { McpServer } from "@/domain/mcp/mcp";
import { draftFromServer, inputFromDraft, isDraftComplete } from "@/domain/mcp/mcpServerDraft";
import { parseMcpJson } from "@/domain/mcp/parseMcpJson";

describe("command line", () => {
  it("keeps every word whole both ways", () => {
    const words = ["npx", "-y", "a b", 'say "hi"', "C:\\dev", ""];
    expect(splitCommandLine(joinCommandLine(words))).toEqual(words);
    expect(splitCommandLine("uvx 'one two' --x=\"3 4\" ")).toEqual(["uvx", "one two", "--x=3 4"]);
  });
});

describe("server draft", () => {
  const server: McpServer = {
    id: "hub",
    displayName: "Hub",
    scopeKind: "global",
    projectId: null,
    enabled: true,
    transport: {
      kind: "http",
      command: null,
      args: [],
      env: [],
      url: "https://hub.example/mcp",
      headers: ["Authorization: Bearer vault:global/MCP_HUB__AUTHORIZATION", "X-Region: eu"],
    },
  };

  it("does not change a server that was only opened", () => {
    const input = inputFromDraft(draftFromServer(server));
    expect(input.transport).toEqual(server.transport);
    expect(input.secrets).toEqual([]);
  });

  it("sends a typed credential apart from the definition", () => {
    const draft = draftFromServer(server);
    const entries = draft.entries.map((entry) =>
      entry.secret ? { ...entry, value: "Bearer n3w" } : entry,
    );
    const input = inputFromDraft({ ...draft, entries });
    expect(input.transport.headers).toEqual(["X-Region: eu"]);
    expect(input.secrets).toEqual([{ entry: "Authorization", value: "Bearer n3w" }]);
  });
});

describe("pasted JSON", () => {
  it("marks credentials and leaves placeholders to be filled", () => {
    const draft = parseMcpJson(
      `{\u201cmcpServers\u201d: {"my docs": {"command": "npx", "args": ["-y", "docs"],
        "env": {"DOCS_TOKEN": "<your token>", "REGION": "eu"}}}}`,
    );
    expect(draft).toMatchObject({ id: "my-docs", kind: "stdio", commandLine: "npx -y docs" });
    expect(draft?.entries).toMatchObject([
      { name: "DOCS_TOKEN", secret: true, value: "" },
      { name: "REGION", secret: false, value: "eu" },
    ]);
    expect(draft && isDraftComplete(draft)).toBe(false);
  });

  it("refuses what is not a server", () => {
    for (const raw of ["", "{", "[]", "{}", '{"mcpServers": {"a": {}}}']) {
      expect(parseMcpJson(raw)).toBeNull();
    }
  });
});
