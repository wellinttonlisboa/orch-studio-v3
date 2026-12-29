/** The place never changes: a filter must not give the color of one CLI to another. */
const COLORS: Record<string, string> = {
  claude_code: "var(--chart-1)",
  codex_cli: "var(--chart-2)",
  gemini_cli: "var(--chart-3)",
  cursor_cli: "var(--chart-4)",
  grok_build: "var(--chart-4)",
  grok: "var(--chart-4)",
  kiro: "var(--chart-5)",
  opencode: "var(--chart-6)",
};

const ORDER = Object.keys(COLORS);

export function cliColor(slug: string): string {
  return COLORS[slug] ?? "var(--text-muted)";
}

/** Puts the CLIs in the order of their colors. */
export function byCli(left: string, right: string): number {
  const place = (slug: string) => (ORDER.includes(slug) ? ORDER.indexOf(slug) : ORDER.length);
  return place(left) - place(right) || left.localeCompare(right);
}
