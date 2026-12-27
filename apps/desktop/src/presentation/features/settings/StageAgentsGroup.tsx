import { useTranslation } from "react-i18next";
import { useListAgentProfiles } from "@/application/useCases/agentProfile/useListAgentProfiles";
import { useListProjectAgentProfiles } from "@/application/useCases/agentProfile/useListProjectAgentProfiles";
import { useSaveStageAgents } from "@/application/useCases/agentProfile/useSaveStageAgents";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import {
  NO_CHOICE,
  type StageAgentChoice,
  type StageAgentRow,
} from "@/domain/agentProfile/stageAgents";
import type { CardWorkStage } from "@/domain/board/cardStage";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import { SettingSelect } from "@/presentation/features/settings/SettingSelect";
import { StageAgentPicker } from "@/presentation/features/settings/StageAgentPicker";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";
import { useCliName } from "@/presentation/hooks/useCliName";

const NONE = "__none__";

/** Who works in each stage of a card. */
export function StageAgentsGroup({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const { projectId } = level;
  const isProject = projectId !== null;
  const agents = useStageAgents(projectId).data;
  const general = useStageAgents(null).data;
  const save = useSaveStageAgents(projectId);
  const backToGeneral = useBackToGeneral();
  const cliName = useCliName();
  const generalProfiles = useListAgentProfiles(!isProject).data ?? [];
  const projectProfiles = useListProjectAgentProfiles(projectId ?? "", isProject).data ?? [];
  const profiles = isProject ? projectProfiles.map((own) => own.profile) : generalProfiles;
  const detected = useDetectedAgents().data?.agents;
  const clis = (detected ?? [])
    .filter((agent) => agent.installed)
    .map((agent) => ({ value: agent.kind, label: agent.displayName }));

  const pick = (stage: CardWorkStage, choice: StageAgentChoice) =>
    save.mutateAsync((all) => ({
      ...all,
      stages: all.stages.map((own) => (own.stage === stage ? { ...own, ...choice } : own)),
    }));
  // The mutation tells the person why it failed.
  const quietly = (saving: Promise<unknown>) => void saving.catch(() => undefined);
  const setDefault = (defaultProvider: string | null) =>
    save.mutateAsync((all) => ({ ...all, defaultProvider }));

  const problem = ({ agent, missingProfile }: StageAgentRow) => {
    if (missingProfile) {
      return t("stageAgents.missing", { slug: missingProfile });
    }
    if (!agent) {
      return t("stageAgents.none");
    }
    return detected && !clis.some((cli) => cli.value === agent.providerSlug)
      ? t("stageAgents.notInstalled", { cli: cliName(agent.providerSlug) })
      : null;
  };

  const defaultCli = agents?.defaultProvider ?? null;
  const agentCli = { value: NONE, label: t("stageAgents.agentCli") };
  const defaultInEffect = defaultCli ?? general?.defaultProvider ?? NONE;

  return (
    <SettingGroup
      title={t("stageAgents.title")}
      place={isProject ? "team" : "computer"}
      data-testid="settings-stage-agents"
    >
      <SettingRow
        level={level}
        setting="stage.default_provider"
        title={t("stageAgents.defaultCli")}
        text={t("stageAgents.defaultCliHint")}
        own={defaultCli !== null}
        disabled={!level.prepared}
        onBack={() =>
          void backToGeneral(
            t("stageAgents.defaultCli"),
            () => setDefault(null),
            () => quietly(setDefault(defaultCli)),
          )
        }
      >
        <SettingSelect
          label={t("stageAgents.defaultCli")}
          value={defaultInEffect}
          options={!isProject || defaultInEffect === NONE ? [agentCli, ...clis] : clis}
          onChange={(next) => quietly(setDefault(next === NONE ? null : next))}
          disabled={!agents || !level.prepared}
          testId="stage-agents-default-cli"
        />
      </SettingRow>
      {(agents?.stages ?? []).map((row) => {
        const stage = t(`cardStage.${row.stage}`);
        const before = { profileSlug: row.profileSlug, providerSlug: row.providerSlug };
        const wrong = problem(row);
        return (
          <SettingRow
            key={row.stage}
            level={level}
            setting={`stage.${row.stage}`}
            title={stage}
            text={wrong ? <span className="text-destructive">{wrong}</span> : undefined}
            own={row.profileSlug !== null || row.providerSlug !== null}
            disabled={!level.prepared}
            onBack={() =>
              void backToGeneral(
                stage,
                () => pick(row.stage, NO_CHOICE),
                () => quietly(pick(row.stage, before)),
              )
            }
          >
            <StageAgentPicker
              row={row}
              stage={stage}
              profiles={profiles}
              clis={clis}
              isProject={isProject}
              disabled={!level.prepared}
              onChange={(choice) => quietly(pick(row.stage, choice))}
            />
          </SettingRow>
        );
      })}
    </SettingGroup>
  );
}
