/** Basename of the login shell, such as `zsh` or `bash`. */
export function ptyShellName(shell: string | undefined): string {
  const raw = shell?.trim() || "zsh";
  return raw.split(/[\\/]/).findLast(Boolean) ?? raw;
}

/** Relative card worktree path shown in the Chat | Terminal header. */
export function ptyWorktreePath(path: string | undefined, cardId: string): string {
  const fallback = `.code/worktrees/card-${cardId}`;
  if (!path) {
    return fallback;
  }
  const normalized = path.replaceAll("\\", "/");
  const marker = ".code/worktrees/";
  const at = normalized.indexOf(marker);
  if (at >= 0) {
    return normalized.slice(at);
  }
  return normalized.startsWith(".code/") ? normalized : fallback;
}
