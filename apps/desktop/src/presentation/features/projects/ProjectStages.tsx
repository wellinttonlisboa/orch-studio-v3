import { useTranslation } from "react-i18next";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { STAGE_TONE } from "@/presentation/features/projects/stageTone";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";

const MOST_LOGOS = 4;

type ProjectStagesProps = {
  entry: ProjectHubEntry;
  /** In a table only the number and the bar fit. */
  short?: boolean;
  onOpen: () => void;
};

/** Cards by stage and the agents that work on them. Who points at it sees each stage. */
export function ProjectStages({ entry, short = false, onOpen }: ProjectStagesProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const agents = useStageAgents(entry.id).data?.stages ?? [];
  const { cardsByStage, counts, layout } = entry;
  const countOf = (stage: string) => cardsByStage.find((own) => own.stage === stage)?.count ?? 0;
  const slugs = layout.initialized
    ? [...new Set(agents.flatMap(({ agent }) => agent?.providerSlug ?? []))]
    : [];
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <button
          type="button"
          className="flex w-full min-w-0 items-center gap-3 rounded text-left text-[12.5px] text-text-secondary"
          data-testid="hub-project-stages"
          onClick={onOpen}
        >
          {short ? (
            <span className="w-4 shrink-0 text-[13px] text-text-primary tabular-nums">
              {counts.activeCards}
            </span>
          ) : (
            <span className="shrink-0 tabular-nums">
              {t("projects.cardsInProgress", { count: counts.activeCards })}
            </span>
          )}
          <span className="flex h-1.5 min-w-0 flex-1 gap-[3px]" aria-hidden>
            {cardsByStage.length > 0 ? (
              cardsByStage.map(({ stage, count }) => (
                <span
                  key={stage}
                  className={cn("rounded-full", STAGE_TONE[stage])}
                  style={{ flex: count }}
                />
              ))
            ) : (
              <span className="flex-1 rounded-full bg-surface-interactive" />
            )}
          </span>
          {short || slugs.length === 0 ? null : (
            <span className="flex shrink-0 gap-1">
              {slugs.slice(0, MOST_LOGOS).map((slug) => (
                <CliLogo key={slug} slug={slug} className="size-5 rounded-[5px]" />
              ))}
            </span>
          )}
        </button>
      </TooltipTrigger>
      {agents.length > 0 && layout.initialized ? (
        <TooltipContent variant="card" side="bottom" sideOffset={8}>
          <table>
            <tbody>
              {agents.map(({ stage, agent }) => (
                <tr key={stage} className="h-7">
                  <th scope="row" className="pr-6 text-left font-medium">
                    <span className="flex items-center gap-2.5">
                      <span className={cn("size-2 rounded-full", STAGE_TONE[stage])} aria-hidden />
                      {t(`cardStage.${stage}`)}
                    </span>
                  </th>
                  <td className="pr-6 text-text-secondary">
                    {agent ? (
                      <span className="flex items-center gap-2">
                        <CliLogo slug={agent.providerSlug} className="size-5 rounded-[5px]" />
                        {cliName(agent.providerSlug)}
                      </span>
                    ) : (
                      t("projects.stages.noAgent")
                    )}
                  </td>
                  <td className="text-right text-text-muted tabular-nums">
                    {t("projects.stages.cards", { count: countOf(stage) })}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </TooltipContent>
      ) : null}
    </Tooltip>
  );
}
