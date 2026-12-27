import type { TFunction } from "i18next";

/** i18n key for journal entry status tokens. */
export function journalStatusLabelKey(status: string): string {
  return `terminal.journal.status.${status}`;
}

/** i18n key for journal actor kind tokens. */
export function journalActorKindLabelKey(actorKind: string): string {
  return `terminal.journal.actorKind.${actorKind}`;
}

/** Who did it: a part of the app is said in the language of the person, a program by its name. */
export function journalActorLabel(actorName: string, t: TFunction): string {
  return t(`terminal.journal.actorName.${actorName}`, { defaultValue: actorName });
}

/** i18n key for journal source tokens. */
export function journalSourceLabelKey(source: string): string {
  return `terminal.journal.source.${source}`;
}

/** i18n key for terminal scope tokens in journal context. */
export function journalScopeLabelKey(scope: string | null): string {
  if (!scope || scope === "generic") {
    return "terminal.journal.scope.generic";
  }
  return `terminal.journal.scope.${scope}`;
}

/** i18n key for journal sort options. */
export function journalSortLabelKey(sort: string): string {
  return `terminal.journal.sort.${sort}`;
}

export const JOURNAL_STATUSES = ["success", "error", "running"] as const;
export const JOURNAL_ACTOR_KINDS = ["user", "agent"] as const;
export const JOURNAL_SOURCES = ["terminal", "activity", "decision"] as const;
export const JOURNAL_SORT_OPTIONS = ["recent", "oldest", "duration", "cost"] as const;
