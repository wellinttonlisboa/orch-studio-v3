import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useScheduledRoutines } from "@/application/useCases/automations/useScheduledRoutines";
import { useProjects } from "@/application/useCases/useProjects";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { useFormats } from "@/presentation/hooks/useFormats";

const NEXT = 3;

/** What runs by itself next. Without anything the zone is not there. */
export function RoutinesZone() {
  const { t } = useTranslation();
  const { soon } = useFormats();
  const projects = useProjects().data;
  const next = (useScheduledRoutines(null).data ?? [])
    .flatMap((own) =>
      own.enabled && own.confirmed && own.nextRunAtUnixMs !== null
        ? [{ ...own, at: own.nextRunAtUnixMs }]
        : [],
    )
    .toSorted((left, right) => left.at - right.at)
    .slice(0, NEXT);
  if (next.length === 0) {
    return null;
  }
  return (
    <HomeZone title={t("home.routines.title")} data-testid="home-routines">
      <HomeFrame className="space-y-2.5 p-4">
        {next.map(({ id, name, projectId, at }) => {
          const project = projects?.find((own) => own.id === projectId)?.displayName;
          return (
            <p key={id} className="flex items-center gap-2.5 text-[13px]">
              <Clock className="size-3.5 shrink-0 text-text-muted" aria-hidden />
              <span className="min-w-0 flex-1 truncate">
                {name}
                {project ? <span className="text-text-muted"> · {project}</span> : null}
              </span>
              <span className="shrink-0 text-xs text-text-secondary">{soon(at)}</span>
            </p>
          );
        })}
      </HomeFrame>
    </HomeZone>
  );
}
