import { beforeEach, describe, expect, it, vi } from "vitest";

const UI_STORAGE_KEY = "orch-studio-ui";

describe("i18n module init", () => {
  beforeEach(() => {
    vi.resetModules();
    localStorage.clear();
  });

  it("reads persisted locale from localStorage before initializing i18next", async () => {
    localStorage.setItem(UI_STORAGE_KEY, JSON.stringify({ state: { locale: "pt-BR" } }));
    const { default: i18n } = await import("@/i18n");
    expect(i18n.language).toBe("pt-BR");
  });
});
