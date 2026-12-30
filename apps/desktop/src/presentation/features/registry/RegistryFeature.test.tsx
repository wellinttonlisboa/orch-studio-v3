import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { RegistryOverview } from "@/domain/registry/registryOverview";
import type { SyncPreview } from "@/domain/registry/syncPreview";
import { RegistryFeature } from "@/presentation/features/registry/RegistryFeature";
import "@/i18n";

const overview: RegistryOverview = {
  registries: [
    {
      id: "org-1",
      name: "Sansys Engineering",
      url: "https://github.com/sansys/code-registry",
      displayUrl: "github.com/sansys/code-registry",
      gitRef: "v1.4.0",
      refIsTag: true,
      layer: "organization",
      commit: "a41c9e2",
      commitShort: "a41c9e2",
      lastSyncUnixMs: Date.now() - 2 * 60 * 60 * 1000,
      status: "updates_available",
      errorCode: null,
    },
  ],
  skills: [
    {
      kind: "skill",
      slug: "architecture-ddd",
      description: "Keep domain logic independent of infrastructure",
      version: "1.0.0",
      origin: "organization",
      resolution: "inherited",
      overridesOrigin: null,
      overridesVersion: null,
      pinnedCommit: null,
      pinned: false,
      localOverride: false,
    },
  ],
  rules: [],
  hooks: [],
  workflows: [],
  profiles: [],
  cacheRegistries: 1,
  cacheBytes: 48 * 1024 * 1024,
  lockfile: 'layer = "org"\n',
};

const preview: SyncPreview = {
  fetchedAtUnixMs: Date.now(),
  registriesWithUpdates: 1,
  upToDateLayers: ["user"],
  incomingCommits: [
    {
      sha: "e82f17b",
      shaShort: "e82f17b",
      layer: "organization",
      summary: "Add hash checks",
      author: "Ana Souza",
      committedAtUnixMs: Date.now() - 38 * 60 * 1000,
    },
  ],
  changes: [
    {
      kind: "skill",
      slug: "api-contract-first",
      origin: "workspace",
      change: "changed",
      fromVersion: "2.1.0",
      toVersion: "2.2.0",
      localOverridePreserved: true,
    },
  ],
  executableChanges: [
    {
      slug: "verify-before-review",
      layer: "organization",
      before: "./scripts/verify.sh --fast",
      after: "./scripts/verify.sh --strict --check-contracts",
      hash: "a".repeat(64),
      isNew: false,
    },
  ],
  lockfileCurrent: 'commit = "a41c9e2"\n',
  lockfileProposed: 'commit = "e82f17b"\n',
};

const previewSync = vi.hoisted(() => vi.fn());
const overviewFn = vi.hoisted(() => vi.fn());

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    registry: {
      kind: "test",
      overview: overviewFn,
      previewSync,
      addRegistry: vi.fn(),
      removeRegistry: vi.fn(),
      applySync: vi.fn(),
      pinItem: vi.fn(),
      overrideItem: vi.fn(),
      trustExecutables: vi.fn(),
      materialize: vi.fn(),
      listRegistries: vi.fn(),
    },
  }),
}));

vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({
    activeProjectId: "sansys-pay",
    activeProject: { id: "sansys-pay", displayName: "sansys-pay" },
    setActiveProjectId: vi.fn(),
  }),
}));

vi.mock("@/presentation/components/ProjectPicker", () => ({
  ProjectPicker: ({ active }: { active: { displayName: string } }) => (
    <span>{active.displayName}</span>
  ),
}));

function renderPage() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <RegistryFeature />
    </QueryClientProvider>,
  );
}

describe("RegistryFeature", () => {
  it("shows registries and the effective skill", async () => {
    overviewFn.mockResolvedValue(overview);
    renderPage();
    expect(await screen.findByTestId("registry-title")).toHaveTextContent("Registry");
    expect(await screen.findByText("Sansys Engineering")).toBeInTheDocument();
    expect(screen.getByText("architecture-ddd")).toBeInTheDocument();
    expect(screen.getAllByText("Organization").length).toBeGreaterThan(0);
  });

  it("opens the sync sheet with executable approval", async () => {
    overviewFn.mockResolvedValue(overview);
    previewSync.mockResolvedValue(preview);
    renderPage();
    await screen.findByTestId("registry-sync");
    fireEvent.click(screen.getByTestId("registry-sync"));
    await waitFor(() => {
      expect(screen.getByTestId("registry-sync-sheet")).toBeInTheDocument();
    });
    expect(screen.getByText("Review registry sync")).toBeInTheDocument();
    expect(screen.getByTestId("registry-approve-trust")).toBeInTheDocument();
    expect(screen.getByTestId("registry-keep-pinned")).toBeInTheDocument();
  });
});
