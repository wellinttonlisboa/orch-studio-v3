import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useListAgentProfiles } from "@/application/useCases/agentProfile/useListAgentProfiles";
import { useListProjectAgentProfiles } from "@/application/useCases/agentProfile/useListProjectAgentProfiles";
import { useSaveStageAgents } from "@/application/useCases/agentProfile/useSaveStageAgents";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { StageAgentRow, StageAgents } from "@/domain/agentProfile/stageAgents";
import type { FeatureScope } from "@/domain/scope/featureScope";
import { StageAgentSelects } from "@/presentation/components/common/StageAgentSelects";
import { Button } from "@/presentation/components/ui/button";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

const NONE = "__none__";

export function SettingsStageAgentsSection() {
  const { t } = useTranslation();
  const { activeProjectId, activeProject } = useActiveProject();
  const [scope, setScope] = useState<FeatureScope>("project");
  const projectId = scope === "project" ? activeProjectId : null;
  const isProject = projectId !== null;

  const agentsQuery = useStageAgents(projectId);
  const save = useSaveStageAgents(projectId);
  const globalProfiles = useListAgentProfiles(!isProject);
  const projectProfiles = useListProjectAgentProfiles(projectId ?? "", isProject);
  const detected = useDetectedAgents();

  const [draft, setDraft] = useState<StageAgents | null>(null);
  useEffect(() => setDraft(agentsQuery.data ?? null), [agentsQuery.data]);

  const profiles = isProject
    ? (projectProfiles.data ?? []).map((row) => row.profile)
    : (globalProfiles.data ?? []);
  const known = detected.data?.agents ?? [];
  const clis = known
    .filter((agent) => agent.installed)
    .map((agent) => ({ value: agent.kind, label: agent.displayName }));

  const cliName = (slug: string) => known.find((agent) => agent.kind === slug)?.displayName ?? slug;

  const summary = (row: StageAgentRow) => {
    const saved = agentsQuery.data?.stages.find((own) => own.stage === row.stage);
    if (saved?.profileSlug !== row.profileSlug || saved?.providerSlug !== row.providerSlug) {
      return { text: t("stageAgents.unsaved"), problem: false };
    }
    if (row.missingProfile) {
      return { text: t("stageAgents.missing", { slug: row.missingProfile }), problem: true };
    }
    if (!row.agent) {
      return { text: t("stageAgents.none"), problem: true };
    }
    const { agent } = row;
    const cli = cliName(agent.providerSlug);
    if (detected.data && !clis.some((option) => option.value === agent.providerSlug)) {
      return { text: t("stageAgents.notInstalled", { cli }), problem: true };
    }
    return {
      text: t(`stageAgents.origin.${agent.origin}`, {
        agent: agent.profileName ?? t("stageAgents.readOnly"),
        cli,
      }),
      problem: false,
    };
  };

  return (
    <section className="space-y-4" data-testid="settings-stage-agents">
      <PanelHeader title={t("stageAgents.title")} description={t("stageAgents.subtitle")} />
      {activeProjectId ? (
        <ScopeSwitcher
          scope={scope}
          onScopeChange={setScope}
          projectLabel={activeProject?.displayName ?? activeProjectId}
          data-testid="stage-agents-scope"
        />
      ) : null}
      {draft ? (
        <>
          <div className="max-w-sm space-y-1.5">
            <Label htmlFor="stage-agents-default-cli">{t("stageAgents.defaultCli")}</Label>
            <Select
              value={draft.defaultProvider ?? NONE}
              onValueChange={(next) =>
                setDraft({ ...draft, defaultProvider: next === NONE ? null : next })
              }
            >
              <SelectTrigger id="stage-agents-default-cli" size="sm" className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={NONE}>
                  {isProject ? t("stageAgents.sameAsGlobal") : t("stageAgents.agentCli")}
                </SelectItem>
                {clis.map((option) => (
                  <SelectItem key={option.value} value={option.value}>
                    {option.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <p className="text-xs text-text-secondary">{t("stageAgents.defaultCliHint")}</p>
          </div>
          <ul className="divide-y divide-border-hairline rounded-lg border border-border-hairline bg-surface-2">
            {draft.stages.map((row) => {
              const { text, problem } = summary(row);
              const stage = t(`cardStage.${row.stage}`);
              return (
                <li
                  key={row.stage}
                  className="grid items-center gap-x-3 gap-y-1.5 px-4 py-3 sm:grid-cols-[7rem_1fr_1fr]"
                  data-testid={`stage-agents-row-${row.stage}`}
                >
                  <span className="text-sm font-medium">{stage}</span>
                  <StageAgentSelects
                    choice={row}
                    onChange={(choice) =>
                      setDraft({
                        ...draft,
                        stages: draft.stages.map((other) =>
                          other.stage === row.stage ? { ...other, ...choice } : other,
                        ),
                      })
                    }
                    profiles={profiles}
                    clis={clis}
                    unpicked={{
                      profile: isProject
                        ? t("stageAgents.sameAsGlobal")
                        : t("stageAgents.automatic"),
                      cli: t("stageAgents.agentCli"),
                    }}
                    context={stage}
                    testId={`stage-agents-${row.stage}`}
                  />
                  <p
                    className={`text-xs sm:col-span-2 sm:col-start-2 ${problem ? "text-destructive" : "text-text-secondary"}`}
                  >
                    {text}
                  </p>
                </li>
              );
            })}
          </ul>
          <Button
            onClick={() => save.mutate(draft)}
            disabled={save.isPending}
            animatedIcon="check"
            data-testid="stage-agents-save"
          >
            {t("settings.save")}
          </Button>
        </>
      ) : (
        <p className="text-sm text-text-secondary">
          {agentsQuery.isError ? t("state.error") : t("settings.loading")}
        </p>
      )}
    </section>
  );
}
