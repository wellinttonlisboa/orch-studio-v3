import { useTranslation } from "react-i18next";
import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";
import { Badge } from "@/presentation/components/ui/badge";

/** Where a merge request stands. */
export function MergeRequestStateBadge({
  mergeRequest: { draft, state },
}: {
  mergeRequest: Pick<MergeRequestSummary, "draft" | "state">;
}) {
  const { t } = useTranslation();
  if (state !== "open") {
    const variant = state === "merged" ? "info" : "outline";
    return <Badge variant={variant}>{t(`mergeRequests.state.${state}`)}</Badge>;
  }
  return draft ? (
    <Badge variant="outline">{t("mergeRequests.state.draft")}</Badge>
  ) : (
    <Badge variant="success">{t("mergeRequests.state.open")}</Badge>
  );
}
