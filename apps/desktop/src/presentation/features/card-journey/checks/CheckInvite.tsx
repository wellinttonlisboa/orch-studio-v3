import { useTranslation } from "react-i18next";
import type { SpecCheck } from "@/domain/board/cardChecks";
import {
  type CheckRuns,
  RunCheckButton,
} from "@/presentation/features/card-journey/checks/RunCheckButton";

/** A check that did not run yet, and what it is for. */
export function CheckInvite({ check, runs }: { check: SpecCheck; runs: CheckRuns }) {
  const { t } = useTranslation();
  return (
    <div
      className="flex items-center gap-3 rounded-xl border border-dashed border-border-subtle px-3.5 py-2.5"
      data-testid={`card-check-${check}`}
    >
      <div className="min-w-0 flex-1">
        <p className="text-[13px] font-semibold">{t(`cardChecks.${check}.title`)}</p>
        <p className="text-[12.5px] text-text-muted">{t(`cardChecks.${check}.text`)}</p>
      </div>
      <RunCheckButton check={check} runs={runs} again={false} />
    </div>
  );
}
