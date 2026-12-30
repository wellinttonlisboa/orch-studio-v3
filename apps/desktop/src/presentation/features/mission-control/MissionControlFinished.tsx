import { CircleCheck } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useEndedToday } from "@/application/useCases/overview/useEndedToday";
import { useProjects } from "@/application/useCases/useProjects";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

type Peek = {
  projectId: string;
  runId: string;
  title: string;
  conversationId?: string | null;
};

/** What ended today, in every project. */
export function MissionControlFinished({ onOpen }: { onOpen: (peek: Peek) => void }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { shortAgo } = useFormats();
  const projects = useProjects().data ?? [];
  const ended = useEndedToday(20);
  if (!ended.data || ended.data.runs.length === 0) {
    return null;
  }
  return (
    <HomeZone title={t("missionControl.finished.title")} data-testid="mission-finished">
      <HomeFrame>
        <ul className="divide-y divide-border-hairline">
          {ended.data.runs.map((own) => {
            const project = projects.find((item) => item.id === own.projectId);
            return (
              <li key={own.run.id}>
                <button
                  type="button"
                  className="flex w-full items-center gap-3 px-4 py-2.5 text-left text-[13px]"
                  onClick={() =>
                    onOpen({
                      projectId: own.projectId,
                      runId: own.run.id,
                      title: own.title,
                      conversationId: own.conversationId,
                    })
                  }
                >
                  <span className="text-status-emerald">
                    <CircleCheck className="size-4" aria-hidden />
                  </span>
                  <span className="min-w-0 flex-1 truncate font-medium">{own.title}</span>
                  <span className="w-[144px] shrink-0">
                    <ProjectBadge project={project} name={project?.displayName ?? ""} />
                  </span>
                  <span className="w-28 shrink-0 text-xs text-text-muted">
                    {cliName(own.run.providerSlug)}
                  </span>
                  <span className="w-16 shrink-0 text-right text-xs text-text-muted">
                    {own.run.finishedAtUnixMs ? shortAgo(own.run.finishedAtUnixMs) : ""}
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
