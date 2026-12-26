import { describe, expect, it } from "vitest";
import { mapEvaluateInteractivePermissionResult } from "@/infrastructure/transport/mappers/approvalsMapper";
import {
  mapVaultSecretMetadata,
  mapVaultSecretUpsertResult,
  mapVaultStatus,
} from "@/infrastructure/transport/mappers/vaultMapper";

describe("vaultMapper", () => {
  it("maps vault status backend_kind to domain backend", () => {
    expect(mapVaultStatus({ backend_kind: "encrypted_local_fallback" }).backend).toBe(
      "encrypted_local_fallback",
    );
  });

  it("maps upsert metadata response and reference", () => {
    const result = mapVaultSecretUpsertResult({
      scope_token: "global",
      key: "OPENAI_API_KEY",
      label: "OpenAI",
      description: null,
      allowed_agent_profile_slugs: ["implementer"],
      reference: "orch://vault/global/OPENAI_API_KEY",
      created_at_unix_ms: 1,
      updated_at_unix_ms: 2,
    });
    expect(result.reference).toBe("orch://vault/global/OPENAI_API_KEY");
    expect(result.metadata.key).toBe("OPENAI_API_KEY");
  });

  it("maps secret metadata snake_case fields", () => {
    const row = mapVaultSecretMetadata({
      scope_token: "project:demo",
      key: "KEY",
      label: "Label",
      description: "desc",
      allowed_agent_profile_slugs: ["implementer"],
      reference: "orch://vault/project/demo/KEY",
      created_at_unix_ms: 10,
      updated_at_unix_ms: 20,
    });
    expect(row.projectId).toBe("demo");
    expect(row.allowedAgentProfileSlugs).toEqual(["implementer"]);
  });
});

describe("approvalsMapper evaluate result", () => {
  it("maps outcome token to allowed boolean", () => {
    expect(
      mapEvaluateInteractivePermissionResult({
        outcome: "allowed",
        approval: null,
      }).allowed,
    ).toBe(true);
    expect(
      mapEvaluateInteractivePermissionResult({
        outcome: "approval_required",
        approval: null,
      }).allowed,
    ).toBe(false);
  });
});
