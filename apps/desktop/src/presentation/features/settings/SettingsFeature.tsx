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
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { SettingsDeliveryGeneralSection } from "@/presentation/features/settings/SettingsDeliveryGeneralSection";
import { SettingsDeliveryLabelsSection } from "@/presentation/features/settings/SettingsDeliveryLabelsSection";
import { SettingsDevicesNotificationsSection } from "@/presentation/features/settings/SettingsDevicesNotificationsSection";
import { SettingsPermissionsVaultSection } from "@/presentation/features/settings/SettingsPermissionsVaultSection";
import { SettingsProjectGitSection } from "@/presentation/features/settings/SettingsProjectGitSection";
import { SettingsProvidersModelsSection } from "@/presentation/features/settings/SettingsProvidersModelsSection";
import { SettingsStageHooksSection } from "@/presentation/features/settings/SettingsStageHooksSection";
import { SettingsUpdatesSection } from "@/presentation/features/settings/SettingsUpdatesSection";
import { SettingsUsageQuotasSection } from "@/presentation/features/settings/SettingsUsageQuotasSection";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

const STAGES: WorkflowStage[] = ["plan", "implement", "review"];

export function SettingsFeature() {
  const { t } = useTranslation();
  const { settings } = useGateways();
  const queryClient = useQueryClient();
  const { activeProjectId } = useActiveProject();
  const agents = useDetectedAgents();
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);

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
    if (appQuery.data) setDraft(appQuery.data);
  }, [appQuery.data]);

  useEffect(() => {
    void activeProjectId;
    setProjectDraft(null);
  }, [activeProjectId]);

  useEffect(() => {
    if (projectDefaultsQuery.data) setProjectDraft(projectDefaultsQuery.data);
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
    onSuccess: (saved) => {
      setDraft(saved);
      setThemePreference(saved.theme);
      setLocale(saved.language);
      const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
      document.documentElement.classList.toggle(
        "dark",
        resolveTheme(saved.theme, prefersDark) === "dark",
      );
      void queryClient.invalidateQueries({ queryKey: ["settings"] });
    },
  });

  const saveProject = useMutation({
    mutationFn: (next: ProjectAgentDefaults) =>
      settings.updateProjectAgentDefaults(activeProjectId ?? "", next),
    onSuccess: (saved) => {
      setProjectDraft(saved);
      void queryClient.invalidateQueries({ queryKey: ["settings", "project-agents"] });
    },
  });

  if (!draft) {
    return (
      <section className="mx-auto max-w-3xl space-y-6">
        <PanelHeader
          title={t("settings.section.title")}
          description={t("settings.section.subtitle")}
        />
        <p className="text-sm text-text-secondary">{t("settings.loading")}</p>
      </section>
    );
  }

  return (
    <section className="mx-auto max-w-3xl space-y-8">
      <PanelHeader
        title={t("settings.section.title")}
        description={t("settings.section.subtitle")}
      />

      <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
        <h2 className="text-sm font-medium text-text-primary">{t("settings.appearance.title")}</h2>
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t("settings.appearance.theme")}>
            <Select
              value={draft.theme}
              onValueChange={(theme) =>
                setDraft({ ...draft, theme: theme as AppSettings["theme"] })
              }
            >
              <SelectTrigger aria-label={t("settings.appearance.theme")}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {(["system", "dark", "light"] as const).map((mode) => (
                  <SelectItem key={mode} value={mode}>
                    {t(`settings.appearance.theme.${mode}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field label={t("settings.appearance.language")}>
            <Select
              value={draft.language}
              onValueChange={(language) =>
                setDraft({ ...draft, language: language as AppSettings["language"] })
              }
            >
              <SelectTrigger aria-label={t("settings.appearance.language")}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {(["en", "pt-BR", "es"] as const).map((code) => (
                  <SelectItem key={code} value={code}>
                    {t(`settings.appearance.language.${code}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
        </div>
      </div>

      <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
        <h2 className="text-sm font-medium text-text-primary">{t("settings.profile.title")}</h2>
        <Field label={t("settings.profile.name")}>
          <Input
            value={draft.developerName ?? ""}
            onChange={(e) => setDraft({ ...draft, developerName: e.target.value || undefined })}
            placeholder={t("settings.profile.name.placeholder")}
          />
        </Field>
        <Field label={t("settings.profile.email")}>
          <Input
            value={draft.developerEmail ?? ""}
            onChange={(e) => setDraft({ ...draft, developerEmail: e.target.value || undefined })}
            placeholder={t("settings.profile.email.placeholder")}
          />
        </Field>
        <Field label={t("settings.profile.handle")}>
          <Input
            value={draft.developerHandle ?? ""}
            onChange={(e) => setDraft({ ...draft, developerHandle: e.target.value || undefined })}
            placeholder={t("settings.profile.handle.placeholder")}
          />
        </Field>
      </div>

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
      >
        {t("settings.save")}
      </Button>
      {saveApp.isError && saveApp.error instanceof Error ? (
        <p className="text-sm text-destructive" role="alert">
          {saveApp.error.message}
        </p>
      ) : null}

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
          >
            {t("settings.agents.project.save")}
          </Button>
          {saveProject.isError && saveProject.error instanceof Error ? (
            <p className="text-sm text-destructive" role="alert">
              {saveProject.error.message}
            </p>
          ) : null}
        </>
      ) : (
        <p className="text-sm text-text-secondary">{t("settings.agents.project.empty")}</p>
      )}

      <SettingsDeliveryGeneralSection />
      <SettingsDeliveryLabelsSection />
      <SettingsPermissionsVaultSection />
      <SettingsStageHooksSection />
      <SettingsUsageQuotasSection />
      <SettingsProvidersModelsSection />
      <SettingsProjectGitSection activeProjectId={activeProjectId} />
      <SettingsDevicesNotificationsSection />
      <SettingsUpdatesSection />
    </section>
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
