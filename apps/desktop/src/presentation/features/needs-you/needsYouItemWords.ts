import type { TFunction } from "i18next";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";

/** Title and subtitle of a waiting item, in the language of the person. */
export function needsYouItemWords(
  item: NeedsYouItem,
  t: TFunction,
): { title: string; subtitle?: string; badge?: string } {
  switch (item.group) {
    case "health":
      return { title: t(`health.check.${item.checkId}.problem`, { detail: "" }) };
    case "board":
      if (item.reason === "pending_approval") {
        return {
          title: item.cardTitle,
          subtitle: t("nav.needsYou.waitingApproval"),
          badge: t("nav.needsYou.refine"),
        };
      }
      if (item.reason === "unresolved_clarification") {
        return { title: item.cardTitle, subtitle: t("nav.needsYou.clarifySpec") };
      }
      return { title: item.cardTitle };
    case "conversations":
      return { title: t("nav.needsYou.agentAsked"), subtitle: item.prompt || item.cardTitle };
    case "attention":
      return { title: item.item.title };
    case "permissions":
      return { title: t("nav.needsYou.permissionTarget", { target: item.target }) };
    case "worktree":
      return {
        title: t("board.worktree.removeTitle", { path: item.path }),
        subtitle: item.cardTitle,
      };
  }
}
