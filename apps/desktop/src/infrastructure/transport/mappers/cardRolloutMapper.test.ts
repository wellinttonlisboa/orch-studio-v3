import { describe, expect, it } from "vitest";
import { mapCardRollout } from "@/infrastructure/transport/mappers/cardRolloutMapper";

describe("mapCardRollout", () => {
  it("maps rollout DTO snake_case fields to domain", () => {
    const rollout = mapCardRollout({
      card_id: "card-1",
      homolog: {
        environment: "homolog",
        version: "1.0.0-rc1",
        feature_flag: "demo.flag",
        rollout_percentage: 100,
        pipeline_url: "https://ci.example.com/1",
        status: "deployed",
        deployed_at: "2026-01-01T00:00:00Z",
        notes: "ok",
      },
      production: null,
      validations: [
        {
          id: "val-1",
          kind: "regression",
          code: "REGRESSION",
          label: "Regression suite",
          status: "passed",
          evidence_note: "green",
        },
      ],
      release_notes_generated: false,
      postmortem_generated: false,
      has_release_markdown: false,
      has_postmortem_markdown: false,
      requires_postmortem: true,
    });

    expect(rollout).toMatchObject({
      cardId: "card-1",
      homolog: {
        environment: "homolog",
        version: "1.0.0-rc1",
        featureFlag: "demo.flag",
        rolloutPercentage: 100,
        pipelineUrl: "https://ci.example.com/1",
      },
      production: null,
      requiresPostmortem: true,
    });
    expect(rollout.validations[0]?.evidenceNote).toBe("green");
  });
});
