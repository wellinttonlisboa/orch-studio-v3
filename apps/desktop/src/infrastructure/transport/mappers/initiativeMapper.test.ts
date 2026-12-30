import { describe, expect, it } from "vitest";
import { mapInitiative } from "@/infrastructure/transport/mappers/initiativeMapper";

describe("mapInitiative", () => {
  it("maps snake_case wire fields to the domain", () => {
    const mapped = mapInitiative({
      id: "INIT-1",
      title: "Pix",
      workspace_id: "sansys",
      project_ids: ["shared", "pay"],
      prompt: "Add Pix",
      status: "awaiting_contract_approval",
      contracts: [{ kind: "openapi", path: "contracts/openapi.yaml", body: "openapi: 3.1.0" }],
      checks: [{ kind: "openapi_valid", passed: true, detail: "1 endpoint" }],
      children: [
        {
          project_id: "shared",
          card_id: null,
          title: "Publish",
          wave: 1,
          producer: true,
          depends_on: [],
          status: "waiting",
          worktree_path: null,
          branch: null,
          run_id: null,
        },
      ],
      changeset: [],
      feedback: null,
      provider_slug: "claude_code",
      created_at_unix_ms: 10,
      approved_at_unix_ms: null,
      registry_commit: null,
      repos_done: 0,
      current_wave: 1,
      notes: [{ at_unix_ms: 11, code: "initiative.activity.drafted", subject: "" }],
    });
    expect(mapped.workspaceId).toBe("sansys");
    expect(mapped.status).toBe("awaiting_contract_approval");
    expect(mapped.contracts[0]?.kind).toBe("openapi");
    expect(mapped.children[0]?.projectId).toBe("shared");
    expect(mapped.notes[0]?.code).toBe("initiative.activity.drafted");
  });
});
