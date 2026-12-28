import { useTranslation } from "react-i18next";
import { useProjects } from "@/application/useCases/useProjects";
import { iconOf } from "@/domain/project/projectIcon";
import { type ProjectUsage, tokensOf } from "@/domain/usage/usageReport";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import type { UsageRow } from "@/presentation/features/usage/UsageRows";

/** What each project consumed. */
export function useProjectRows(
  projects: ProjectUsage[],
  onOpen: (projectId: string) => void,
): UsageRow[] {
  const { t } = useTranslation();
  const registered = useProjects().data;
  return projects.map(({ projectId, name, amount, outsideUsd }) => {
    const own = registered?.find((project) => project.id === projectId);
    return {
      id: projectId ?? "elsewhere",
      costUsd: amount.costUsd,
      tokens: tokensOf(amount),
      outsideUsd,
      name:
        projectId && name ? (
          <Button
            variant="link"
            className="h-auto gap-2 p-0 text-[13px] font-normal text-text-primary"
            onClick={() => onOpen(projectId)}
          >
            {own ? <ProjectTile icon={iconOf(own)} size="sm" /> : null}
            {name}
          </Button>
        ) : (
          t(projectId ? "usage.projects.gone" : "usage.projects.otherFolders")
        ),
    };
  });
}
