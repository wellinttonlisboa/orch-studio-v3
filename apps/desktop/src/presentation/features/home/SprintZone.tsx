import { useTranslation } from "react-i18next";
import { useCurrentSprint } from "@/application/useCases/sprints/useCurrentSprint";
import { Meter } from "@/presentation/components/ui/meter";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";

const DAY_MS = 24 * 60 * 60_000;

/** How far the sprint is. Without one the zone is not there. */
export function SprintZone({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const current = useCurrentSprint(projectId);
  if (!current) {
    return null;
  }
  const { sprint, report } = current;
  const days =
    sprint.endDateUnixMs === null
      ? null
      : Math.max(0, Math.ceil((sprint.endDateUnixMs - Date.now()) / DAY_MS));
  const done = t("home.sprint.done", {
    done: report.doneCount,
    count: report.totalLinkedCards,
  });
  return (
    <HomeZone title={sprint.name} data-testid="home-sprint">
      <HomeFrame className="space-y-2.5 p-4">
        <p className="flex items-baseline justify-between gap-2 text-[13px] font-semibold">
          {done}
          {days === null ? null : (
            <span className="text-xs font-normal text-text-muted">
              {t("home.sprint.left", { count: days })}
            </span>
          )}
        </p>
        <Meter className="h-1.5" percent={report.completionRatio * 100} />
      </HomeFrame>
    </HomeZone>
  );
}
