import { Link } from "@tanstack/react-router";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { usePendingApprovalsCount } from "@/application/useCases/approvals/usePendingApprovalsCount";
import { useBoardProjection } from "@/application/useCases/board/useBoardProjection";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import { useFlowSummary } from "@/application/useCases/flow/useFlowSummary";
import { useProjectAttentionItems } from "@/application/useCases/notifications/useProjectAttentionItems";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Badge } from "@/presentation/components/ui/badge";
import { cn } from "@/presentation/lib/cn";

const ALL_CARDS = {};

export function NeedsYouNavSection({ collapsed }: { collapsed: boolean }) {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const board = useBoardProjection(activeProjectId, ALL_CARDS);
  const doctor = useDoctorReport(activeProjectId);
  const flow = useFlowSummary(activeProjectId);
  const attention = useProjectAttentionItems(activeProjectId);
  const interactiveApprovals = usePendingApprovalsCount(activeProjectId);

  if (!activeProjectId) {
    return null;
  }

  // Gates, failed runs, approvals, and questions already come as items of their own.
  const cardsToClarify =
    board.data?.cards.filter((card) => card.needsYouReason === "unresolved_clarification").length ??
    0;
  const doctorIssues =
    doctor.data?.checks.filter((check) => check.severity === "fail" || check.severity === "warn")
      .length ?? 0;
  const flowItems = flow.pendingApprovals + flow.blockingQuestions;
  const openAttention = attention.data?.filter((item) => item.acknowledgedAtUnixMs == null) ?? [];
  const attentionOnlyCount = openAttention.filter(
    (item) => item.kind !== "pending_approval" && item.kind !== "blocking_question",
  ).length;
  const permissionApprovals = interactiveApprovals.data ?? 0;
  const total =
    cardsToClarify + doctorIssues + flowItems + attentionOnlyCount + permissionApprovals;

  const body = (
    <div
      className={cn(
        "mx-2 mb-2 rounded-md border p-2",
        total === 0
          ? "border-border-hairline bg-surface-1/80"
          : "border-amber-500/30 bg-amber-500/10",
        collapsed && "px-1.5 py-2 text-center",
      )}
    >
      <div className="flex items-center justify-between gap-2">
        <span
          className={cn(
            "text-xs font-semibold",
            total === 0 ? "text-text-secondary" : "text-amber-900 dark:text-amber-100",
          )}
        >
          {t("nav.needsYou")}
        </span>
        {total > 0 ? (
          <Badge variant="secondary" className="bg-amber-500/20 text-amber-950 dark:text-amber-50">
            {total}
          </Badge>
        ) : null}
      </div>
      {total === 0 ? (
        !collapsed ? (
          <p className="mt-1 text-[11px] text-text-secondary">{t("nav.needsYou.healthy")}</p>
        ) : (
          <span className="sr-only">{t("nav.needsYou.healthy")}</span>
        )
      ) : !collapsed ? (
        <ul className="mt-2 space-y-1 text-[11px] text-text-secondary">
          {cardsToClarify > 0 ? (
            <li>
              <Link to="/board" className="hover:text-text-primary">
                {t("nav.needsYou.cardsToClarify", { count: cardsToClarify })}
              </Link>
            </li>
          ) : null}
          {flow.pendingApprovals > 0 ? (
            <li>
              <Link to="/board" className="hover:text-text-primary">
                {t("nav.needsYou.pendingApprovals", { count: flow.pendingApprovals })}
              </Link>
            </li>
          ) : null}
          {flow.blockingQuestions > 0 ? (
            <li>
              <Link to="/board" className="hover:text-text-primary">
                {t("nav.needsYou.blockingQuestions", { count: flow.blockingQuestions })}
              </Link>
            </li>
          ) : null}
          {permissionApprovals > 0 ? (
            <li>
              <span className="text-text-secondary">
                {t("nav.needsYou.interactiveApprovals", { count: permissionApprovals })}
              </span>
            </li>
          ) : null}
          {doctorIssues > 0 ? (
            <li>
              <Link to="/doctor" className="hover:text-text-primary">
                {t("nav.needsYou.doctorIssues", { count: doctorIssues })}
              </Link>
            </li>
          ) : null}
          {attentionOnlyCount > 0 ? (
            <li>
              <span className="text-text-secondary">
                {t("nav.needsYou.attentionQueue", { count: attentionOnlyCount })}
              </span>
            </li>
          ) : null}
        </ul>
      ) : (
        <span className="sr-only">{t("nav.needsYou.count", { count: total })}</span>
      )}
    </div>
  );

  return (
    <motion.div layout transition={{ type: "spring", stiffness: 380, damping: 32 }}>
      {body}
    </motion.div>
  );
}
