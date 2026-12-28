import { Link } from "@tanstack/react-router";
import { Bot } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useProjects } from "@/application/useCases/useProjects";
import { CliLogo } from "@/presentation/components/CliLogo";
import { RowsEnd } from "@/presentation/components/RowsEnd";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";
import { HomeQuiet } from "@/presentation/features/home/HomeQuiet";
import { HomeRow } from "@/presentation/features/home/HomeRow";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { FIRST_ROWS, MORE_ROWS, ROWS_END } from "@/presentation/features/home/homeRows";
import { ProjectMark } from "@/presentation/features/home/ProjectMark";
import { useOpenWork } from "@/presentation/features/home/useOpenWork";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useMoreRows } from "@/presentation/hooks/useMoreRows";

/** The agents at work, in every project. When `silent`, nothing is not said. */
export function WorkingZone({ silent }: { silent: boolean }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { duration } = useFormats();
  const open = useOpenWork();
  const projects = useProjects().data;
  // It is asked often enough for the time to go on.
  const agents = useWorkingAgents(true).data;
  const more = useMoreRows(agents?.length ?? 0, FIRST_ROWS, MORE_ROWS);
  if (!agents || (silent && agents.length === 0)) {
    return null;
  }
  return (
    <HomeZone title={t("home.working.title")} count={agents.length} data-testid="home-working">
      {agents.length === 0 ? (
        <HomeQuiet
          icon={Bot}
          title={t("home.working.none")}
          text={t("home.working.noneText")}
          action={
            <Button asChild size="sm" variant="docked" className="text-xs">
              <Link to="/board">{t("home.openBoard")}</Link>
            </Button>
          }
        />
      ) : (
        <HomeFrame>
          <ul>
            {agents.slice(0, more.shown).map(({ run, projectId, conversationId, title }) => (
              <HomeRow
                key={run.id}
                mark={<CliLogo slug={run.providerSlug} />}
                title={title || cliName(run.providerSlug)}
                text={`${cliName(run.providerSlug)} · ${run.stage ? t(`cardStage.${run.stage}`) : t("home.conversation")}`}
              >
                <ProjectMark project={projects?.find((own) => own.id === projectId)} />
                <span className="hidden w-24 shrink-0 items-center gap-1.5 text-xs text-status-blue tabular-nums sm:flex">
                  <Spinner className="size-3" />
                  {duration(Date.now() - run.startedAtUnixMs)}
                </span>
                <span className="flex w-24 shrink-0 justify-end">
                  <Button
                    size="sm"
                    variant="docked"
                    className="text-xs"
                    onClick={() => open({ projectId, conversationId, cardId: run.cardId })}
                  >
                    {t("home.working.follow")}
                  </Button>
                </span>
              </HomeRow>
            ))}
          </ul>
          <RowsEnd {...more} className={ROWS_END} />
        </HomeFrame>
      )}
    </HomeZone>
  );
}
