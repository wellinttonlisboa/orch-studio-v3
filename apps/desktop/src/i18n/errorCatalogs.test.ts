import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import en from "@locales/errors/en.json";
import es from "@locales/errors/es.json";
import ptBR from "@locales/errors/pt-BR.json";
import { describe, expect, it } from "vitest";

const CRATES = resolve(process.cwd(), "../../crates");
/** Said by the desktop app itself, when there is no code to look up. */
const OWN = ["http", "unexpected", "unreachable"];

function sources(): string[] {
  return readdirSync(CRATES, { recursive: true, encoding: "utf8" })
    .filter((file) => /[\\/]src[\\/].*\.rs$/.test(file) && !/_tests?\.rs$/.test(file))
    .map(
      (file) => readFileSync(resolve(CRATES, file), "utf8").split("#[cfg(test)]\nmod ")[0] ?? "",
    );
}

function all(text: string, pattern: RegExp): string[] {
  return [...text.matchAll(pattern)].map((match) => match[1] ?? "");
}

/** Every code that the backend can answer with. */
function backendCodes(): Set<string> {
  const code = "[a-z_]+\\.[a-z_]+";
  const files = sources();
  const everything = files.join("\n");
  const codes = files.flatMap((text) => [
    ...all(text, new RegExp(`PortError::(?:invalid|missing|unreadable)\\(\\s*"(${code})"`, "g")),
    ...all(text, new RegExp(`#\\[error\\("(${code})(?:: \\{\\w+\\})?"\\)\\]`, "g")),
    ...all(text, new RegExp(`AgentRunFailure::new\\(\\s*"(${code})"`, "g")),
    ...all(text, new RegExp(`code: "(${code})"`, "g")),
    ...all(text, new RegExp(`const [A-Z_]+: &str =\\s*"(${code})";`, "g")),
    ...all(text, /"((?:internal|api_access|request)\.[a-z_]+)"/g),
  ]);
  // Variants whose value ends the code, such as `agent_profile.invalid_{0}`.
  for (const [, prefix = "", variant] of everything.matchAll(
    /#\[error\("([a-z_]+\.[a-z_]*)\{0\}"\)\]\s*(\w+)/g,
  )) {
    const context = files.filter((text) => text.includes(`Error::${variant}(`)).join("\n");
    const owner = files.find((text) => text.includes(`"${prefix}{0}"`)) ?? "";
    const name = /enum (\w+)/.exec(owner)?.[1];
    const values = all(context, new RegExp(`${name}::${variant}\\(\\s*"([a-z_]+)"`, "g"));
    codes.push(...values.map((value) => `${prefix}${value}`));
  }
  const files_ = /\.(json|toml|md|db|sqlite|enc|key)$/;
  return new Set(codes.filter((found) => !files_.test(found)));
}

describe("messages of the backend codes", () => {
  it("exist in every language", () => {
    const keys = Object.keys(en);
    expect(Object.keys(ptBR)).toEqual(keys);
    expect(Object.keys(es)).toEqual(keys);
  });

  it("cover every code, and nothing else", () => {
    const codes = backendCodes();
    const texts = new Set(Object.keys(en).filter((key) => !OWN.includes(key)));
    expect([...codes].filter((code) => !texts.has(code)).sort()).toEqual([]);
    expect([...texts].filter((key) => !codes.has(key)).sort()).toEqual([]);
  });

  it("only errors with a code reach a request", () => {
    const fixed = sources().flatMap((text) =>
      all(text, /(PortError::(?:Validation|NotFound)\((?:format!|"|\w+\.to_string).{0,60})/g),
    );
    expect(fixed).toEqual([]);
  });
});
