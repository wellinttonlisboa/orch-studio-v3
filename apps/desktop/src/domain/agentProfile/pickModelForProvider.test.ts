import { describe, expect, it } from "vitest";
import { pickModelForProvider } from "@/domain/agentProfile/pickModelForProvider";
import type { ProviderModelCatalog } from "@/domain/agentProfile/providerModelCatalog";

const catalog: ProviderModelCatalog[] = [
  {
    providerId: "claude_code",
    providerLabel: "Claude Code",
    models: [
      {
        modelId: "sonnet",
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
        modelId: "default",
        label: "Default",
        supportedReasoningEfforts: ["medium"],
      },
    ],
  },
];

describe("pickModelForProvider", () => {
  it("switches model and reasoning when provider changes", () => {
    const picked = pickModelForProvider(catalog, "generic", "sonnet", "high");
    expect(picked.modelId).toBe("default");
    expect(picked.reasoningEffort).toBe("medium");
  });
});
