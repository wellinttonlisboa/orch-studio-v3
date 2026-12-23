import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const globalCss = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "global.css"), "utf8");

const SELF_REF_PATTERN = /--([\w-]+)\s*:\s*var\(\s*--\1\s*(?:\)|,)/g;

const REQUIRED_THEME_INLINE_TOKENS = [
  "--color-background",
  "--color-foreground",
  "--color-card",
  "--color-card-foreground",
  "--color-primary",
  "--color-primary-foreground",
  "--color-muted",
  "--color-muted-foreground",
  "--color-accent",
  "--color-accent-foreground",
  "--color-border",
  "--color-input",
  "--color-ring",
  "--color-popover",
  "--color-destructive",
  "--radius-sm",
  "--radius-md",
  "--radius-lg",
  "--radius-xl",
] as const;

function themeInlineBlock(css: string): string {
  const match = css.match(/@theme inline\s*\{([^}]*)\}/s);
  if (!match?.[1]) {
    throw new Error("@theme inline block must exist");
  }
  return match[1];
}

describe("global.css theme tokens", () => {
  it("does not define self-referential CSS custom properties", () => {
    const selfRefs: string[] = [];
    for (const match of globalCss.matchAll(SELF_REF_PATTERN)) {
      selfRefs.push(`--${match[1]}`);
    }
    expect(selfRefs, `cyclic vars: ${selfRefs.join(", ")}`).toEqual([]);
  });

  it("maps required shadcn/ui tokens in @theme inline", () => {
    const inline = themeInlineBlock(globalCss);
    const missing = REQUIRED_THEME_INLINE_TOKENS.filter((token) => !inline.includes(`${token}:`));
    expect(missing, `missing @theme inline tokens: ${missing.join(", ")}`).toEqual([]);
  });

  it("defines semantic variables on :root and .dark without --color- prefix", () => {
    expect(globalCss).toMatch(/:root\s*\{[\s\S]*--background:/);
    expect(globalCss).toMatch(/:root\s*\{[\s\S]*--surface-0:/);
    expect(globalCss).toMatch(/\.dark\s*\{[\s\S]*--surface-0:/);
    expect(globalCss).toMatch(/:root\s*\{[\s\S]*--radius:\s*0\.5rem/);
  });
});
