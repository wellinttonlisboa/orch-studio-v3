import { describe, expect, it } from "vitest";
import en from "@/i18n/locales/en.json";
import es from "@/i18n/locales/es.json";
import ptBR from "@/i18n/locales/pt-BR.json";

const catalogUiKeys = [
  "action.cancel",
  "action.delete",
  "state.loading",
  "state.error",
  "shell.nav.expand",
  "shell.nav.collapse",
  "ui.dialog.close",
] as const;

describe("UI catalog i18n keys", () => {
  it("exists in en, pt-BR, and es", () => {
    for (const key of catalogUiKeys) {
      expect(en[key]).toBeTruthy();
      expect(ptBR[key]).toBeTruthy();
      expect(es[key]).toBeTruthy();
    }
  });
});
