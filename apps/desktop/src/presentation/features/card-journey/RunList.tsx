import { Check, CircleX, Square } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentRunSummary } from "@/domain/agentRun/agentRun";
import { Spinner } from "@/presentation/components/ui/spinner";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

type RunListProps = {
  runs: AgentRunSummary[];
  running: boolean;
  shownId: string | null;
  cliName: (slug: string) => string;
  onPick: (runId: string) => void;
};

function StatusIcon({ status }: { status: AgentRunSummary["run"]["status"] }) {
  switch (status) {
    case "completed":
      return <Check className="size-3.5 text-status-emerald" aria-hidden />;
    case "failed":
      return <CircleX className="size-3.5 text-status-rose" aria-hidden />;
    default:
      return <Square className="size-3.5 text-text-muted" aria-hidden />;
  }
}

/** Runs of the card that ended, to look at again. */
export function RunList({ runs, running, shownId, cliName, onPick }: RunListProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  if (runs.length === 0) {
    return (
      <p className="flex items-center gap-2 text-[13px] text-text-secondary">
        {running ? <Spinner /> : null}
        {t(running ? "cardJourney.run.firstRun" : "cardJourney.run.noRuns")}
      </p>
    );
  }
  return (
    <ul className="-mx-1.5" data-testid="run-list">
      {runs.map(({ run, usage, changedFiles, failure }) => (
        <li key={run.id}>
          <button
            type="button"
            aria-current={run.id === shownId ? "true" : undefined}
            className={cn(
              "grid h-7 w-full grid-cols-[22px_minmax(0,1fr)_minmax(0,1fr)_minmax(0,1.6fr)_auto] items-center gap-2 rounded-md px-1.5 text-left text-[12.5px] text-text-secondary hover:bg-surface-interactive/60",
              run.id === shownId && "bg-surface-interactive",
            )}
            onClick={() => onPick(run.id)}
          >
            <StatusIcon status={run.status} />
            <span className="truncate text-text-primary">
              {formats.dateTime(run.startedAtUnixMs)}
            </span>
            <span className="truncate">
              {t(`cardStage.${run.stage}`)} · {cliName(run.providerSlug)}
            </span>
            <span className="truncate">
              {failure
                ? t([`errors.${failure.code}`, "errors.unexpected"], { subject: failure.subject })
                : [
                    t(`cardJourney.run.ended.${run.status}`),
                    formats.duration((run.finishedAtUnixMs ?? 0) - run.startedAtUnixMs),
                    changedFiles > 0 ? t("cardJourney.run.files", { count: changedFiles }) : null,
                  ]
                    .filter(Boolean)
                    .join(" · ")}
            </span>
            <span className="tabular-nums">
              {usage.costUsd === null ? t("cardJourney.usage.notTold") : formats.usd(usage.costUsd)}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
