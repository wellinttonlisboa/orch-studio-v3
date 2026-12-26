import { describe, expect, it } from "vitest";
import { parseCardStatus } from "@/domain/board/cardStatus";
import { mapRuleSyncReport } from "@/infrastructure/transport/mappers/agentMapper";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";
import { mapDoctorReport } from "@/infrastructure/transport/mappers/doctorMapper";
import { mapGitChangedFile } from "@/infrastructure/transport/mappers/gitMapper";

describe("mapRuleSyncReport", () => {
  it("maps snake_case DTO fields", () => {
    const report = mapRuleSyncReport({
      project_id: "p1",
      entries: [
        {
          kind: "cursor_cli",
          written: [{ relative_path: ".cursor/rules/orch-studio.mdc", action: "written" }],
          unchanged: [],
          errors: [],
        },
      ],
    });
    expect(report.projectId).toBe("p1");
    expect(report.entries[0]?.written[0]?.relativePath).toContain("orch-studio");
  });
});

describe("parseCardStatus", () => {
  it("accepts stable wire tokens", () => {
    expect(parseCardStatus("with_agent")).toBe("with_agent");
    expect(parseCardStatus("staging")).toBe("staging");
    expect(parseCardStatus("done")).toBe("done");
  });

  it("maps legacy v1 tokens", () => {
    expect(parseCardStatus("in_progress")).toBe("with_agent");
    expect(parseCardStatus("blocked")).toBe("with_you");
    expect(parseCardStatus("backlog")).toBe("waiting");
  });

  it("rejects unknown tokens", () => {
    expect(parseCardStatus("todo")).toBeNull();
  });
});

describe("mapBoardCard", () => {
  it("maps DTO fields to domain card", () => {
    const card = mapBoardCard({
      id: "c1",
      title: "Ship slice",
      status: "blocked",
      description: "",
      card_type: "feature",
      card_size: "medium",
      phase: "specify",
      active_phases: ["specify", "analysis", "tasks"],
      sprint_id: null,
      spec_dir: ".orch-v3/specs/c1",
      approved_gates: ["spec"],
      owner_handle: "dev",
      label_ids: ["lbl1"],
    });
    expect(card).toMatchObject({
      id: "c1",
      title: "Ship slice",
      status: "with_you",
      description: "",
      cardType: "feature",
      phase: "specify",
      approvedGates: ["spec"],
      ownerHandle: "dev",
      labelIds: ["lbl1"],
    });
  });
});

describe("mapDoctorReport", () => {
  it("maps agent installed checks with display name and subtitle", () => {
    const report = mapDoctorReport({
      project_id: null,
      overall_status: "healthy",
      pass_count: 1,
      warn_count: 0,
      fail_count: 0,
      checked_at_epoch_ms: 1,
      checks: [
        {
          id: "agent_cursor_cli",
          category: "agents",
          severity: "pass",
          title_key: "doctor.agent_installed.title",
          detail: "Cursor CLI",
          subtitle: "2025.1 · /usr/bin/cursor",
          remediation_key: null,
        },
      ],
    });

    expect(report.checks[0]).toMatchObject({
      titleKey: "doctor.agent_installed.title",
      detail: "Cursor CLI",
      subtitle: "2025.1 · /usr/bin/cursor",
    });
  });
});

describe("mapGitChangedFile", () => {
  it("falls back modified for unknown kinds", () => {
    const file = mapGitChangedFile({ path: "src/a.ts", kind: "unknown" });
    expect(file.kind).toBe("modified");
  });
});
