import type { TFunction } from "i18next";
import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";

/** What the rail says on hover. */
export function needsYouTooltip(
  total: number,
  destination: NeedsYouDestination,
  t: TFunction,
  loading = false,
): string {
  if (loading) {
    return t("nav.needsYou");
  }
  if (total === 0) {
    return t("nav.needsYou.caughtUp");
  }
  if (destination.type === "healthProblems" || destination.type === "healthCheck") {
    return t("nav.needsYou.needYouHealth", { count: total });
  }
  return t("nav.needsYou.needYou", { count: total });
}
