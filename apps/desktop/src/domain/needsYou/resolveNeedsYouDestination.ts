import { destinationOfNeedsYouItem } from "@/domain/needsYou/destinationOfNeedsYouItem";
import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { sameNeedsYouPlace } from "@/domain/needsYou/sameNeedsYouPlace";

function destinationOfGroup(items: NeedsYouItem[]): NeedsYouDestination {
  const first = items[0];
  if (!first) {
    return { type: "none" };
  }
  if (first.group === "health") {
    return { type: "healthProblems" };
  }
  if (items.length === 1) {
    return destinationOfNeedsYouItem(first);
  }
  if (first.group === "board" || first.group === "conversations" || first.group === "worktree") {
    return { type: "boardFocusYou" };
  }
  if (first.group === "permissions") {
    return { type: "approvalsBanner" };
  }
  return { type: "choose" };
}

/**
 * Where Needs you goes. Mixed places open the chooser. Nothing is chosen while
 * the sources are still loading.
 */
export function resolveNeedsYouDestination(
  items: NeedsYouItem[],
  loading: boolean,
): NeedsYouDestination {
  if (loading) {
    return { type: "loading" };
  }
  if (items.length === 0) {
    return { type: "none" };
  }
  const destinations = items.map(destinationOfNeedsYouItem);
  const first = destinations[0];
  if (!first) {
    return { type: "none" };
  }
  if (destinations.some((destination) => !sameNeedsYouPlace(first, destination))) {
    return { type: "choose" };
  }
  return destinationOfGroup(items);
}
