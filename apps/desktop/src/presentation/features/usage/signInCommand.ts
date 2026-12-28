/** What signs in to each CLI that tells its limits or its spend. */
const COMMANDS: Record<string, string> = {
  claude_code: "claude auth login",
  codex_cli: "codex login",
  cursor_cli: "cursor-agent login",
};

export function signInCommand(slug: string): string {
  return COMMANDS[slug] ?? "";
}
