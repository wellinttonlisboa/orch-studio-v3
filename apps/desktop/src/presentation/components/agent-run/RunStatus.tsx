import { Check, CircleX, Clock3, Square } from "lucide-react";
import { useTranslation } from "react-i18next";
import { type AgentRunOutput, waitsForPerson } from "@/domain/agentRun/agentRun";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useNow } from "@/presentation/hooks/useNow";

/** Where the run on screen stands, in a few words. */
export function RunStatus({ output }: { output: AgentRunOutput }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { run, limit } = output;
  const running = run.status === "running";
  const now = useNow(running);
  const time = formats.dateTime(run.finishedAtUnixMs ?? now);
  const look = "flex items-center gap-1.5 text-[13px] font-semibold whitespace-nowrap";
  if (running && output.items.some(waitsForPerson)) {
    return (
      <span className={`${look} text-status-amber`} data-testid="run-status" role="status">
        <Clock3 className="size-[15px]" aria-hidden />
        {t("cardJourney.run.waiting")}
      </span>
    );
  }
  if (running) {
    return (
      <span className={`${look} text-status-blue`} data-testid="run-status">
        <Spinner />
        {t("cardJourney.run.workingFor", { time: formats.duration(now - run.startedAtUnixMs) })}
      </span>
    );
  }
  if (run.status === "completed") {
    return (
      <span className={`${look} text-status-emerald`} data-testid="run-status">
        <Check className="size-[15px]" aria-hidden />
        {t("cardJourney.run.endedAt", { time })}
      </span>
    );
  }
  const [Icon, color, key] = limit
    ? ([Clock3, "text-status-amber", "limitedAt"] as const)
    : run.status === "failed"
      ? ([CircleX, "text-status-rose", "failedAt"] as const)
      : ([Square, "text-text-secondary", "stoppedAt"] as const);
  return (
    <span className={`${look} ${color}`} data-testid="run-status">
      <Icon className="size-[15px]" aria-hidden />
      {t(`cardJourney.run.${key}`, { time })}
    </span>
  );
}
