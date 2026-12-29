import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import type { DoctorReport } from "@/domain/doctor/doctorReport";
import { HealthReport } from "@/presentation/features/project-health/HealthReport";

const gateway = vi.hoisted(() => ({
  runDoctor: vi.fn(),
  repairProject: vi.fn(),
  activate: vi.fn(async () => undefined),
  navigate: vi.fn(async () => undefined),
}));

vi.mock("@tanstack/react-router", () => ({ useNavigate: () => gateway.navigate }));
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    doctor: { runDoctor: gateway.runDoctor, repairProject: gateway.repairProject },
    project: { kind: "http" },
  }),
}));
vi.mock("@/application/useCases/useProjectCatalogMutations", () => ({
  useProjectCatalogMutations: () => ({ activateProject: { mutateAsync: gateway.activate } }),
}));
vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({ data: { agents: [{ kind: "codex", displayName: "Codex" }] } }),
}));
vi.mock("@/presentation/features/bottom-panel/useBottomTerminals", () => ({
  useBottomTerminals: () => ({ open: vi.fn() }),
}));

const passed = (id: string, own: Partial<DoctorCheck> = {}): DoctorCheck => ({
  id,
  category: "workspace",
  severity: "pass",
  ...own,
});
const RULES = passed("agents_md", { severity: "fail", remedy: "create_agent_rules" });
const CONSTITUTION = passed("project_constitution", {
  severity: "warn",
  remedy: "create_constitution",
});
const AGENT = passed("agent_codex", { category: "agents", detail: "1.2", subtitle: "/bin/codex" });

function report(...checks: DoctorCheck[]): DoctorReport {
  const count = (severity: string) => checks.filter((own) => own.severity === severity).length;
  return {
    overallStatus: "healthy",
    passCount: count("pass"),
    warnCount: count("warn"),
    failCount: count("fail"),
    checks,
    checkedAtEpochMs: 1,
  };
}

const place = { id: "shop", path: "/x/shop", shortPath: "~/shop", branches: ["main"] };
const onLeave = vi.fn();
const show = () =>
  render(
    <QueryClientProvider client={new QueryClient()}>
      <HealthReport place={place} onLeave={onLeave} />
    </QueryClientProvider>,
  );

describe("health of a project", () => {
  beforeEach(() => vi.clearAllMocks());

  it("solves all that the app can, one at a time, and checks again", async () => {
    gateway.runDoctor.mockResolvedValueOnce(report(RULES, CONSTITUTION, AGENT));
    gateway.runDoctor.mockResolvedValue(report(AGENT));
    const waits: (() => void)[] = [];
    gateway.repairProject.mockImplementation(
      () => new Promise<void>((resolve) => waits.push(resolve)),
    );
    show();
    fireEvent.click(await screen.findByTestId("health-fix-all"));
    await waitFor(() => expect(waits).toHaveLength(1));
    expect(gateway.repairProject).toHaveBeenLastCalledWith("shop", "create_agent_rules");
    expect(screen.queryByTestId("health-remedy-create_constitution")).toBeNull();
    waits[0]?.();
    await within(screen.getByTestId("health-problem-agents_md")).findByText("health.fixed");
    await waitFor(() => expect(waits).toHaveLength(2));
    waits[1]?.();
    await screen.findByText("health.fine.title");
    expect(screen.queryByTestId("health-problem-agents_md")).toBeNull();
    expect(screen.getByText("Codex")).toBeInTheDocument();
  });

  it("leads to where a person solves the rest", async () => {
    gateway.runDoctor.mockResolvedValue(
      report(passed("project_mcp", { severity: "fail", remedy: "open_mcp" }), AGENT),
    );
    show();
    fireEvent.click(await screen.findByTestId("health-remedy-open_mcp"));
    await waitFor(() => expect(gateway.navigate).toHaveBeenCalledWith({ to: "/mcp" }));
    expect(gateway.activate).toHaveBeenCalledWith("shop");
    expect(onLeave).toHaveBeenCalled();
    expect(screen.queryByTestId("health-fix-all")).toBeNull();
    fireEvent.click(screen.getByTestId("health-passed"));
    expect(screen.getByText("/bin/codex")).toBeInTheDocument();
  });
});
