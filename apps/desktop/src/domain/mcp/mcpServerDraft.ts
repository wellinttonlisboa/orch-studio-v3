import { joinCommandLine, splitCommandLine } from "@/domain/mcp/commandLine";
import type { McpServer, McpServerInput, McpTransport } from "@/domain/mcp/mcp";

/** One environment variable or header in a form. */
export type McpDraftEntry = {
  /** Identity of the row while the form is open. */
  key: string;
  name: string;
  value: string;
  secret: boolean;
  /** Stored text that points at the vault; stays while no new value is typed. */
  kept: string | null;
};

export type McpServerDraft = {
  id: string;
  displayName: string;
  enabled: boolean;
  kind: McpTransport["kind"];
  commandLine: string;
  url: string;
  entries: McpDraftEntry[];
};

export const emptyMcpServerDraft: McpServerDraft = {
  id: "",
  displayName: "",
  enabled: true,
  kind: "stdio",
  commandLine: "",
  url: "",
  entries: [],
};

const VAULT_REFERENCE = "vault:";

export function newDraftEntry(entry: Partial<McpDraftEntry> = {}): McpDraftEntry {
  return { key: crypto.randomUUID(), name: "", value: "", secret: true, kept: null, ...entry };
}

function separator(kind: McpTransport["kind"]): string {
  return kind === "http" ? ":" : "=";
}

export function draftFromServer(server: McpServer): McpServerDraft {
  const { kind, command, args, env, headers, url } = server.transport;
  const lines = kind === "http" ? headers : env;
  return {
    id: server.id,
    displayName: server.displayName,
    enabled: server.enabled,
    kind,
    commandLine: joinCommandLine([command ?? "", ...args].filter((word, at) => at > 0 || word)),
    url: url ?? "",
    entries: lines.map((line) => {
      const at = line.indexOf(separator(kind));
      const name = line.slice(0, at).trim();
      const value = line.slice(at + 1).trim();
      const secret = value.includes(VAULT_REFERENCE);
      return newDraftEntry({
        name,
        value: secret ? "" : value,
        secret,
        kept: secret ? value : null,
      });
    }),
  };
}

export function inputFromDraft(draft: McpServerDraft): McpServerInput {
  const [command = "", ...args] = splitCommandLine(draft.commandLine);
  const named = draft.entries.filter((entry) => entry.name.trim());
  const join = (name: string, value: string) =>
    draft.kind === "http" ? `${name.trim()}: ${value}` : `${name.trim()}=${value}`;
  const lines = named.flatMap((entry) => {
    if (!entry.secret) return [join(entry.name, entry.value.trim())];
    return entry.kept && !entry.value.trim() ? [join(entry.name, entry.kept)] : [];
  });
  const remote = draft.kind === "http";
  return {
    id: draft.id.trim(),
    displayName: draft.displayName.trim() || draft.id.trim(),
    enabled: draft.enabled,
    transport: {
      kind: draft.kind,
      command: remote ? null : command,
      args: remote ? [] : args,
      env: remote ? [] : lines,
      url: remote ? draft.url.trim() : null,
      headers: remote ? lines : [],
    },
    secrets: named
      .filter((entry) => entry.secret && entry.value.trim())
      .map((entry) => ({ entry: entry.name.trim(), value: entry.value.trim() })),
  };
}

/** Ids name the server for the agents. */
export const MCP_ID = /^[A-Za-z0-9_-]+$/;

export function isDraftComplete(draft: McpServerDraft): boolean {
  const connects =
    draft.kind === "http"
      ? /^https?:\/\/\S+$/.test(draft.url.trim())
      : splitCommandLine(draft.commandLine).length > 0;
  const filled = draft.entries.every(
    (entry) => !entry.name.trim() || !entry.secret || Boolean(entry.value.trim() || entry.kept),
  );
  return MCP_ID.test(draft.id.trim()) && connects && filled;
}
