import { useQuery } from "@tanstack/react-query";
import { type ReactNode, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useClearProjectAgentOverride } from "@/application/useCases/agentProfile/useClearProjectAgentOverride";
import { useCreateAgentProfile } from "@/application/useCases/agentProfile/useCreateAgentProfile";
import { useDeleteAgentProfile } from "@/application/useCases/agentProfile/useDeleteAgentProfile";
import { useListAgentProfiles } from "@/application/useCases/agentProfile/useListAgentProfiles";
import { useListProjectAgentProfiles } from "@/application/useCases/agentProfile/useListProjectAgentProfiles";
import { useProviderModelCatalog } from "@/application/useCases/agentProfile/useProviderModelCatalog";
import { useSaveProjectAgentOverride } from "@/application/useCases/agentProfile/useSaveProjectAgentOverride";
import { useUpdateAgentProfile } from "@/application/useCases/agentProfile/useUpdateAgentProfile";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import { pickModelForProvider } from "@/domain/agentProfile/pickModelForProvider";
import type { ProviderModelCatalog } from "@/domain/agentProfile/providerModelCatalog";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import { Textarea } from "@/presentation/components/ui/textarea";
import { modelLabel } from "@/presentation/features/agents/modelLabel";
import { agentProfileName, agentProfileRole } from "@/presentation/lib/agentProfileTexts";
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

const PERMISSION_CEILINGS = ["read_only", "workspace_write", "approval_required"] as const;

const emptyProfile = (role: string): AgentProfile => ({
  id: "",
  slug: "",
  name: "",
  role,
  providerId: "claude_code",
  modelId: PROVIDER_DEFAULT_MODEL_ID,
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
  const { skills, mcp } = useGateways();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("agents");
  const isGlobal = scope === "global";
  const [filter, setFilter] = useState("");
  const [selectedSlug, setSelectedSlug] = useState<string | null>(null);
  const [editor, setEditor] = useState<AgentProfile>(() =>
    emptyProfile(t("agentProfiles.default.role")),
  );
  const [stageSelection, setStageSelection] = useState<string[]>([]);

  const catalogQuery = useProviderModelCatalog(isGlobal || Boolean(activeProjectId));
  const globalListQuery = useListAgentProfiles(isGlobal || Boolean(activeProjectId));
  const projectListQuery = useListProjectAgentProfiles(
    activeProjectId ?? "",
    !isGlobal && Boolean(activeProjectId),
  );

  const createProfile = useCreateAgentProfile();
  const updateProfile = useUpdateAgentProfile();
  const deleteProfile = useDeleteAgentProfile();
  const saveOverride = useSaveProjectAgentOverride();
  const clearOverride = useClearProjectAgentOverride();

  const skillsQuery = useQuery({
    queryKey: ["skills", "global", skills.kind],
    queryFn: () => skills.listGlobalSkills(),
  });

  const mcpQuery = useQuery({
    queryKey: ["mcp", "global", mcp.kind],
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
        agentProfileName(row.profile, t).toLowerCase().includes(q) ||
        agentProfileRole(row.profile, t).toLowerCase().includes(q),
    );
  }, [filter, listRows, t]);

  const providerItems: EntityPickerItem[] = useMemo(
    () =>
      (catalogQuery.data ?? []).map((entry) => ({
        id: entry.providerId,
        label: entry.providerLabel,
        subtitle: entry.providerId,
      })),
    [catalogQuery.data],
  );

  const modelItems: EntityPickerItem[] = useMemo(() => {
    const provider = catalogQuery.data?.find((c) => c.providerId === editor.providerId);
    return (provider?.models ?? []).map((model) => ({
      id: model.modelId,
      label: modelLabel(model, t),
      subtitle: model.modelId,
    }));
  }, [catalogQuery.data, editor.providerId, t]);

  const effortItems: EntityPickerItem[] = useMemo(() => {
    const provider = catalogQuery.data?.find((c) => c.providerId === editor.providerId);
    const model = provider?.models.find((m) => m.modelId === editor.modelId);
    const efforts = model?.supportedReasoningEfforts ?? ["low", "medium", "high", "max"];
    return efforts.map((effort) => ({
      id: effort,
      label: t(`agentProfiles.reasoning.${effort}`),
    }));
  }, [catalogQuery.data, editor.modelId, editor.providerId, t]);

  const permissionItems: EntityPickerItem[] = useMemo(
    () =>
      PERMISSION_CEILINGS.map((ceiling) => ({
        id: ceiling,
        label: t(`agentProfiles.permission.${ceiling}`),
      })),
    [t],
  );

  const stageItems: EntityPickerItem[] = STAGES.map((stage) => ({
    id: stage,
    label: t(`cardStage.${stage}`),
  }));

  const skillItems: EntityPickerItem[] = useMemo(
    () =>
      (skillsQuery.data ?? []).map((skill) => ({
        id: skill.slug,
        label: skill.name,
        subtitle: skill.slug,
      })),
    [skillsQuery.data],
  );

  const mcpItems: EntityPickerItem[] = useMemo(
    () =>
      (mcpQuery.data ?? []).map((server) => ({
        id: server.id,
        label: server.displayName,
        subtitle: server.id,
      })),
    [mcpQuery.data],
  );

  const applyEffective = (profile: AgentProfile) => {
    setEditor(profile);
    setStageSelection(profile.stageBindings);
  };

  const saveGlobal = async () => {
    const isUpdate =
      selectedSlug != null && globalListQuery.data?.some((p) => p.slug === selectedSlug);
    const saved = isUpdate
      ? await updateProfile.mutateAsync(editor)
      : await createProfile.mutateAsync(editor);
    setSelectedSlug(saved.slug);
    applyEffective(saved);
  };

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
            setEditor(emptyProfile(t("agentProfiles.default.role")));
            setStageSelection([]);
          }}
          projectLabel={projectLabel}
          data-testid="agents-scope-switcher"
        />
      </div>

      {!isGlobal && !canUseProjectScope ? (
        <p className="text-sm text-text-secondary" data-testid="agent-profiles-no-project">
          {t("agentProfiles.empty.noProject")}
        </p>
      ) : (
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
                  setEditor(emptyProfile(t("agentProfiles.default.role")));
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
                      <span className="font-medium text-text-primary">
                        {agentProfileName(row.profile, t)}
                      </span>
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
                      value={agentProfileName(editor, t)}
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
                  <div className="space-y-1.5 sm:col-span-2">
                    <Label htmlFor="agent-profile-role">{t("agentProfiles.field.role")}</Label>
                    <Input
                      id="agent-profile-role"
                      value={editor.role}
                      placeholder={agentProfileRole(editor, t)}
                      disabled={!isGlobal}
                      onChange={(e) => setEditor((p) => ({ ...p, role: e.target.value }))}
                    />
                  </div>
                </div>
                <AgentProfileEditorPickers
                  editor={editor}
                  setEditor={setEditor}
                  catalog={catalogQuery.data ?? []}
                  providerItems={providerItems}
                  modelItems={modelItems}
                  effortItems={effortItems}
                  permissionItems={permissionItems}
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
                  saveGlobalPending={createProfile.isPending || updateProfile.isPending}
                  deleteGlobalPending={deleteProfile.isPending}
                  saveOverridePending={saveOverride.isPending}
                  clearOverridePending={clearOverride.isPending}
                  onSaveGlobal={() => void saveGlobal()}
                  onDeleteGlobal={() => {
                    if (!selectedSlug) return;
                    void deleteProfile.mutateAsync(selectedSlug).then(() => {
                      setSelectedSlug(null);
                      setEditor(emptyProfile(t("agentProfiles.default.role")));
                      setStageSelection([]);
                    });
                  }}
                  onSaveOverride={() => {
                    if (!activeProjectId) return;
                    void saveOverride
                      .mutateAsync({ projectId: activeProjectId, profile: editor })
                      .then((effective) => {
                        applyEffective(effective.profile);
                        setSelectedSlug(effective.profile.slug);
                      });
                  }}
                  onClearOverride={() => {
                    if (!activeProjectId || !selectedSlug) return;
                    void clearOverride
                      .mutateAsync({ projectId: activeProjectId, slug: selectedSlug })
                      .then((effective) => applyEffective(effective.profile));
                  }}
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
  catalog,
  providerItems,
  modelItems,
  effortItems,
  permissionItems,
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
  catalog: ProviderModelCatalog[];
  providerItems: EntityPickerItem[];
  modelItems: EntityPickerItem[];
  effortItems: EntityPickerItem[];
  permissionItems: EntityPickerItem[];
  stageItems: EntityPickerItem[];
  skillItems: EntityPickerItem[];
  mcpItems: EntityPickerItem[];
  stageSelection: string[];
  onStagesChange: (stages: string[]) => void;
  readOnly: boolean;
  t: (key: string) => string;
}) {
  return (
    <>
      <AgentProfilePickerRow label={t("agentProfiles.field.provider")}>
        <EntityPicker
          mode="single"
          items={providerItems}
          value={editor.providerId}
          onValueChange={(id) => {
            if (!id) return;
            const picked = pickModelForProvider(
              catalog,
              id,
              editor.modelId,
              editor.reasoningEffort,
            );
            setEditor((p) => ({
              ...p,
              providerId: id,
              modelId: picked.modelId,
              reasoningEffort: picked.reasoningEffort,
            }));
          }}
          placeholder={t("agentProfiles.picker.provider")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.model")}>
        <EntityPicker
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
        <EntityPicker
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
      <AgentProfilePickerRow label={t("agentProfiles.field.permission")}>
        <EntityPicker
          mode="single"
          items={permissionItems}
          value={editor.permissionCeiling}
          onValueChange={(id) => id && setEditor((p) => ({ ...p, permissionCeiling: id }))}
          placeholder={t("agentProfiles.picker.permission")}
          searchPlaceholder={t("agentProfiles.picker.search")}
          emptyLabel={t("agentProfiles.picker.empty")}
          disabled={readOnly}
        />
      </AgentProfilePickerRow>
      <AgentProfilePickerRow label={t("agentProfiles.field.stages")}>
        <EntityPicker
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
        <EntityPicker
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
        <EntityPicker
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
  saveGlobalPending,
  deleteGlobalPending,
  saveOverridePending,
  clearOverridePending,
  onSaveGlobal,
  onDeleteGlobal,
  onSaveOverride,
  onClearOverride,
  t,
}: {
  isGlobal: boolean;
  editor: AgentProfile;
  selectedSlug: string | null;
  saveGlobalPending: boolean;
  deleteGlobalPending: boolean;
  saveOverridePending: boolean;
  clearOverridePending: boolean;
  onSaveGlobal: () => void;
  onDeleteGlobal: () => void;
  onSaveOverride: () => void;
  onClearOverride: () => void;
  t: (key: string) => string;
}) {
  if (isGlobal) {
    return (
      <div className="flex flex-wrap gap-2">
        <Button size="sm" onClick={onSaveGlobal} disabled={saveGlobalPending}>
          {t("agentProfiles.action.save")}
        </Button>
        {selectedSlug && !editor.isBuiltin ? (
          <Button
            size="sm"
            variant="outline"
            onClick={onDeleteGlobal}
            disabled={deleteGlobalPending}
          >
            {t("agentProfiles.action.delete")}
          </Button>
        ) : null}
      </div>
    );
  }
  return (
    <div className="flex flex-wrap gap-2">
      <Button size="sm" onClick={onSaveOverride} disabled={!selectedSlug || saveOverridePending}>
        {t("agentProfiles.action.override")}
      </Button>
      {selectedSlug ? (
        <Button
          size="sm"
          variant="outline"
          onClick={onClearOverride}
          disabled={clearOverridePending}
        >
          {t("agentProfiles.action.resetOverride")}
        </Button>
      ) : null}
    </div>
  );
}
