import { Link } from "@tanstack/react-router";
import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useScheduledRoutines } from "@/application/useCases/automations/useScheduledRoutines";
import { useProjects } from "@/application/useCases/useProjects";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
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
    <HomeZone
      title={t("home.routines.title")}
      aside={
        <Button asChild size="xs" variant="ghost">
          <Link to="/automations" search={{ allRoutines: true }}>
            {t("home.routines.all")}
          </Link>
        </Button>
      }
      data-testid="home-routines"
    >
      <HomeFrame>
        <ul>
          {next.map(({ id, name, projectId, at }) => {
            const project = projects?.find((own) => own.id === projectId);
            return (
              <li
                key={id}
                className="flex items-center gap-3 border-t border-border-hairline px-3.5 py-3 text-[13px] first:border-t-0"
              >
                <Clock className="size-4 shrink-0 text-text-muted" aria-hidden />
                <span className="min-w-0 flex-1 truncate">{name}</span>
                {project ? (
                  <span className="flex w-52 min-w-0 shrink items-center gap-2 text-xs text-text-secondary">
                    <ProjectTile icon={iconOf(project)} size="sm" />
                    <span className="truncate">{project.displayName}</span>
                  </span>
                ) : null}
                <span className="w-32 shrink-0 text-right text-xs text-text-secondary">
                  {soon(at)}
                </span>
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
