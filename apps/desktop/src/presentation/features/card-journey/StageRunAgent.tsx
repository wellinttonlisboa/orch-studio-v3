import { useTranslation } from "react-i18next";
import { useListProjectAgentProfiles } from "@/application/useCases/agentProfile/useListProjectAgentProfiles";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { CardWorkStage } from "@/domain/board/cardStage";
import { StageAgentSelects } from "@/presentation/components/common/StageAgentSelects";

type StageRunAgentProps = {
  projectId: string;
  stage: CardWorkStage;
  choice: StageAgentChoice;
  onChange: (choice: StageAgentChoice) => void;
};

/** Shows the agent of the stage and lets one run use another. */
export function StageRunAgent({ projectId, stage, choice, onChange }: StageRunAgentProps) {
  const { t } = useTranslation();
  const row = useStageAgents(projectId).data?.stages.find((own) => own.stage === stage);
  const profiles = useListProjectAgentProfiles(projectId).data ?? [];
  const known = useDetectedAgents().data?.agents ?? [];
  const agent = row?.agent;
  const cli = known.find((own) => own.kind === agent?.providerSlug)?.displayName;

  return (
    <div className="min-w-[18rem] flex-1 space-y-1">
      <span className="text-xs text-text-secondary">
        {t("stageAgents.run.label", { stage: t(`cardStage.${stage}`) })}
      </span>
      <div className="grid grid-cols-2 gap-2">
        <StageAgentSelects
          choice={choice}
          onChange={onChange}
          profiles={profiles.map((own) => own.profile)}
          clis={known
            .filter((own) => own.installed)
            .map((own) => ({ value: own.kind, label: own.displayName }))}
          unpicked={{
            profile: agent?.profileName ?? row?.missingProfile ?? t("stageAgents.readOnly"),
            // Another agent brings its own CLI.
            cli: choice.profileSlug
              ? t("stageAgents.agentCli")
              : (cli ?? agent?.providerSlug ?? t("stageAgents.agentCli")),
          }}
          context={t(`cardStage.${stage}`)}
          testId="stage-run"
        />
      </div>
    </div>
  );
}
