import { describe, expect, it } from "vitest";
import {
  mapStageAgents,
  toStageAgentsBody,
} from "@/infrastructure/transport/mappers/stageAgentsMapper";

describe("stage agents", () => {
  it("sends back only the stages somebody picked something for", () => {
    const agents = mapStageAgents({
      default_provider: "codex_cli",
      stages: [
        {
          stage: "implement",
          provider_slug: "cursor_cli",
          agent: { profile_name: "Implementer", provider_slug: "cursor_cli", origin: "project" },
        },
        { stage: "review", missing_profile: null },
        { stage: "nowhere" },
      ],
    });
    expect(agents.stages.map((row) => row.stage)).toEqual(["implement", "review"]);
    expect(agents.stages[0]?.agent?.origin).toBe("project");
    expect(toStageAgentsBody(agents)).toEqual({
      default_provider: "codex_cli",
      stages: [{ stage: "implement", profile_slug: null, provider_slug: "cursor_cli" }],
    });
  });
});
