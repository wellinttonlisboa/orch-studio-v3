import type { Initiative } from "@/domain/initiative/initiative";
import { initiativeNeedsPerson } from "@/domain/initiative/initiativeStatus";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";

/** Child run ids that belong to an initiative. */
export function initiativeRunIds(initiatives: Initiative[]): Set<string> {
  return new Set(
    initiatives.flatMap((own) =>
      own.children.map((child) => child.runId).filter((id): id is string => Boolean(id)),
    ),
  );
}

/** Child card ids that belong to an initiative. */
export function initiativeCardIds(initiatives: Initiative[]): Set<string> {
  return new Set(
    initiatives.flatMap((own) =>
      own.children.map((child) => child.cardId).filter((id): id is string => Boolean(id)),
    ),
  );
}

/** Running initiatives count as one item each. */
export function runningInitiativeCount(initiatives: Initiative[]): number {
  return initiatives.filter((own) => own.status === "running" || own.status === "planning").length;
}

/** Initiatives that wait for a person. */
export function needsInitiativeCount(initiatives: Initiative[]): number {
  return initiatives.filter((own) => initiativeNeedsPerson(own.status)).length;
}

/** Card id of a Needs you row, when the row belongs to a card. */
export function needsYouCardId(item: NeedsYouItem): string | null {
  if (item.group === "board" || item.group === "conversations") {
    return item.cardId;
  }
  if (item.group === "attention") {
    return item.item.cardId;
  }
  return null;
}
