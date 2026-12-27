import { describe, expect, it } from "vitest";
import i18n from "@/i18n";
import {
  findSettings,
  SETTINGS_SECTIONS,
  sectionsOf,
} from "@/presentation/features/settings/settingsCatalog";

const text = (key: string) => i18n.t(key, { lng: "pt-BR" });

describe("settingsCatalog", () => {
  it("keeps in the general level what is of the computer", () => {
    const project = sectionsOf("project").map((section) => section.id);
    expect(project).toContain("verifications");
    expect(project).not.toContain("appearance");
    expect(sectionsOf("general").map((section) => section.id)).not.toContain("verifications");
  });

  it("finds a setting in both levels, with or without accents", () => {
    const found = findSettings("PERMISSAO", ["project", "general"], text);
    const rows = found.filter((own) => own.entry?.id === "conversation.permission");
    expect(rows.map((own) => own.scope)).toEqual(["project", "general"]);
    expect(findSettings("permissao", ["general"], text).every((o) => o.scope === "general")).toBe(
      true,
    );
  });

  it("has words for everything it names", () => {
    for (const section of SETTINGS_SECTIONS) {
      const keys = [
        `settings.sections.${section.id}`,
        `settings.words.${section.id}`,
        ...section.entries.map((entry) => entry.titleKey),
      ];
      expect(keys.filter((key) => !i18n.exists(key))).toEqual([]);
    }
  });
});
