import { describe, expect, it } from "vitest";
import { pickModelForProvider } from "@/domain/agentProfile/pickModelForProvider";
import type { ProviderModelCatalog } from "@/domain/agentProfile/providerModelCatalog";

const catalog: ProviderModelCatalog[] = [
  {
    providerId: "claude_code",
    providerLabel: "Claude Code",
    models: [
      {
        modelId: "claude-sonnet-4-5",
        label: "Sonnet",
        supportedReasoningEfforts: ["low", "medium", "high"],
      },
    ],
  },
  {
    providerId: "generic",
    providerLabel: "Generic",
    models: [
      {
        modelId: "generic-default",
        label: "Default",
        supportedReasoningEfforts: ["medium"],
      },
    ],
  },
];

describe("pickModelForProvider", () => {
  it("switches model and reasoning when provider changes", () => {
    const picked = pickModelForProvider(catalog, "generic", "claude-sonnet-4-5", "high");
    expect(picked.modelId).toBe("generic-default");
    expect(picked.reasoningEffort).toBe("medium");
  });
});
