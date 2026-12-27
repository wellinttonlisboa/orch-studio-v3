import { useTranslation } from "react-i18next";
import { useProjects } from "@/application/useCases/useProjects";
import { iconOf } from "@/domain/project/projectIcon";
import type { ProjectUsage } from "@/domain/usage/usageReport";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { NUMBERS, Table, TableCell, TableHead } from "@/presentation/components/ui/table";
import { UsageCard } from "@/presentation/features/usage/UsageCard";
import { useFormats } from "@/presentation/hooks/useFormats";

type ProjectUsageTableProps = {
  projects: ProjectUsage[];
  /** Whether what was done outside of the app is known. */
  withOutside: boolean;
  onOpen: (projectId: string) => void;
};

/** What each project consumed. */
export function ProjectUsageTable({ projects, withOutside, onOpen }: ProjectUsageTableProps) {
  const { t } = useTranslation();
  const { compact, usd, percent } = useFormats();
  const registered = useProjects().data;
  const iconFor = (projectId: string) => {
    const own = registered?.find((project) => project.id === projectId);
    return own ? <ProjectTile icon={iconOf(own)} size="sm" /> : null;
  };
  return (
    <UsageCard title={t("usage.projects.title")} data-testid="usage-by-project">
      <Table>
        <thead>
          <tr>
            <TableHead>{t("usage.column.project")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.input")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.cached")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.output")}</TableHead>
            <TableHead className={NUMBERS}>{t("usage.column.cost")}</TableHead>
            {withOutside ? (
              <TableHead className={NUMBERS}>{t("usage.column.outside")}</TableHead>
            ) : null}
          </tr>
        </thead>
        <tbody>
          {projects.map(({ projectId, name, amount, outsideUsd }) => (
            <tr key={projectId}>
              <TableCell>
                {projectId && name ? (
                  <Button
                    variant="link"
                    className="h-auto gap-2 p-0 text-[13px] font-normal text-text-primary"
                    onClick={() => onOpen(projectId)}
                  >
                    {iconFor(projectId)}
                    {name}
                  </Button>
                ) : (
                  t(projectId ? "usage.projects.gone" : "usage.projects.otherFolders")
                )}
              </TableCell>
              <TableCell className={NUMBERS}>{compact(amount.inputTokens)}</TableCell>
              <TableCell className={NUMBERS}>{compact(amount.cachedTokens)}</TableCell>
              <TableCell className={NUMBERS}>{compact(amount.outputTokens)}</TableCell>
              <TableCell className={NUMBERS}>{usd(amount.costUsd)}</TableCell>
              {withOutside ? (
                <TableCell className={NUMBERS}>
                  {percent(amount.costUsd > 0 ? outsideUsd / amount.costUsd : 0)}
                </TableCell>
              ) : null}
            </tr>
          ))}
        </tbody>
      </Table>
    </UsageCard>
  );
}
