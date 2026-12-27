import { joinCommandLine } from "@/domain/mcp/commandLine";
import type { McpServerInput, McpTransport } from "@/domain/mcp/mcp";

export type McpRegistryInput = {
  id: string;
  /** Words of who published the server, untranslated. */
  description: string;
  secret: boolean;
  required: boolean;
  default: string | null;
  choices: string[];
};

export type McpRegistrySource = "npm" | "pypi" | "docker" | "remote";

/** One way to run a server; `{{input}}` in the connection is where a typed value goes. */
export type McpRegistryOption = {
  source: McpRegistrySource;
  transport: McpTransport;
  inputs: McpRegistryInput[];
  programMissing: boolean;
};

/** A server that somebody published. The registry only checks the account or the domain. */
export type McpRegistryServer = {
  name: string;
  title: string;
  description: string;
  version: string;
  publisherKind: "github" | "domain";
  publisher: string;
  repository: string | null;
  publishedAt: string | null;
  recommended: string | null;
  options: McpRegistryOption[];
};

export type McpRegistryPage = { servers: McpRegistryServer[]; next: string | null };

export type McpRegistryValues = Record<string, string>;

/** Shorter texts find almost everything, so the search does not start. */
export const SHORTEST_REGISTRY_SEARCH = 2;

/** What a person has to have at hand to use the server. */
export type McpRegistryAccess = "none" | "maySignIn" | "optional" | "key" | "values";

export function registryAccess({ source, inputs }: McpRegistryOption): McpRegistryAccess {
  const required = inputs.filter((input) => input.required);
  if (required.length > 1) return "values";
  if (required[0]) return required[0].secret ? "key" : "values";
  if (inputs.length) return "optional";
  // The registry does not tell which remote servers ask for a sign-in.
  return source === "remote" ? "maySignIn" : "none";
}

const slot = (input: McpRegistryInput) => `{{${input.id}}}`;

/** The command or the address, with what is still to be typed between `<` and `>`. */
export function registryRunLine(option: McpRegistryOption, values: McpRegistryValues): string {
  const { kind, command, args, url } = option.transport;
  const line = kind === "http" ? (url ?? "") : joinCommandLine([command ?? "", ...args]);
  return option.inputs.reduce(
    (text, input) => text.replaceAll(slot(input), values[input.id]?.trim() || `<${input.id}>`),
    line,
  );
}

/** Only what is required comes filled in: the server has its own defaults for the rest. */
export function startingValues(option: McpRegistryOption): McpRegistryValues {
  return Object.fromEntries(
    option.inputs
      .filter((input) => input.required && !input.secret && input.default)
      .map((input) => [input.id, input.default ?? ""]),
  );
}

export function isRegistryOptionFilled(
  option: McpRegistryOption,
  values: McpRegistryValues,
): boolean {
  return option.inputs.every((input) => !input.required || values[input.id]?.trim());
}

/** An id out of the name that nothing else uses. */
export function registryServerId(name: string, taken: string[]): string {
  const base =
    name
      .slice(name.lastIndexOf("/") + 1)
      .replace(/[^A-Za-z0-9_-]+/g, "-")
      .replace(/^-+|-+$/g, "") || "server";
  let id = base;
  for (let count = 2; taken.includes(id); count += 1) id = `${base}-${count}`;
  return id;
}

/** The server to add. Lines whose value was left empty stay out, and secrets go to the vault. */
export function inputFromRegistry(
  server: McpRegistryServer,
  option: McpRegistryOption,
  values: McpRegistryValues,
  taken: string[],
): McpServerInput {
  const { transport, inputs } = option;
  const fill = (text: string) =>
    inputs.reduce(
      (own, input) => own.replaceAll(slot(input), values[input.id]?.trim() ?? ""),
      text,
    );
  const separator = transport.kind === "http" ? ":" : "=";
  const secrets: McpServerInput["secrets"] = [];
  const lines = (transport.kind === "http" ? transport.headers : transport.env).filter((line) => {
    const used = inputs.filter((input) => line.includes(slot(input)));
    if (used.some((input) => !values[input.id]?.trim())) return false;
    if (!used.some((input) => input.secret)) return true;
    const at = line.indexOf(separator);
    secrets.push({ entry: line.slice(0, at).trim(), value: fill(line.slice(at + 1)).trim() });
    return false;
  });
  const remote = transport.kind === "http";
  return {
    id: registryServerId(server.name, taken),
    displayName: server.title,
    enabled: true,
    transport: {
      ...transport,
      args: transport.args.map(fill),
      url: transport.url && fill(transport.url),
      env: remote ? [] : lines.map(fill),
      headers: remote ? lines.map(fill) : [],
    },
    secrets,
  };
}
