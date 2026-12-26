import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { McpServerOverview } from "@/domain/mcp/mcp";
import { McpConnectedTab } from "@/presentation/features/mcp/McpConnectedTab";
import "@/i18n";

const hub: McpServerOverview = {
  id: "hub",
  displayName: "Hub",
  scopeKind: "project",
  projectId: "demo",
  enabled: true,
  transport: {
    kind: "http",
    command: null,
    args: [],
    env: [],
    url: "https://hub.example/mcp",
    headers: [],
  },
  status: "ready",
  keys: [],
  check: {
    failure: null,
    detail: null,
    tools: [
      { name: "get_doc", description: "", access: "read", allowed: true },
      { name: "create_doc", description: "", access: "write", allowed: false },
    ],
  },
  checkedAt: 1,
  session: null,
};
const catalogEntry = {
  id: "github",
  name: "GitHub",
  publisher: "GitHub",
  official: true,
  category: "code",
  icon: "github",
  transport: { ...hub.transport, url: "https://github.example/mcp" },
  inputs: [{ id: "token", secret: true, required: true }],
  signIn: "none",
  setupUrl: null,
};
const mcp = {
  kind: "http",
  listMcpServers: vi.fn(),
  listMcpCatalog: vi.fn(),
  addCatalogMcpServer: vi.fn(),
  checkMcpServer: vi.fn(),
  setMcpToolAllowed: vi.fn(),
  beginMcpSignIn: vi.fn(),
  getMcpSignIn: vi.fn(),
};
const externalLinks = { open: vi.fn() };

vi.mock("@/application/gateways", () => ({ useGateways: () => ({ mcp, externalLinks }) }));
vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({ activeProjectId: "demo" }),
}));

function show(project: McpServerOverview[]) {
  mcp.listMcpServers.mockImplementation(async (id: string | null) => (id ? project : []));
  mcp.listMcpCatalog.mockResolvedValue([catalogEntry]);
  render(
    <QueryClientProvider client={createQueryClient()}>
      <McpConnectedTab />
    </QueryClientProvider>,
  );
}

describe("McpConnectedTab", () => {
  beforeEach(() => vi.clearAllMocks());

  it("lets a person allow a writing tool", async () => {
    show([hub]);
    expect(await screen.findByText("1 of 2 tools allowed")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Details of Hub" }));
    const writing = screen.getByRole("switch", { name: "Allow create_doc" });
    expect(writing).not.toBeChecked();
    fireEvent.click(writing);
    await waitFor(() =>
      expect(mcp.setMcpToolAllowed).toHaveBeenCalledWith(
        { projectId: "demo", id: "hub" },
        "create_doc",
        true,
      ),
    );
  });

  it("asks for the key of a recommended server, adds it and tests it", async () => {
    const added = { ...hub, id: "github", displayName: "GitHub", scopeKind: "global" as const };
    mcp.addCatalogMcpServer.mockResolvedValue(added);
    mcp.checkMcpServer.mockResolvedValue(hub.check);
    show([]);
    fireEvent.click(await screen.findByRole("button", { name: "Add server" }));
    fireEvent.click(await screen.findByRole("button", { name: "Add GitHub" }));
    const add = screen.getByRole("button", { name: "Add and test" });
    expect(add).toBeDisabled();
    fireEvent.change(screen.getByLabelText("GitHub personal access token"), {
      target: { value: "t0ken" },
    });
    fireEvent.click(add);
    await waitFor(() =>
      expect(mcp.checkMcpServer).toHaveBeenCalledWith({ projectId: null, id: "github" }),
    );
    expect(mcp.addCatalogMcpServer).toHaveBeenCalledWith(null, "github", { token: "t0ken" });
  });

  it("signs in through the browser and tests the server again", async () => {
    const waiting = { state: "waiting", detail: null, link: "https://go.example", redirect: "r" };
    mcp.beginMcpSignIn.mockResolvedValue(waiting);
    mcp.getMcpSignIn.mockResolvedValue({ ...waiting, state: "done" });
    mcp.checkMcpServer.mockResolvedValue(hub.check);
    show([{ ...hub, status: "needs_sign_in", check: null }]);
    fireEvent.click(await screen.findByRole("button", { name: "Sign in" }));
    expect(
      await screen.findByText(/You are signed in to Hub/, {}, { timeout: 4000 }),
    ).toBeVisible();
    expect(externalLinks.open).toHaveBeenCalledExactlyOnceWith("https://go.example");
    expect(mcp.checkMcpServer).toHaveBeenCalledOnce();
  });

  it("asks for an app when the service only accepts registered ones", async () => {
    const refusal = { code: "mcp.app_required", subject: "http://127.0.0.1:47318/back" };
    mcp.beginMcpSignIn.mockRejectedValue(new HttpRequestError("409", 409, refusal));
    show([{ ...hub, status: "needs_sign_in", check: null }]);
    fireEvent.click(await screen.findByRole("button", { name: "Sign in" }));
    expect(await screen.findByLabelText("Return address")).toHaveValue(refusal.subject);
    fireEvent.change(screen.getByLabelText("Client id"), { target: { value: "app-1" } });
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Sign in" }));
    await waitFor(() =>
      expect(mcp.beginMcpSignIn).toHaveBeenLastCalledWith(
        { projectId: "demo", id: "hub" },
        expect.objectContaining({ clientId: "app-1" }),
      ),
    );
  });
});
