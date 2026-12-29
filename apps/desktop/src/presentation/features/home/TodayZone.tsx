import { useTranslation } from "react-i18next";
import { useEndedToday } from "@/application/useCases/overview/useEndedToday";
import { useProjects } from "@/application/useCases/useProjects";
import type { EndedWork } from "@/domain/overview/workOverview";
import { RowsEnd } from "@/presentation/components/RowsEnd";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { FIRST_ROWS, MORE_ROWS, ROWS_END } from "@/presentation/features/home/homeRows";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useWantedRows } from "@/presentation/hooks/useMoreRows";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";

const DOT: Record<string, string> = {
  completed: "bg-status-emerald",
  failed: "bg-status-rose",
};

/** What agents ended today. `projectId` keeps only that project. Without anything the zone is not there. */
export function TodayZone({ projectId }: { projectId?: string } = {}) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const open = useOpenWork();
  const projects = useProjects().data;
  const { wanted, rowsOf } = useWantedRows(FIRST_ROWS, MORE_ROWS);
  const ended = useEndedToday(wanted, projectId);
  if (!ended.data || ended.data.runs.length === 0) {
    return null;
  }
  const { runs, total } = ended.data;
  const facts = ({ run, usage, projectId }: EndedWork) => [
    projects?.find((own) => own.id === projectId)?.displayName,
    run.stage ? t(`cardStage.${run.stage}`) : t("home.conversation"),
    run.finishedAtUnixMs === null
      ? null
      : formats.duration(run.finishedAtUnixMs - run.startedAtUnixMs),
    usage.costUsd === null ? null : formats.usd(usage.costUsd),
  ];
  return (
    <HomeZone title={t("home.today.title")} count={total} data-testid="home-today">
      <HomeFrame>
        <ul className="py-1.5">
          {runs.map((own) => (
            <li key={own.run.id}>
              <button
                type="button"
                className="flex w-full items-baseline gap-3 px-4 py-1.5 text-left hover:bg-surface-interactive/60"
                onClick={() => open({ ...own, cardId: own.run.cardId })}
              >
                <span
                  className={`size-2 shrink-0 self-start rounded-full mt-1.5 ${DOT[own.run.status] ?? "bg-text-muted"}`}
                  aria-hidden
                />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-[13px]">
                    {t(`home.today.${own.run.status}`, {
                      agent: cliName(own.run.providerSlug),
                      title: own.title,
                      defaultValue: own.title,
                    })}
                  </span>
                  <span className="block truncate text-xs text-text-muted">
                    {facts(own).filter(Boolean).join(" · ")}
                  </span>
                </span>
                <span className="shrink-0 text-xs text-text-muted tabular-nums">
                  {own.run.finishedAtUnixMs === null
                    ? null
                    : formats.time(own.run.finishedAtUnixMs)}
                </span>
              </button>
            </li>
          ))}
        </ul>
        <RowsEnd
          {...rowsOf(total)}
          shown={runs.length}
          busy={ended.isPlaceholderData}
          className={ROWS_END}
        />
      </HomeFrame>
    </HomeZone>
  );
}
