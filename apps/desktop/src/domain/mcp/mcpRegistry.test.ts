import { describe, expect, it } from "vitest";
import {
  inputFromRegistry,
  isRegistryOptionFilled,
  type McpRegistryInput,
  type McpRegistryOption,
  type McpRegistryServer,
  registryAccess,
  registryRunLine,
  registryServerId,
  startingValues,
} from "@/domain/mcp/mcpRegistry";

const input = (id: string, own: Partial<McpRegistryInput> = {}): McpRegistryInput => ({
  id,
  description: "",
  secret: false,
  required: false,
  default: null,
  choices: [],
  ...own,
});
const local: McpRegistryOption = {
  source: "npm",
  transport: {
    kind: "stdio",
    command: "npx",
    args: ["-y", "it@1.0", "--root", "{{root}}"],
    env: ["URL={{URL}}", "KEY={{KEY}}", "SIZE={{SIZE}}", "MODE=safe"],
    url: null,
    headers: [],
  },
  inputs: [
    input("root", { required: true }),
    input("URL", { required: true, default: "http://localhost" }),
    input("KEY", { secret: true }),
    input("SIZE", { default: "10" }),
  ],
  programMissing: false,
};
const server: McpRegistryServer = {
  name: "io.github.who/it.now",
  title: "It",
  description: "",
  version: "1.0",
  publisherKind: "github",
  publisher: "who",
  repository: null,
  publishedAt: null,
  recommended: null,
  options: [local],
};

describe("servers of the MCP registry", () => {
  it("keeps secrets apart and leaves out what was not typed", () => {
    const values = { ...startingValues(local), root: "/my data" };
    expect(values).toEqual({ URL: "http://localhost", root: "/my data" });
    expect(isRegistryOptionFilled(local, values)).toBe(true);
    const added = inputFromRegistry(server, local, { ...values, KEY: " s3cret " }, ["it-now"]);
    expect(added.id).toBe("it-now-2");
    expect(added.transport.args).toEqual(["-y", "it@1.0", "--root", "/my data"]);
    expect(added.transport.env).toEqual(["URL=http://localhost", "MODE=safe"]);
    expect(added.secrets).toEqual([{ entry: "KEY", value: "s3cret" }]);
  });

  it("keeps the whole header in the vault when part of it is secret", () => {
    const remote: McpRegistryOption = {
      source: "remote",
      transport: {
        kind: "http",
        command: null,
        args: [],
        env: [],
        url: "https://{{region}}.example/mcp",
        headers: ["Authorization: Bearer {{token}}"],
      },
      inputs: [input("region", { required: true }), input("token", { secret: true })],
      programMissing: false,
    };
    const added = inputFromRegistry(server, remote, { region: "eu", token: "abc" }, []);
    expect(added.transport).toMatchObject({ url: "https://eu.example/mcp", headers: [] });
    expect(added.secrets).toEqual([{ entry: "Authorization", value: "Bearer abc" }]);
  });

  it("shows what will run, and what is still to be typed", () => {
    expect(registryRunLine(local, {})).toBe("npx -y it@1.0 --root <root>");
  });

  it("says what has to be at hand", () => {
    const access = (own: Partial<McpRegistryOption>) =>
      registryAccess({ ...local, inputs: [], ...own });
    expect(access({})).toBe("none");
    expect(access({ source: "remote" })).toBe("maySignIn");
    expect(access({ inputs: [input("a")] })).toBe("optional");
    expect(access({ inputs: [input("a", { required: true, secret: true })] })).toBe("key");
    expect(registryAccess(local)).toBe("values");
  });

  it("makes an id out of any name", () => {
    expect(registryServerId("com.who/@@@", [])).toBe("server");
  });
});
