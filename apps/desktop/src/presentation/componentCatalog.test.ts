import { readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import en from "@/i18n/locales/en.json";

const SRC = path.resolve(__dirname, "..");
const PRESENTATION = path.join(SRC, "presentation");

function walk(dir: string, acc: string[] = []): string[] {
  for (const entry of readdirSync(dir)) {
    const full = path.join(dir, entry);
    if (statSync(full).isDirectory()) {
      walk(full, acc);
      continue;
    }
    acc.push(full);
  }
  return acc;
}

function isTest(file: string): boolean {
  return /\.test\.(ts|tsx)$/.test(file);
}

function componentFiles(): string[] {
  return walk(PRESENTATION).filter((file) => {
    if (!file.endsWith(".tsx") || isTest(file)) {
      return false;
    }
    const rel = path.relative(PRESENTATION, file);
    if (rel.startsWith(`components${path.sep}ui${path.sep}`)) {
      return false;
    }
    if (rel.startsWith(`routes${path.sep}`)) {
      return false;
    }
    return true;
  });
}

function exportedNames(source: string): string[] {
  const names = new Set<string>();
  for (const match of source.matchAll(/export function ([A-Z][A-Za-z0-9]*)/g)) {
    names.add(match[1] ?? "");
  }
  for (const match of source.matchAll(/export const ([A-Z][A-Za-z0-9]*)/g)) {
    names.add(match[1] ?? "");
  }
  names.delete("");
  return [...names];
}

function moduleId(file: string): string {
  return `@/${path
    .relative(SRC, file)
    .replace(/\\/g, "/")
    .replace(/\.tsx?$/, "")}`;
}

function importedBy(file: string, sources: Map<string, string>): boolean {
  const id = moduleId(file);
  const base = path.basename(file).replace(/\.tsx?$/, "");
  for (const [other, source] of sources) {
    if (other === file) {
      continue;
    }
    if (source.includes(`"${id}"`) || source.includes(`'${id}'`)) {
      return true;
    }
    if (source.includes(`/${base}"`) || source.includes(`/${base}'`)) {
      return true;
    }
  }
  return false;
}

function sourceFiles(): string[] {
  return walk(SRC).filter((file) => /\.(ts|tsx)$/.test(file) && !file.endsWith(".d.ts"));
}

function rustSources(): string[] {
  const crates = path.resolve(SRC, "../../../crates");
  return walk(crates).filter((file) => file.endsWith(".rs"));
}

function usedI18nKeys(sources: string[]): { exact: Set<string>; prefixes: string[] } {
  const exact = new Set<string>();
  const prefixes: string[] = [];
  const text = sources.join("\n");
  for (const match of text.matchAll(/["'`]([A-Za-z][A-Za-z0-9_.-]+)["'`]/g)) {
    const value = match[1] ?? "";
    exact.add(value);
    if (value.endsWith(".")) {
      prefixes.push(value);
    }
  }
  for (const match of text.matchAll(/`([A-Za-z][A-Za-z0-9_.-]*)\$\{/g)) {
    prefixes.push(match[1] ?? "");
  }
  for (const match of text.matchAll(/["'`]([A-Za-z][A-Za-z0-9_.-]*\.)\$\{/g)) {
    prefixes.push(match[1] ?? "");
  }
  return { exact, prefixes };
}

function keyIsUsed(key: string, used: { exact: Set<string>; prefixes: string[] }): boolean {
  if (used.exact.has(key)) {
    return true;
  }
  const plural = key.replace(/_(one|other|zero)$/, "");
  if (plural !== key && (used.exact.has(plural) || used.exact.has(`${plural}_one`))) {
    return true;
  }
  return used.prefixes.some((prefix) => key.startsWith(prefix) || plural.startsWith(prefix));
}

describe("presentation component catalog", () => {
  const files = componentFiles();
  const sources = new Map(sourceFiles().map((file) => [file, readFileSync(file, "utf8")]));

  it("exports each component name from one file", () => {
    const owners = new Map<string, string[]>();
    for (const file of files) {
      for (const name of exportedNames(sources.get(file) ?? "")) {
        const list = owners.get(name) ?? [];
        list.push(path.relative(SRC, file));
        owners.set(name, list);
      }
    }
    const duplicates = [...owners.entries()].filter(([, ownersOf]) => ownersOf.length > 1);
    expect(duplicates).toEqual([]);
  });

  it("does not keep unused presentation components", () => {
    const unused = files
      .filter((file) => !importedBy(file, sources))
      .map((file) => path.relative(SRC, file))
      .sort();
    expect(unused).toEqual([]);
  });

  it("does not keep unused desktop i18n keys", () => {
    const used = usedI18nKeys([
      ...sources.values(),
      ...rustSources().map((file) => readFileSync(file, "utf8")),
    ]);
    const unused = Object.keys(en)
      .filter((key) => !keyIsUsed(key, used))
      .sort();
    expect(unused).toEqual([]);
  });
});
