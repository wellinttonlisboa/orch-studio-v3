import { describe, expect, it } from "vitest";
import en from "@/i18n/locales/en.json";
import es from "@/i18n/locales/es.json";
import ptBR from "@/i18n/locales/pt-BR.json";

function keysOf(record: Record<string, string>): string[] {
  return Object.keys(record).sort();
}

describe("i18n locale key parity", () => {
  it("matches English keys in pt-BR and es", () => {
    const enKeys = keysOf(en);
    expect(keysOf(ptBR)).toEqual(enKeys);
    expect(keysOf(es)).toEqual(enKeys);
  });
});
