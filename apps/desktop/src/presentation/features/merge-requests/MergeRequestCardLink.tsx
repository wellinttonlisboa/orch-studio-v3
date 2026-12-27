import { Link } from "@tanstack/react-router";
import { Kanban } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";

/** Leads to the card whose branch a merge request brings. */
export function MergeRequestCardLink({ card }: { card: MergeRequestSummary["card"] }) {
  const { t } = useTranslation();
  if (card === null) {
    return <span className="text-[13px] text-text-muted">{t("mergeRequests.noCard")}</span>;
  }
  return (
    <Link
      to="/board/$cardId"
      params={{ cardId: card.id }}
      className="inline-flex items-center gap-1.5 text-[13px] whitespace-nowrap text-accent-brand-bright hover:underline"
    >
      <Kanban className="size-3.5" aria-hidden />
      {t(`cardStage.${card.stage}`)}
    </Link>
  );
}
