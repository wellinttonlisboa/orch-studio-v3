import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { CardSprintSelect } from "@/presentation/features/card-journey/CardSprintSelect";

const calls = vi.hoisted(() => ({ link: vi.fn(async () => {}), unlink: vi.fn(async () => {}) }));

const sprint = (id: string, scope: string, links: string[]) => ({
  id,
  scope,
  projectId: scope === "project" ? "p" : null,
  name: id,
  status: "active",
  linkedCardLinks: links,
});

vi.mock("@/application/gateways", () => {
  const gateway = {
    kind: "http",
    listSprints: async (scope: string) =>
      scope === "project"
        ? [sprint("one", "project", ["p:c1"]), sprint("two", "project", [])]
        : [sprint("all", "global", [])],
    linkCard: calls.link,
    unlinkCard: calls.unlink,
  };
  return { useGateways: () => ({ sprint: gateway }) };
});

vi.mock("@/presentation/components/ui/select", () => ({
  Select: ({
    value,
    onValueChange,
    children,
  }: {
    value: string;
    onValueChange: (value: string) => void;
    children: React.ReactNode;
  }) => (
    <select value={value} onChange={(event) => onValueChange(event.target.value)}>
      {children}
    </select>
  ),
  SelectTrigger: () => null,
  SelectValue: () => null,
  SelectContent: ({ children }: { children: React.ReactNode }) => children,
  SelectItem: ({ value, children }: { value: string; children: React.ReactNode }) => (
    <option value={value}>{children}</option>
  ),
}));

describe("CardSprintSelect", () => {
  beforeEach(() => vi.clearAllMocks());

  it("moves the card out of its sprint and into the picked one", async () => {
    render(
      <QueryClientProvider client={new QueryClient()}>
        <CardSprintSelect projectId="p" cardId="c1" />
      </QueryClientProvider>,
    );
    const select = await screen.findByRole<HTMLSelectElement>("combobox");
    await waitFor(() => expect(select.value).toBe("project:one"));
    fireEvent.change(select, { target: { value: "global:all" } });
    const card = { projectId: "p", cardId: "c1" };
    await waitFor(() => expect(calls.unlink).toHaveBeenCalledWith("project", "p", "one", card));
    expect(calls.link).toHaveBeenCalledWith("global", null, "all", card);
  });
});
