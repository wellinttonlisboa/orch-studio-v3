import { joinCommandLine } from "@/domain/mcp/commandLine";
import {
  emptyMcpServerDraft,
  type McpServerDraft,
  newDraftEntry,
} from "@/domain/mcp/mcpServerDraft";

type Fields = Record<string, unknown>;

const SECRET_NAME = /auth|cookie|credential|key|passw|pwd|secret|session|token/i;

/** `<your token>`, `YOUR_KEY`, `${VARIABLE}`, `xxx`: a README asking for the value. */
const PLACEHOLDER = /^(?:bearer\s+)?(?:<.*>|\$?\{.*\}|\$\w+|x{3,}|\.{3}|your[\s_-].*)$/i;

function fields(value: unknown): Fields {
  return typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Fields)
    : {};
}

function text(value: unknown): string {
  return typeof value === "string" ? value : "";
}

/** Chats and Macs turn typed quotes into curly ones. */
function straightQuotes(raw: string): string {
  return raw.replace(/[\u201c\u201d\u201e\u2033]/g, '"').replace(/[\u2018\u2019]/g, "'");
}

/** Reads the block a README gives, `{"mcpServers": {"name": {…}}}` or one server alone. */
export function parseMcpJson(raw: string): McpServerDraft | null {
  let data: Fields;
  try {
    data = fields(JSON.parse(straightQuotes(raw)));
  } catch {
    return null;
  }
  const [name, server] = Object.entries(fields(data.mcpServers ?? data.servers))[0] ?? ["", data];
  const entry = fields(server);
  const url = text(entry.url) || text(entry.httpUrl);
  const command = text(entry.command);
  if (!url && !command) return null;
  const args = Array.isArray(entry.args) ? entry.args.map(String) : [];
  const entries = Object.entries(fields(url ? entry.headers : entry.env)).map(([key, value]) => {
    const secret = SECRET_NAME.test(key);
    const written = String(value);
    return newDraftEntry({ name: key, secret, value: PLACEHOLDER.test(written) ? "" : written });
  });
  return {
    ...emptyMcpServerDraft,
    id: name.replace(/[^A-Za-z0-9_-]+/g, "-"),
    displayName: name,
    kind: url ? "http" : "stdio",
    commandLine: command ? joinCommandLine([command, ...args]) : "",
    url,
    entries,
  };
}
