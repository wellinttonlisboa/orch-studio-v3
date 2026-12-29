import { Check, CircleX, TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useCardChecks } from "@/application/useCases/cardOrchestration/useCardChecks";
import type { SpecCheckLevel } from "@/domain/board/cardChecks";
import type { CardWorkStage } from "@/domain/board/cardStage";
import { Button } from "@/presentation/components/ui/button";
import { CheckInvite } from "@/presentation/features/card-journey/checks/CheckInvite";
import {
  type CheckRuns,
  RunCheckButton,
} from "@/presentation/features/card-journey/checks/RunCheckButton";
import { ReviewBox } from "@/presentation/features/card-journey/review/ReviewBox";

const MARK: Record<SpecCheckLevel, ReactNode> = {
  fine: <Check className="size-4 text-status-emerald" aria-hidden />,
  gap: <TriangleAlert className="size-4 text-status-amber" aria-hidden />,
  conflict: <CircleX className="size-4 text-status-rose" aria-hidden />,
};

type CheckReportBoxProps = {
  projectId: string;
  cardId: string;
  check: "analyze" | "converge";
  runs: CheckRuns;
  /** Goes to where a point is solved. */
  onGoTo: (stage: CardWorkStage) => void;
};

/** What an agent found when it compared the documents, or the code with them. */
export function CheckReportBox({ projectId, cardId, check, runs, onGoTo }: CheckReportBoxProps) {
  const { t } = useTranslation();
  const checks = useCardChecks(projectId, cardId).data;
  if (!checks) {
    return null;
  }
  const report = check === "analyze" ? checks.analysis : checks.convergence;
  if (!report) {
    return <CheckInvite check={check} runs={runs} />;
  }
  const open = report.items.filter((own) => own.level !== "fine").length;
  return (
    <ReviewBox
      title={t(`cardChecks.${check}.title`)}
      aside={report.outdated ? t("cardChecks.outdated") : t("cardChecks.open", { count: open })}
      data-testid={`card-check-${check}`}
    >
      <div className="flex items-start gap-3 border-t border-border-hairline px-3.5 py-2.5">
        <p className="min-w-0 flex-1 text-[13px] text-text-secondary">
          {report.summary || t(`cardChecks.${check}.text`)}
        </p>
        <RunCheckButton check={check} runs={runs} again />
      </div>
      <ul>
        {report.items.map((item) => {
          const { solvedIn } = item;
          return (
            <li
              key={`${item.title}:${item.text}`}
              className="flex items-start gap-2.5 border-t border-border-hairline px-3.5 py-2.5"
            >
              <span className="pt-0.5">
                {MARK[item.level]}
                <span className="sr-only">{t(`cardChecks.level.${item.level}`)}</span>
              </span>
              <span className="min-w-0 flex-1">
                <span className="block text-[13px] font-semibold">{item.title}</span>
                <span className="block text-[12.5px] text-text-muted">{item.text}</span>
              </span>
              {solvedIn && item.level !== "fine" ? (
                <Button size="sm" variant="ghost" onClick={() => onGoTo(solvedIn)}>
                  {t("cardChecks.solveIn", { stage: t(`cardStage.${solvedIn}`) })}
                </Button>
              ) : null}
            </li>
          );
        })}
      </ul>
    </ReviewBox>
  );
}
