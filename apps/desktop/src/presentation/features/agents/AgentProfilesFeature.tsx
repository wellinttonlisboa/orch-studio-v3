import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import {
  OrchEntityPicker,
  type OrchEntityPickerItem,
} from "@/presentation/components/orch/OrchEntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import { Textarea } from "@/presentation/components/ui/textarea";
import { cn } from "@/presentation/lib/cn";

const STAGES = [
  "specify",
  "analysis",
  "test_design",
  "tasks",
  "prompts",
  "implement",
  "review",
  "verdict",
  "release",
] as const;

const emptyProfile = (): AgentProfile => ({
  id: "",
  slug: "",
  name: "",
  role: "",
  providerId: "claude_code",
  modelId: "claude-sonnet-4-5",
  reasoningEffort: "medium",
  permissionCeiling: "read_only",
  stageBindings: ["specify"],
  skillIds: [],
  allowedMcpServers: [],
  systemInstructions: null,
  isBuiltin: false,
});

export function AgentProfilesFeature() {
  const { t } = useTranslation();
  const { agentProfile, skills, mcp } = useGateways();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("agents");
  const queryClient = useQueryClient();
  const isGlobal = scope === "global";
  const [filter, setFilter] = useState("");
  const [selectedSlug, setSelectedSlug] = useState<string | null>(null);
  const [editor, setEditor] = useState<AgentProfile>(emptyProfile);
  const [stageSelection, setStageSelection] = useState<string[]>([]);

  const catalogQuery = useQuery({
    queryKey: ["provider-model-catalog", agentProfile.kind],
    queryFn: () => agentProfile.listProviderModelCatalog(),
  });

  const globalListQuery = useQuery({
    queryKey: ["agent-profiles", "global", agentProfile.kind],
    queryFn: () => agentProfile.listAgentProfiles(),
    enabled: isGlobal || Boolean(activeProjectId),
  });

  const projectListQuery = useQuery({
    queryKey: ["agent-profiles", "project", activeProjectId, agentProfile.kind],
    queryFn: () => agentProfile.listProjectAgentProfiles(activeProjectId ?? ""),
    enabled: !isGlobal && Boolean(activeProjectId),
  });

  const skillsQuery = useQuery({
    queryKey: ["skills", "global", agentProfile.kind],
    queryFn: () => skills.listGlobalSkills(),
  });

  const mcpQuery = useQuery({
    queryKey: ["mcp", "global", agentProfile.kind],
    queryFn: () => mcp.listMcpServers(null),
  });

  const listRows = useMemo(() => {
    if (isGlobal) {
      return (globalListQuery.data ?? []).map((profile) => ({
        profile,
        source: "inherited" as const,
      }));
    }
    return (projectListQuery.data ?? []).map((row) => ({
      profile: row.profile,
      source: row.source,
    }));
  }, [globalListQuery.data, isGlobal, projectListQuery.data]);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return listRows;
    return listRows.filter(
      (row) =>
        row.profile.slug.includes(q) ||
        row.profile.name.toLowerCase().includes(q) ||
        row.profile.role.toLowerCase().includes(q),
    );
  }, [filter, listRows]);

  const providerItems: OrchEntityPickerItem[] = useMemo(
    () =>
      (catalogQuery.data ?? []).map((entry) => ({
        id: entry.providerId,
        label: entry.providerLabel,
        subtitle: entry.providerId,
      })),
    [catalogQuery.data],
  );

  const modelItems: OrchEntityPickerItem[] = useMemo(() => {
    const provider = catalogQuery.data?.find((c) => c.providerId === editor.providerId);
    return (provider?.models ?? []).map((model) => ({
      id: model.modelId,
      label: model.label,
      subtitle: model.modelId,
    }));
  }, [catalogQuery.data, editor.providerId]);

  const effortItems: OrchEntityPickerItem[] = useMemo(() => {
    const provider = catalogQuery.data?.find((c) => c.providerId === editor.providerId);
    const model = provider?.models.find((m) => m.modelId === editor.modelId);
    const efforts = model?.supportedReasoningEfforts ?? ["low", "medium", "high", "max"];
    return efforts.map((effort) => ({
      id: effort,
      label: t(`agentProfiles.reasoning.${effort}`),
    }));
  }, [catalogQuery.data, editor.modelId, editor.providerId, t]);

  const stageItems: OrchEntityPickerItem[] = STAGES.map((stage) => ({
    id: stage,
    label: t(`agentProfiles.stage.${stage}`),
  }));

  const skillItems: OrchEntityPickerItem[] = useMemo(
    () =>
      (skillsQuery.data ?? []).map((skill) => ({
        id: skill.slug,
        label: skill.name,
        subtitle: skill.slug,
      })),
    [skillsQuery.data],
  );

  const mcpItems: OrchEntityPickerItem[] = useMemo(
    () =>
      (mcpQuery.data ?? []).map((server) => ({
        id: server.id,
        label: server.displayName,
        subtitle: server.id,
      })),
    [mcpQuery.data],
  );

  const invalidate = () => {
    void queryClient.invalidateQueries({ queryKey: ["agent-profiles"] });
  };

  const saveGlobal = useMutation({
    mutationFn: (profile: AgentProfile) =>
      selectedSlug && globalListQuery.data?.some((p) => p.slug === selectedSlug)
        ? agentProfile.updateAgentProfile(profile)
        : agentProfile.createAgentProfile(profile),
    onSuccess: (saved) => {
      setSelectedSlug(saved.slug);
      setEditor(saved);
      setStageSelection(saved.stageBindings);
      invalidate();
    },
  });

  const deleteGlobal = useMutation({
    mutationFn: (slug: string) => agentProfile.deleteAgentProfile(slug),
    onSuccess: () => {
      setSelectedSlug(null);
      setEditor(emptyProfile());
      setStageSelection([]);
      invalidate();
    },
  });

  const saveOverride = useMutation({
    mutationFn: (profile: AgentProfile) =>
      agentProfile.saveProjectAgentOverride(activeProjectId ?? "", profile.slug, {
        providerId: profile.providerId,
        modelId: profile.modelId,
        reasoningEffort: profile.reasoningEffort,
        permissionCeiling: profile.permissionCeiling,
        stageBindings: profile.stageBindings,
        skillIds: profile.skillIds,
        allowedMcpServers: profile.allowedMcpServers,
        systemInstructions: profile.systemInstructions,
      }),
    onSuccess: () => invalidate(),
  });

  const clearOverride = useMutation({
    mutationFn: (slug: string) =>
      agentProfile.clearProjectAgentOverride(activeProjectId ?? "", slug),
    onSuccess: () => invalidate(),
  });

  const openRow = (profile: AgentProfile, stages: string[]) => {
    setSelectedSlug(profile.slug);
    setEditor(profile);
    setStageSelection(stages.length > 0 ? stages : profile.stageBindings);
  };

  const syncEditorStages = (stages: string[]) => {
    setStageSelection(stages);
    setEditor((prev) => ({ ...prev, stageBindings: stages }));
  };

  return (
    <section className="space-y-6">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PanelHeader
          title={t("agentProfiles.section.title")}
          description={t("agentProfiles.section.subtitle")}
          headingTestId="agent-profiles-feature-title"
        />
        <ScopeSwitcher
          scope={scope}
          onScopeChange={(next) => {
            setScope(next);
            setSelectedSlug(null);
            setEditor(emptyProfile());
            setStageSelection([]);
          }}
          projectLabel={projectLabel}
          data-testid="agents-scope-switcher"
        />
      </div>

      {!isGlobal && !canUseProjectScope ? null : (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
          <div className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4">
            <Input
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder={t("agentProfiles.search.placeholder")}
              aria-label={t("agentProfiles.search.label")}
              data-testid="agent-profiles-catalog-search"
            />
            {isGlobal ? (
              <Button
                variant="outline"
                size="sm"
                animatedIcon="check"
                onClick={() => {
                  setSelectedSlug(null);
                  setEditor(emptyProfile());
                  setStageSelection(["specify"]);
                }}
              >
                {t("agentProfiles.new")}
              </Button>
            ) : null}
            <ul className="space-y-2">
              {filtered.map((row) => (
                <li key={row.profile.slug}>
                  <button
                    type="button"
                    className={cn(
                      "flex w-full items-center justify-between gap-2 rounded-md px-2 py-2 text-left text-sm hover:bg-accent-muted",
                      selectedSlug === row.profile.slug && "bg-accent-muted",
                    )}
                    onClick={() => openRow(row.profile, row.profile.stageBindings)}
                  >
                    <span>
                      <span className="font-medium text-text-primary">{row.profile.name}</span>
                      <span className="block text-xs text-text-secondary">{row.profile.slug}</span>
                    </span>
                    {!isGlobal ? (
                      <Badge
                        variant="outline"
                        className={cn(
                          "text-[10px] uppercase tracking-wide",
                          row.source === "project_override"
                            ? "border-text-primary text-text-primary"
                            : "border-border-hairline text-text-secondary",
                        )}
                      >
                        {row.source === "project_override"
                          ? t("agentProfiles.badge.override")
                          : t("agentProfiles.badge.inherited")}
                      </Badge>
                    ) : null}
                  </button>
                </li>
              ))}
            </ul>
          </div>

          <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
            {selectedSlug || isGlobal ? (
              <>
                <div className="grid gap-3 sm:grid-cols-2">
                  <div className="space-y-1.5">
                    <Label htmlFor="agent-profile-name">{t("agentProfiles.field.name")}</Label>
                    <Input
                      id="agent-profile-name"
                      value={editor.name}
                      disabled={!isGlobal || editor.isBuiltin}
                      onChange={(e) => setEditor((p) => ({ ...p, name: e.target.value }))}
                    />
                  </div>
                  <div className="space-y-1.5">
                    <Label htmlFor="agent-profile-slug">{t("agentProfiles.field.slug")}</Label>
                    <Input
                      id="agent-profile-slug"
                      value={editor.slug}
                      disabled={!isGlobal || Boolean(selectedSlug)}
                      onChange={(e) => setEditor((p) => ({ ...p, slug: e.target.value }))}
                    />
                  </div>
                </div>
                <AgentProfileEditorPickers
                  editor={editor}
                  setEditor={setEditor}
                  providerItems={providerItems}
                  modelItems={modelItems}
                  effortItems={effortItems}
                  stageItems={stageItems}
                  skillItems={skillItems}
                  mcpItems={mcpItems}
                  stageSelection={stageSelection}
                  onStagesChange={syncEditorStages}
                  readOnly={false}
                  t={t}
                />
                <AgentProfileEditorActions
                  isGlobal={isGlobal}
                  editor={editor}
                  selectedSlug={selectedSlug}
                  saveGlobal={saveGlobal}
                  deleteGlobal={deleteGlobal}
                  saveOverride={saveOverride}
                  clearOverride={clearOverride}
                  t={t}
                />
              </>
            ) : (
              <p className="text-sm text-text-secondary">{t("agentProfiles.selectHint")}</p>
            )}
          </div>
        </div>
      )}
    </section>
  );
}

function AgentProfileEditorPickers({
  editor,
  setEditor,
  providerItems,
  modelItems,
  effortItems,
  stageItems,
  skillItems,
  mcpItems,
  stageSelection,
  onStagesChange,
  readOnly,
  t,
}: {
  editor: AgentProfile;
  setEditor: React.Dispatch<React.SetStateAction<AgentProfile>>;
  providerItems: OrchEntityPickerItem[];
  modelItems: OrchEntityPickerItem[];
  effortItems: OrchEntityPickerItem[];
  stageItems: OrchEntityPickerItem[];
  skillItems: OrchEntityPickerItem[];
  mcpItems: OrchEntityPickerItem[];
  stageSelection: string[];
  onStagesChange: (stages: string[]) => void;
  readOnly: boolean;
  t: (key: string) => string;
}) {
  return (
    <>
      <AgentProfilePickerRow label={t("agentProfiles.field.provider")}>
        <OrchEntityPicker
          mode="single"
          items={providerItems}
          value={editor.providerId}
          onValueChange={(id) =>
            id &&
            setEditor((p) => ({ ...p, providerId: id, modelId: modelItems[0]?.id ?? p.modelId }))
          }
          placeholder={t("agentProfiles.picker.provider")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.model")}>
        <OrchEntityPicker
          mode="single"
          items={modelItems}
          value={editor.modelId}
          onValueChange={(id) => id && setEditor((p) => ({ ...p, modelId: id }))}
          placeholder={t("agentProfiles.picker.model")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.reasoning")}>
        <OrchEntityPicker
          mode="single"
          items={effortItems}
          value={editor.reasoningEffort}
          onValueChange={(id) => id && setEditor((p) => ({ ...p, reasoningEffort: id }))}
          placeholder={t("agentProfiles.picker.reasoning")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.stages")}>
        <OrchEntityPicker
          mode="multiple"
          items={stageItems}
          value={stageSelection}
          onValueChange={onStagesChange}
          placeholder={t("agentProfiles.picker.stages")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.skills")}>
        <OrchEntityPicker
          mode="multiple"
          items={skillItems}
          value={editor.skillIds}
          onValueChange={(ids) => setEditor((p) => ({ ...p, skillIds: ids }))}
          placeholder={t("agentProfiles.picker.skills")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.mcp")}>
        <OrchEntityPicker
          mode="multiple"
          items={mcpItems}
          value={editor.allowedMcpServers}
          onValueChange={(ids) => setEditor((p) => ({ ...p, allowedMcpServers: ids }))}
          placeholder={t("agentProfiles.picker.mcp")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <div className="space-y-1.5">
        <Label htmlFor="agent-profile-instructions">{t("agentProfiles.field.instructions")}</Label>
        <Textarea
          id="agent-profile-instructions"
          value={editor.systemInstructions ?? ""}
          onChange={(e) =>
            setEditor((p) => ({
              ...p,
              systemInstructions: e.target.value.length > 0 ? e.target.value : null,
            }))
          }
          rows={4}
        />
      </div>
    </>
  );
}

function AgentProfilePickerRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-1.5">
      <Label>{label}</Label>
      {children}
    </div>
  );
}

function AgentProfileEditorActions({
  isGlobal,
  editor,
  selectedSlug,
  saveGlobal,
  deleteGlobal,
  saveOverride,
  clearOverride,
  t,
}: {
  isGlobal: boolean;
  editor: AgentProfile;
  selectedSlug: string | null;
  saveGlobal: { mutateAsync: (p: AgentProfile) => Promise<AgentProfile>; isPending: boolean };
  deleteGlobal: { mutateAsync: (slug: string) => Promise<void>; isPending: boolean };
  saveOverride: { mutateAsync: (p: AgentProfile) => Promise<unknown>; isPending: boolean };
  clearOverride: { mutateAsync: (slug: string) => Promise<unknown>; isPending: boolean };
  t: (key: string) => string;
}) {
  if (isGlobal) {
    return (
      <div className="flex flex-wrap gap-2">
        <Button
          size="sm"
          onClick={() => void saveGlobal.mutateAsync(editor)}
          disabled={saveGlobal.isPending}
        >
          {t("agentProfiles.action.save")}
        </Button>
        {selectedSlug && !editor.isBuiltin ? (
          <Button
            size="sm"
            variant="outline"
            onClick={() => void deleteGlobal.mutateAsync(selectedSlug)}
            disabled={deleteGlobal.isPending}
          >
            {t("agentProfiles.action.delete")}
          </Button>
        ) : null}
      </div>
    );
  }
  return (
    <div className="flex flex-wrap gap-2">
      <Button
        size="sm"
        onClick={() => void saveOverride.mutateAsync(editor)}
        disabled={!selectedSlug || saveOverride.isPending}
      >
        {t("agentProfiles.action.override")}
      </Button>
      {selectedSlug ? (
        <Button
          size="sm"
          variant="outline"
          onClick={() => void clearOverride.mutateAsync(selectedSlug)}
          disabled={clearOverride.isPending}
        >
          {t("agentProfiles.action.resetOverride")}
        </Button>
      ) : null}
    </div>
  );
}
