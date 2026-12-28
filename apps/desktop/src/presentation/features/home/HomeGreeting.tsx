import { GitBranch } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useWorkOverview } from "@/application/useCases/overview/useWorkOverview";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { partOfDay } from "@/domain/overview/partOfDay";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { useFormats } from "@/presentation/hooks/useFormats";

const MINUTE_MS = 60_000;

/** The app stays open from the morning to the night. */
function useMoment(): number {
  const [moment, setMoment] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setMoment(Date.now()), MINUTE_MS);
    return () => clearInterval(timer);
  }, []);
  return moment;
}

/** Greets the person, with the day and the project that is open. */
export function HomeGreeting({ project }: { project?: Project }) {
  const { t } = useTranslation();
  const { wholeDay } = useFormats();
  const moment = useMoment();
  const work = useWorkOverview();
  const git = useProjectsHub().data?.find((own) => own.id === project?.id)?.git;
  const [name] = work.data?.personName?.trim().split(/\s+/) ?? [];
  const greeting = `home.greeting.${partOfDay(new Date(moment).getHours())}`;
  const changes = git?.dirtyChangeCount ?? 0;
  return (
    <header className="space-y-1.5" data-testid="home-greeting">
      {/* The name comes a moment later, and the line does not change under the eyes. */}
      <h1 className="min-h-8 text-2xl font-bold tracking-tight">
        {work.isPending ? null : t(name ? `${greeting}.name` : greeting, { name })}
      </h1>
      <div className="flex min-h-6 flex-wrap items-center gap-x-3 gap-y-1 text-[13px] text-text-secondary">
        <p className="inline-block first-letter:uppercase">{wholeDay(moment)}</p>
        {project ? (
          <>
            <span className="h-3.5 w-px bg-border-subtle" aria-hidden />
            <p className="flex min-w-0 items-center gap-2 font-medium text-text-primary">
              <ProjectTile icon={iconOf(project)} size="sm" />
              <span className="truncate">{project.displayName}</span>
            </p>
            {git?.currentBranch ? (
              <p className="flex min-w-0 items-center gap-1.5">
                <GitBranch className="size-3.5 shrink-0 text-text-muted" aria-hidden />
                <span className="truncate">
                  {git.currentBranch}
                  {changes > 0 ? ` · ${t("projects.changes", { count: changes })}` : null}
                </span>
              </p>
            ) : null}
          </>
        ) : null}
      </div>
    </header>
  );
}
