import { describe, expect, it } from "vitest";
import type { BoardCard } from "@/domain/board/card";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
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

describe("collectNeedsYouItems", () => {
  it("counts health findings and skips checks that passed", () => {
    const items = collectNeedsYouItems({
      ...empty(),
      checks: [check("project_git", "warn"), check("git_cli", "pass"), check("agents_md", "fail")],
    });
    expect(items.map((item) => item.id)).toEqual(["health:project_git", "health:agents_md"]);
  });

  it("does not count an approval or a question twice when attention already has them", () => {
    const items = collectNeedsYouItems({
      ...empty(),
      cards: [card({ id: "c1", title: "Add login page" })],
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
          prompt: "Set up project layout",
          choices: [],
          blocking: true,
          status: "open",
          answer: null,
        },
      ],
      attention: [
        {
          id: "att-ap",
          projectId: "p",
          cardId: "c1",
          subjectId: "ap1",
          kind: "pending_approval",
          severity: "warn",
          targetRoute: "/board",
          targetTab: "refine",
          title: "Approval",
          createdAtUnixMs: 1,
          acknowledgedAtUnixMs: null,
        },
        {
          id: "att-q",
          projectId: "p",
          cardId: "c1",
          subjectId: "q1",
          kind: "blocking_question",
          severity: "warn",
          targetRoute: "/board",
          targetTab: "live",
          title: "Question",
          createdAtUnixMs: 1,
          acknowledgedAtUnixMs: null,
        },
      ],
    });
    expect(items.map((item) => item.group)).toEqual(["board", "conversations"]);
  });

  it("asks before a merged card worktree is removed", () => {
    const items = collectNeedsYouItems({
      ...empty(),
      cards: [card({ id: "c1", title: "Pix retries" })],
      worktreeAsks: [
        {
          projectId: "p",
          cardId: "c1",
          humanId: "SP-1",
          branch: "card/sp-1-pix-retries",
          path: ".code/worktrees/card-sp-1",
          dirty: false,
          reason: "merged",
        },
      ],
    });
    expect(items).toEqual([
      {
        id: "worktree:c1",
        group: "worktree",
        cardId: "c1",
        cardTitle: "Pix retries",
        path: ".code/worktrees/card-sp-1",
        dirty: false,
      },
    ]);
  });
});
