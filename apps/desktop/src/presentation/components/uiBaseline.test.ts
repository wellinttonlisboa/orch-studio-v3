import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import baseline from "./ui-baseline.json";

const uiRoot = path.join(path.dirname(fileURLToPath(import.meta.url)), "ui");

function walk(folder: string, prefix = ""): string[] {
  return readdirSync(folder).flatMap((name) => {
    const full = path.join(folder, name);
    const rel = prefix ? `${prefix}/${name}` : name;
    return statSync(full).isDirectory() ? walk(full, rel) : [rel];
  });
}

describe("components/ui baseline", () => {
  it("matches the committed shadcn catalog tree", () => {
    const actual = Object.fromEntries(
      walk(uiRoot)
        .sort()
        .map((rel) => [
          rel,
          createHash("sha256")
            .update(readFileSync(path.join(uiRoot, rel)))
            .digest("hex"),
        ]),
    );
    expect(actual).toEqual(baseline.files);
  });
});
