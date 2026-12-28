import { useTranslation } from "react-i18next";
import { useWorkOverview } from "@/application/useCases/overview/useWorkOverview";
import { useProjects } from "@/application/useCases/useProjects";
import type { EndedWork } from "@/domain/overview/workOverview";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { useOpenWork } from "@/presentation/features/home/useOpenWork";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

const DOT: Record<string, string> = {
  completed: "bg-status-emerald",
  failed: "bg-status-rose",
};

/** What agents ended today. Without anything the zone is not there. */
export function TodayZone() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const open = useOpenWork();
  const projects = useProjects().data;
  const ended = useWorkOverview().data?.ended ?? [];
  if (ended.length === 0) {
    return null;
  }
  const facts = ({ run, usage, projectId }: EndedWork) => [
    projects?.find((own) => own.id === projectId)?.displayName,
    run.stage ? t(`cardStage.${run.stage}`) : t("home.conversation"),
    run.finishedAtUnixMs === null
      ? null
      : formats.duration(run.finishedAtUnixMs - run.startedAtUnixMs),
    usage.costUsd === null ? null : formats.usd(usage.costUsd),
  ];
  return (
    <HomeZone title={t("home.today.title")} data-testid="home-today">
      <HomeFrame>
        <ul className="py-1.5">
          {ended.map((own) => (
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
      </HomeFrame>
    </HomeZone>
  );
}
