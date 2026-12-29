import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import en from "@/i18n/locales/en.json";

const CRATES = resolve(process.cwd(), "../../crates");
const SOURCE = readdirSync(CRATES, { recursive: true, encoding: "utf8" })
  .filter((file) => /[\\/]src[\\/].*\.rs$/.test(file))
  .map((file) => readFileSync(resolve(CRATES, file), "utf8").split("#[cfg(test)]\nmod ")[0] ?? "")
  .join("\n");

function found(pattern: RegExp): string[] {
  return [...new Set([...SOURCE.matchAll(pattern)].map((match) => match[1] ?? ""))].sort();
}

function named(prefix: string): string[] {
  return Object.keys(en)
    .filter((key) => key.startsWith(prefix))
    .map((key) => key.slice(prefix.length))
    .sort();
}

/** What the backend only names, the screen has to say. */
describe("texts of the backend codes", () => {
  it("cover the history, and nothing else", () => {
    expect(named("activity.")).toEqual(found(/ActivityText::message\(\s*"activity\.([a-z_]+)"/g));
  });

  it("cover the findings of the spec analysis, and nothing else", () => {
    const codes = found(/"((?:missing|empty|unresolved)_(?:\w+_md|constitution|clarifications))"/g);
    expect(named("specKit.analyze.finding.")).toEqual(codes);
  });

  it("cover the checks of the health, and nothing else", () => {
    const words = (how: string) =>
      named("health.check.").flatMap((key) => (key.endsWith(how) ? key.slice(0, -how.length) : []));
    expect(words(".passed")).toEqual(found(/\bpassed\("([a-z_]+)"/g));
    expect(words(".problem")).toEqual(found(/\bproblem\("([a-z_]+)"/g));
    expect(words(".help")).toEqual(words(".problem"));
  });

  it("name every profile that comes with the app", () => {
    const profiles = found(/builtin_profile\(\s*"([a-z-]+)"/g);
    const keys = profiles.flatMap((slug) => [`${slug}.name`, `${slug}.role`]).sort();
    expect(named("agentProfiles.builtin.")).toEqual(keys);
  });
});
