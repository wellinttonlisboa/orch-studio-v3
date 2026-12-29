import type { NeedsYouGroup } from "@/domain/needsYou/needsYouGroup";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";

/** The waiting items of one group, in the order they were collected. */
export function needsYouItemsOfGroup(items: NeedsYouItem[], group: NeedsYouGroup): NeedsYouItem[] {
  return items.filter((item) => item.group === group);
}
