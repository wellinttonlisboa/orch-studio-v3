/** Short agent name used on pipeline rows and filter chips: Claude, Grok. */
export function shortCliName(slug: string, displayName: string): string {
  if (slug === "claude_code" || displayName === "Claude Code") {
    return "Claude";
  }
  if (slug === "cursor_cli" || displayName === "Grok Build") {
    return "Grok";
  }
  return displayName;
}
