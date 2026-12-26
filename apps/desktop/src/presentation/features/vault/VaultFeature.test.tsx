import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { VaultFeature } from "@/presentation/features/vault/VaultFeature";

vi.mock("@/application/useCases/useFeatureScope", () => ({
  useFeatureScope: () => ({
    scope: "global" as const,
    setScope: vi.fn(),
    activeProjectId: null,
    projectLabel: "Global",
    canUseProjectScope: false,
  }),
}));

vi.mock("@/application/useCases/agentProfile/useListAgentProfiles", () => ({
  useListAgentProfiles: () => ({
    data: [{ slug: "refiner", name: "Refiner" }],
  }),
}));

vi.mock("@/application/useCases/vault/useListVaultSecrets", () => ({
  useListVaultSecrets: () => ({
    data: [
      {
        scopeToken: "global",
        projectId: null,
        key: "API_TOKEN",
        label: "API token",
        description: null,
        allowedAgentProfileSlugs: ["refiner"],
        reference: "vault:global/API_TOKEN",
        createdAtUnixMs: 0,
        updatedAtUnixMs: 0,
      },
    ],
  }),
}));

vi.mock("@/application/useCases/vault/useVaultStatus", () => ({
  useVaultStatus: () => ({
    data: { backend: "os_keychain" as const },
  }),
}));

vi.mock("@/application/useCases/vault/useUpsertVaultSecret", () => ({
  useUpsertVaultSecret: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/vault/useDeleteVaultSecret", () => ({
  useDeleteVaultSecret: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

function Wrapper({ children }: { children: ReactNode }) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return <QueryClientProvider client={client}>{children}</QueryClientProvider>;
}

describe("VaultFeature", () => {
  it("renders scope switcher and lists secrets", () => {
    render(<VaultFeature />, { wrapper: Wrapper });
    expect(screen.getByTestId("vault-feature")).toBeInTheDocument();
    expect(screen.getByTestId("vault-scope-switcher")).toBeInTheDocument();
    expect(screen.getByTestId("vault-backend-badge")).toBeInTheDocument();
    expect(screen.getByText("API token")).toBeInTheDocument();
  });
});
