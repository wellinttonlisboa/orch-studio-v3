import { describe, expect, it } from "vitest";
import { describeRequestError } from "@/application/errors/describeRequestError";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import i18n from "@/i18n";
import { supportedLocales } from "@/i18n/supportedLocales";

const accessCodes = [
  "api_access.untrusted_host",
  "api_access.untrusted_origin",
  "api_access.missing_credential",
  "api_access.invalid_credential",
  "api_access.unavailable",
];

function translate(error: unknown, lng: string): string {
  const { keys, values } = describeRequestError(error);
  return i18n.t(keys, { ...values, lng });
}

describe("describeRequestError", () => {
  it.each(accessCodes)("has its own message for %s in every language", (code) => {
    const messages = supportedLocales.map((locale) =>
      translate(new HttpRequestError("raw", 401, { code }), locale),
    );
    expect(new Set(messages).size).toBe(supportedLocales.length);
    for (const message of messages) {
      expect(message).not.toMatch(/raw|errors\.|401/);
    }
  });

  it("falls back to the status for codes without a message", () => {
    const message = translate(new HttpRequestError("raw", 418, { code: "port_error" }), "en");
    expect(message).toContain("418");
  });

  it("describes a server that did not answer", () => {
    expect(describeRequestError(new TypeError("Failed to fetch")).keys).toEqual([
      "errors.unreachable",
    ]);
  });
});
