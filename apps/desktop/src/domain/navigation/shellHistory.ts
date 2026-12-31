/** One step in the shell back/forward history. */
export type ShellHistoryEntry = {
  href: string;
};

export type ShellHistory = {
  entries: ShellHistoryEntry[];
  index: number;
};

const MAX_HISTORY = 50;

/** Empty history pointing at Overview. */
export function emptyShellHistory(): ShellHistory {
  return { entries: [{ href: "/" }], index: 0 };
}

/** Records a navigation unless it repeats the current href. */
export function pushShellHistory(history: ShellHistory, href: string): ShellHistory {
  const current = history.entries[history.index];
  if (current?.href === href) {
    return history;
  }
  const kept = history.entries.slice(0, history.index + 1);
  const entries = [...kept, { href }].slice(-MAX_HISTORY);
  return { entries, index: entries.length - 1 };
}

/** Previous history href, or null when already at the start. */
export function shellHistoryBack(
  history: ShellHistory,
): { history: ShellHistory; href: string } | null {
  if (history.index <= 0) {
    return null;
  }
  const index = history.index - 1;
  const href = history.entries[index]?.href;
  if (!href) {
    return null;
  }
  return { history: { ...history, index }, href };
}

/** Next history href, or null when already at the end. */
export function shellHistoryForward(
  history: ShellHistory,
): { history: ShellHistory; href: string } | null {
  if (history.index >= history.entries.length - 1) {
    return null;
  }
  const index = history.index + 1;
  const href = history.entries[index]?.href;
  if (!href) {
    return null;
  }
  return { history: { ...history, index }, href };
}

export function canShellHistoryBack(history: ShellHistory): boolean {
  return history.index > 0;
}

export function canShellHistoryForward(history: ShellHistory): boolean {
  return history.index < history.entries.length - 1;
}
