import { Check, CircleDashed, Clock3, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PipelineState } from "@/domain/mergeRequest/mergeRequest";
import { cn } from "@/presentation/lib/cn";

const LOOKS = {
  passed: { icon: Check, tone: "text-status-emerald" },
  failed: { icon: X, tone: "text-status-rose" },
  running: { icon: Clock3, tone: "text-status-blue" },
  stopped: { icon: CircleDashed, tone: "text-text-secondary" },
} as const;

/** How the pipeline of a merge request is. */
export function PipelineMark({ state }: { state: PipelineState | null }) {
  const { t } = useTranslation();
  if (state === null) {
    return (
      <span className="text-[13px] whitespace-nowrap text-text-muted">
        {t("mergeRequests.pipeline.none")}
      </span>
    );
  }
  const { icon: Icon, tone } = LOOKS[state];
  return (
    <span className={cn("inline-flex items-center gap-1.5 text-[13px] whitespace-nowrap", tone)}>
      <Icon className="size-3.5" aria-hidden />
      {t(`mergeRequests.pipeline.${state}`)}
    </span>
  );
}
