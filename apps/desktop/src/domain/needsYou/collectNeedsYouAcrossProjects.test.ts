import { describe, expect, it } from "vitest";
import type { BoardCard } from "@/domain/board/card";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import { collectNeedsYouAcrossProjects } from "@/domain/needsYou/collectNeedsYouAcrossProjects";
import { collectNeedsYouItems } from "@/domain/needsYou/collectNeedsYouItems";
import type { NeedsYouSources } from "@/domain/needsYou/needsYouSources";

const card = (own: Partial<BoardCard> & Pick<BoardCard, "id" | "title">): BoardCard => ({
  humanId: null,
  description: "",
  cardSize: "medium",
  stage: "specify",
  sprintId: null,
  specDir: "",
  approvedGates: [],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "needs_you",
  needsYouReason: null,
  stages: [],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: null,
  ...own,
});

const check = (id: string, severity: DoctorCheck["severity"]): DoctorCheck => ({
  id,
  category: "workspace",
  severity,
});

const empty = (): NeedsYouSources => ({
  cards: [],
  checks: [],
  approvals: [],
  questions: [],
  attention: [],
  permissions: [],
});

/** Checks the real doctor reported for a folder with no Git, board, or agent rules. */
const freshFolderChecks: DoctorCheck[] = [
  { id: "git_cli", category: "toolchain", severity: "pass" },
  { id: "workspace_writable", category: "environment", severity: "pass" },
  { id: "no_agent", category: "agents", severity: "fail" },
  { id: "project_directory", category: "workspace", severity: "pass" },
  { id: "project_writable", category: "workspace", severity: "pass" },
  { id: "project_git", category: "git", severity: "warn" },
  { id: "project_folder", category: "workspace", severity: "fail" },
  { id: "agents_md", category: "workspace", severity: "fail" },
  { id: "project_mcp", category: "workspace", severity: "pass" },
];

describe("collectNeedsYouAcrossProjects", () => {
  it("counts a fresh folder the same way the Inbox counts that project", () => {
    const sources = { ...empty(), checks: freshFolderChecks };
    const inbox = collectNeedsYouItems(sources);
    const across = collectNeedsYouAcrossProjects([{ projectId: "folder", ...sources }]);
    expect(inbox.map((item) => item.id)).toEqual([
      "health:no_agent",
      "health:project_git",
      "health:project_folder",
      "health:agents_md",
    ]);
    expect(across).toHaveLength(inbox.length);
    expect(across.map((own) => own.item.id)).toEqual(inbox.map((item) => item.id));
  });

  it("adds the waiting items of every registered project", () => {
    const items = collectNeedsYouAcrossProjects([
      {
        projectId: "fresh",
        ...empty(),
        checks: [check("project_git", "warn"), check("project_folder", "fail")],
      },
      {
        projectId: "shop",
        ...empty(),
        cards: [card({ id: "c1", title: "Pay", needsYouReason: "unresolved_clarification" })],
        approvals: [
          {
            id: "ap1",
            cardId: "c1",
            scopeToken: "s",
            scopeLabel: "Refine",
            status: "pending",
            required: true,
            requestedBy: "agent",
            decidedBy: null,
            rationale: null,
          },
        ],
        questions: [
          {
            id: "q1",
            cardId: "c1",
            prompt: "Which rounding?",
            choices: [],
            blocking: true,
            status: "open",
            answer: null,
          },
        ],
        attention: [
          {
            id: "fail",
            projectId: "shop",
            cardId: "c1",
            subjectId: null,
            kind: "failed_run",
            severity: "warning",
            targetRoute: "/board/c1",
            targetTab: null,
            title: "Run failed",
            createdAtUnixMs: 1,
            acknowledgedAtUnixMs: null,
          },
        ],
        permissions: [
          {
            id: "perm",
            projectId: "shop",
            agentProfileSlug: "coder",
            stage: "implement",
            actionKind: "shell_command",
            target: "npm test",
            commandOrDetail: "npm test",
            riskRationale: "runs a command",
            permissionCeilingMode: "approval_required",
            status: "pending",
            sessionGrantActive: false,
            decidedBy: null,
            decisionRationale: null,
            createdAtUnixMs: 1,
            updatedAtUnixMs: 1,
          },
        ],
      },
    ]);
    expect(items.map((own) => `${own.projectId}:${own.item.id}`)).toEqual([
      "fresh:health:project_git",
      "fresh:health:project_folder",
      "shop:board:approval:ap1",
      "shop:board:clarification:c1",
      "shop:conversations:q1",
      "shop:attention:fail",
      "shop:permissions:perm",
    ]);
  });
});
