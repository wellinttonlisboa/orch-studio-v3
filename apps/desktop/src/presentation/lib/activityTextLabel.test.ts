import { afterEach, describe, expect, it } from "vitest";
import i18n from "@/i18n";
import { activityTextLabel } from "@/presentation/lib/activityTextLabel";

describe("activityTextLabel", () => {
  afterEach(() => i18n.changeLanguage("en"));

  it("shows the words of a person or of a program as they are", () => {
    expect(activityTextLabel({ kind: "written", text: "cargo test" }, i18n.t)).toBe("cargo test");
  });

  it("says a message and its tokens in the language of the person", async () => {
    await i18n.changeLanguage("pt-BR");
    const text = {
      kind: "message",
      code: "activity.card_run",
      values: { stage: "review" },
    } as const;
    expect(activityTextLabel(text, i18n.t)).toBe("Execução do agente em Revisar");
  });

  it("explains why a run failed with the message of its code", () => {
    const text = {
      kind: "message",
      code: "agent_run.usage_limit",
      values: { subject: "" },
    } as const;
    expect(activityTextLabel(text, i18n.t)).not.toContain("agent_run");
  });
});
