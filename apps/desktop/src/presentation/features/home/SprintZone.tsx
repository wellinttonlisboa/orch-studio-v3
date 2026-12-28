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
      <HomeFrame className="flex flex-wrap items-center gap-x-6 gap-y-2 px-4 py-3.5 text-[13px]">
        <p className="font-semibold">{done}</p>
        <Meter className="h-1.5 min-w-40 flex-1" percent={report.completionRatio * 100} />
        {days === null ? null : (
          <p className="text-xs text-text-muted">{t("home.sprint.left", { count: days })}</p>
        )}
      </HomeFrame>
    </HomeZone>
  );
}
