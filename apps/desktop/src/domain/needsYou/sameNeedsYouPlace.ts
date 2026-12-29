import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";

function placeKey(destination: NeedsYouDestination): string {
  switch (destination.type) {
    case "healthProblems":
    case "healthCheck":
      return "health";
    case "boardCard":
    case "boardFocusYou":
      return "board";
    case "attention":
      return `attention:${destination.item.id}`;
    case "approvalsBanner":
      return "permissions";
    case "choose":
      return "choose";
    case "loading":
      return "loading";
    case "none":
      return "none";
  }
}

/** True when two destinations open the same kind of place. */
export function sameNeedsYouPlace(left: NeedsYouDestination, right: NeedsYouDestination): boolean {
  return placeKey(left) === placeKey(right);
}
