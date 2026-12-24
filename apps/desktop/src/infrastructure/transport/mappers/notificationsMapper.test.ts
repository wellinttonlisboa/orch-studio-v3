import { describe, expect, it } from "vitest";
import { mapAttentionItem } from "@/infrastructure/transport/mappers/notificationsMapper";

describe("mapAttentionItem", () => {
  it("maps severity and navigation targets", () => {
    const item = mapAttentionItem({
      id: "approval-1",
      project_id: "proj",
      card_id: "card-1",
      kind: "pending_approval",
      severity: "warning",
      target_route: "/board/card-1",
      target_tab: "refine",
      title: "Approval: spec",
      created_at_unix_ms: 1,
      acknowledged_at_unix_ms: null,
    });
    expect(item).toMatchObject({
      severity: "warning",
      targetRoute: "/board/card-1",
      targetTab: "refine",
      projectId: "proj",
    });
  });
});
