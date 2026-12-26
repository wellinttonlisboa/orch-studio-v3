import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type {
  AppSettings,
  ProjectAgentDefaults,
  WorkflowStage,
} from "@/domain/settings/appSettings";
import { Button } from "@/presentation/components/ui/button";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

const STAGES: WorkflowStage[] = ["plan", "implement", "review"];

export function SettingsAgentsDefaultsSection() {
  const { t } = useTranslation();
  const { settings } = useGateways();
  const queryClient = useQueryClient();
  const { activeProjectId } = useActiveProject();
  const agents = useDetectedAgents();

  const appQuery = useQuery({
    queryKey: ["settings", "app", settings.kind],
    queryFn: () => settings.getAppSettings(),
  });

  const projectDefaultsQuery = useQuery({
    queryKey: ["settings", "project-agents", activeProjectId, settings.kind],
    queryFn: () => settings.getProjectAgentDefaults(activeProjectId ?? ""),
    enabled: Boolean(activeProjectId),
  });

  const [draft, setDraft] = useState<AppSettings | null>(null);
  const [projectDraft, setProjectDraft] = useState<ProjectAgentDefaults | null>(null);

  useEffect(() => {
    if (appQuery.data) {
      setDraft(appQuery.data);
    }
  }, [appQuery.data]);

  useEffect(() => {
    void activeProjectId;
    setProjectDraft(null);
  }, [activeProjectId]);

  useEffect(() => {
    if (projectDefaultsQuery.data) {
      setProjectDraft(projectDefaultsQuery.data);
    }
  }, [projectDefaultsQuery.data]);

  const agentOptions = useMemo(
    () =>
      (agents.data?.agents ?? [])
        .filter((a) => a.installed)
        .map((a) => ({ value: a.kind, label: a.displayName })),
    [agents.data?.agents],
  );

  const saveApp = useMutation({
    mutationFn: (next: AppSettings) => settings.updateAppSettings(next),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["settings"] });
    },
  });

  const saveProject = useMutation({
    mutationFn: (next: ProjectAgentDefaults) =>
      settings.updateProjectAgentDefaults(activeProjectId ?? "", next),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["settings", "project-agents"] });
    },
  });

  if (!draft) {
    return <p className="text-sm text-text-secondary">{t("settings.loading")}</p>;
  }

  return (
    <div className="space-y-6" data-testid="settings-agents-defaults">
      <AgentDefaultsSection
        title={t("settings.agents.global.title")}
        description={t("settings.agents.global.subtitle")}
        globalKind={draft.globalAgentKind}
        stageKinds={draft.stageAgentKinds}
        agentOptions={agentOptions}
        onGlobalKind={(globalAgentKind) => setDraft({ ...draft, globalAgentKind })}
        onStageKind={(stage, slug) =>
          setDraft({
            ...draft,
            stageAgentKinds: { ...draft.stageAgentKinds, [stage]: slug },
          })
        }
      />
      <Button
        onClick={() => saveApp.mutate(draft)}
        disabled={saveApp.isPending}
        animatedIcon="check"
        data-testid="settings-agents-global-save"
      >
        {t("settings.save")}
      </Button>

      {activeProjectId && projectDraft ? (
        <>
          <AgentDefaultsSection
            title={t("settings.agents.project.title")}
            description={t("settings.agents.project.subtitle")}
            globalKind={projectDraft.projectAgentKind}
            stageKinds={projectDraft.stageAgentKinds}
            agentOptions={agentOptions}
            onGlobalKind={(projectAgentKind) =>
              setProjectDraft({ ...projectDraft, projectAgentKind })
            }
            onStageKind={(stage, slug) =>
              setProjectDraft({
                ...projectDraft,
                stageAgentKinds: { ...projectDraft.stageAgentKinds, [stage]: slug },
              })
            }
          />
          <Button
            onClick={() => saveProject.mutate(projectDraft)}
            disabled={saveProject.isPending}
            animatedIcon="check"
            data-testid="settings-agents-project-save"
          >
            {t("settings.agents.project.save")}
          </Button>
        </>
      ) : (
        <p className="text-sm text-text-secondary">{t("settings.agents.project.empty")}</p>
      )}
    </div>
  );
}

function AgentDefaultsSection({
  title,
  description,
  globalKind,
  stageKinds,
  agentOptions,
  onGlobalKind,
  onStageKind,
}: {
  title: string;
  description: string;
  globalKind?: string;
  stageKinds: Partial<Record<WorkflowStage, string>>;
  agentOptions: { value: string; label: string }[];
  onGlobalKind: (slug?: string) => void;
  onStageKind: (stage: WorkflowStage, slug?: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <h2 className="text-sm font-medium text-text-primary">{title}</h2>
      <p className="text-sm text-text-secondary">{description}</p>
      <Field label={t("settings.agents.default")}>
        <Select
          value={globalKind ?? "__none__"}
          onValueChange={(value) => onGlobalKind(value === "__none__" ? undefined : value)}
        >
          <SelectTrigger aria-label={t("settings.agents.default")}>
            <SelectValue placeholder={t("settings.agents.none")} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="__none__">{t("settings.agents.none")}</SelectItem>
            {agentOptions.map((opt) => (
              <SelectItem key={opt.value} value={opt.value}>
                {opt.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </Field>
      {STAGES.map((stage) => (
        <Field key={stage} label={t(`settings.agents.stage.${stage}`)}>
          <Select
            value={stageKinds[stage] ?? "__none__"}
            onValueChange={(value) => onStageKind(stage, value === "__none__" ? undefined : value)}
          >
            <SelectTrigger aria-label={t(`settings.agents.stage.${stage}`)}>
              <SelectValue placeholder={t("settings.agents.none")} />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="__none__">{t("settings.agents.none")}</SelectItem>
              {agentOptions.map((opt) => (
                <SelectItem key={opt.value} value={opt.value}>
                  {opt.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Field>
      ))}
    </div>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-2">
      <Label>{label}</Label>
      {children}
    </div>
  );
}
