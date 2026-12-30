import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useProjects } from "@/application/useCases/useProjects";
import { iconOf } from "@/domain/project/projectIcon";
import { tokensOf } from "@/domain/usage/usageReport";
import { usageTodayByProject, usageTodayIsEmpty } from "@/domain/usage/usageTodayByProject";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { UsagePeriodEmpty } from "@/presentation/features/usage/UsagePeriodEmpty";
import { useFormats } from "@/presentation/hooks/useFormats";

const BAR = ["#6c57ff", "#dc2626", "#0284c7", "#059669", "#d97706", "#db2777"];

/** Cost and tokens of today, by project. */
export function MissionControlUsage() {
  const { t } = useTranslation();
  const formats = useFormats();
  const projects = useProjects().data ?? [];
  const report = useUsageReport({ period: "today", projectId: null }).data;
  if (!report) {
    return null;
  }
  const rows = usageTodayByProject(report, projects);
  const peak = Math.max(...rows.map((own) => own.amount.costUsd), 0.0001);
  const empty = usageTodayIsEmpty(report);
  return (
    <HomeZone
      title={t("missionControl.usage.title")}
      aside={
        <div className="flex items-center gap-3 text-xs text-text-muted">
          <span className="tabular-nums">
            {t("missionControl.usage.total", {
              cost: formats.usd(report.total.costUsd),
              tokens: formats.shortCount(tokensOf(report.total)),
            })}
          </span>
          <Link
            to="/usage"
            className="inline-flex h-6 items-center gap-1 text-xs font-medium text-accent-brand-bright"
          >
            {t("home.usageToday.see")}
          </Link>
        </div>
      }
      data-testid="mission-usage"
    >
      <HomeFrame className="px-4 py-3.5">
        {empty ? (
          <UsagePeriodEmpty testId="mission-usage-empty" />
        ) : (
          <>
            <div className="mb-2 flex items-center justify-between text-[11px] text-text-muted">
              <span>{t("missionControl.usage.byProject")}</span>
              <span>{t("missionControl.request.projectCount", { count: rows.length })}</span>
            </div>
            <div className="grid grid-cols-4 gap-3">
              {rows.map((own, index) => {
                const project = projects.find((item) => item.id === own.projectId);
                return (
                  <div
                    key={own.projectId}
                    className="rounded-lg border border-border-hairline bg-surface-canvas/70 px-3 py-2"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="flex min-w-0 items-center gap-1.5 text-xs font-semibold">
                        {project ? (
                          <ProjectTile
                            icon={iconOf(project)}
                            size="sm"
                            className="size-[18px] rounded-[5px] text-[8.5px]"
                          />
                        ) : null}
                        <span className="truncate">
                          {own.name ??
                            project?.displayName ??
                            t(
                              own.projectId ? "usage.projects.gone" : "usage.projects.otherFolders",
                            )}
                        </span>
                      </span>
                      <span className="text-xs font-semibold tabular-nums">
                        {formats.usd(own.amount.costUsd)}
                      </span>
                    </div>
                    <div className="mt-1.5 flex items-center gap-2">
                      <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-docked">
                        <div
                          className="h-full rounded-full"
                          style={{
                            width: `${(own.amount.costUsd / peak) * 100}%`,
                            background: BAR[index % BAR.length],
                          }}
                        />
                      </div>
                      <span className="text-[11px] text-text-muted tabular-nums">
                        {formats.shortCount(tokensOf(own.amount))}
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          </>
        )}
      </HomeFrame>
    </HomeZone>
  );
}
