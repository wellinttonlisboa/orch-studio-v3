import { Link } from "@tanstack/react-router";
import { Hand } from "lucide-react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { usePendingApprovalsCount } from "@/application/useCases/approvals/usePendingApprovalsCount";
import { useBoardProjection } from "@/application/useCases/board/useBoardProjection";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import { useFlowSummary } from "@/application/useCases/flow/useFlowSummary";
import { useProjectAttentionItems } from "@/application/useCases/notifications/useProjectAttentionItems";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Badge } from "@/presentation/components/ui/badge";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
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

  // Goes straight to it when it is the only kind of thing that waits.
  const target = (total === openAttention.length && openAttention[0]?.targetRoute) || "/board";

  if (collapsed) {
    const label =
      total === 0 ? t("nav.needsYou.healthy") : t("nav.needsYou.count", { count: total });
    return (
      <Tooltip>
        <TooltipTrigger asChild>
          <Link
            to={target}
            aria-label={label}
            className={cn(
              "relative mx-auto mt-2 grid size-[38px] place-items-center rounded-[11px] text-text-muted hover:text-text-primary",
              total > 0 && "bg-status-amber/12 text-status-amber hover:text-status-amber",
            )}
          >
            <Hand className="size-[19px]" aria-hidden />
            {total > 0 ? (
              <span className="absolute -right-0.5 -bottom-0.5 grid h-[15px] min-w-[15px] place-items-center rounded-full bg-status-amber px-1 text-[10px] font-bold text-surface-docked">
                {total}
              </span>
            ) : null}
          </Link>
        </TooltipTrigger>
        <TooltipContent side="right">{label}</TooltipContent>
      </Tooltip>
    );
  }

  const body = (
    <div
      className={cn(
        "mx-2 my-2 rounded-md border p-2",
        total === 0
          ? "border-border-hairline bg-surface-1/80"
          : "border-amber-500/30 bg-amber-500/10",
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
        <p className="mt-1 text-[11px] text-text-secondary">{t("nav.needsYou.healthy")}</p>
      ) : (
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
      )}
    </div>
  );

  return (
    <motion.div layout transition={{ type: "spring", stiffness: 380, damping: 32 }}>
      {body}
    </motion.div>
  );
}
