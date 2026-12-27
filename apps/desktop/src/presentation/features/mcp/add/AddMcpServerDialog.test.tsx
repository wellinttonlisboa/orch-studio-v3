import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { McpRegistryServer } from "@/domain/mcp/mcpRegistry";
import { AddMcpServerDialog } from "@/presentation/features/mcp/add/AddMcpServerDialog";
import "@/i18n";

const input = { description: "", secret: false, required: false, default: null, choices: [] };
const elastic: McpRegistryServer = {
  name: "io.github.who/elastic",
  title: "Elastic",
  description: "Searches things",
  version: "1.0",
  publisherKind: "github",
  publisher: "who",
  repository: "https://github.com/who/elastic",
  publishedAt: "2026-12-04T10:00:00Z",
  recommended: null,
  options: [
    {
      source: "pypi",
      transport: {
        kind: "stdio",
        command: "uvx",
        args: ["elastic==1.0"],
        env: ["ES_URL={{ES_URL}}", "ES_KEY={{ES_KEY}}", "SIZE={{SIZE}}"],
        url: null,
        headers: [],
      },
      inputs: [
        { ...input, id: "ES_URL", required: true, description: "Where it is" },
        { ...input, id: "ES_KEY", secret: true },
        { ...input, id: "SIZE", default: "10" },
      ],
      programMissing: true,
    },
  ],
};

const mcp = { listMcpCatalog: vi.fn(), searchMcpRegistry: vi.fn(), addMcpServer: vi.fn() };
const externalLinks = { open: vi.fn() };
vi.mock("@/application/gateways", () => ({ useGateways: () => ({ mcp, externalLinks }) }));

const onAdded = vi.fn();

async function search(text: string) {
  render(
    <QueryClientProvider client={createQueryClient()}>
      <AddMcpServerDialog projectId={null} servers={[]} onClose={vi.fn()} onAdded={onAdded} />
    </QueryClientProvider>,
  );
  const tab = screen.getByRole("tab", { name: "MCP registry" });
  fireEvent.mouseDown(tab, { button: 0 });
  expect(await screen.findByText("Search the whole MCP registry")).toBeInTheDocument();
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: text } });
}

describe("servers of the registry in AddMcpServerDialog", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mcp.listMcpCatalog.mockResolvedValue([]);
  });

  it("shows what will run before adding it, with the key apart", async () => {
    mcp.searchMcpRegistry.mockResolvedValue({ servers: [elastic], next: null });
    mcp.addMcpServer.mockResolvedValue({ id: "elastic" });
    await search("elastic");
    fireEvent.click(await screen.findByRole("button", { name: "Review and add Elastic" }));
    expect(mcp.searchMcpRegistry).toHaveBeenCalledExactlyOnceWith("elastic", null);
    expect(screen.getByText("uvx elastic==1.0")).toBeInTheDocument();
    expect(screen.getByText("uv is missing on this computer")).toBeInTheDocument();

    const add = screen.getByRole("button", { name: "Add anyway" });
    expect(add).toBeDisabled();
    fireEvent.change(screen.getByLabelText("ES_URL"), { target: { value: "http://es" } });
    fireEvent.change(screen.getByLabelText("ES_KEY (optional)"), { target: { value: "k3y" } });
    expect(mcp.addMcpServer).not.toHaveBeenCalled();
    fireEvent.click(add);
    await waitFor(() => expect(onAdded).toHaveBeenCalled());
    const [project, added] = mcp.addMcpServer.mock.calls[0] ?? [];
    expect(project).toBeNull();
    expect(added).toMatchObject({
      id: "elastic",
      transport: { env: ["ES_URL=http://es"] },
      secrets: [{ entry: "ES_KEY", value: "k3y" }],
    });
  });

  it("gets the next page", async () => {
    const other = { ...elastic, name: "io.github.who/other", title: "Other" };
    mcp.searchMcpRegistry
      .mockResolvedValueOnce({ servers: [elastic], next: "here" })
      .mockResolvedValueOnce({ servers: [other], next: null });
    await search("e s");
    fireEvent.click(await screen.findByRole("button", { name: "Show more" }));
    expect(await screen.findByText("2 results")).toBeInTheDocument();
    expect(mcp.searchMcpRegistry).toHaveBeenLastCalledWith("e s", "here");
    expect(screen.queryByRole("button", { name: "Show more" })).not.toBeInTheDocument();
  });

  it("leads somewhere when nothing is found or the registry is out", async () => {
    mcp.searchMcpRegistry.mockRejectedValueOnce(
      new HttpRequestError("x", 409, { code: "mcp.registry_unreachable" }),
    );
    mcp.searchMcpRegistry.mockResolvedValueOnce({ servers: [], next: null });
    await search("nobody");
    fireEvent.click(await screen.findByRole("button", { name: "Try again" }));
    fireEvent.click(await screen.findByRole("button", { name: "Add manually" }));
    expect(screen.getByRole("tab", { name: "Manual" })).toHaveAttribute("aria-selected", "true");
  });
});
