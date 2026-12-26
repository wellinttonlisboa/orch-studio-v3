import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useDeleteStageHook } from "@/application/useCases/stageHook/useDeleteStageHook";
import { useStageHooks } from "@/application/useCases/stageHook/useStageHooks";
import { useUpsertStageHook } from "@/application/useCases/stageHook/useUpsertStageHook";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { CARD_JOURNEY_STEP_ORDER, type CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { HookTiming } from "@/domain/stageHook/hookTiming";
import {
  OrchEntityPicker,
  type OrchEntityPickerItem,
} from "@/presentation/components/orch/OrchEntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";

type HookScope = "project" | "global";

function newHookId(): string {
  return `hook-${crypto.randomUUID()}`;
}

const defaultDraft = {
  id: newHookId(),
  name: "",
  command: "",
  stage: "implement" as CardJourneyStep,
  timing: "pre_stage" as HookTiming,
  timeoutSecs: 60,
  failClosed: true,
  enabled: true,
};

export function SettingsStageHooksSection() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const [scope, setScope] = useState<HookScope>("project");
  const [timingFilter, setTimingFilter] = useState<HookTiming>("pre_stage");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draft, setDraft] = useState(defaultDraft);

  const listProjectId = scope === "global" ? null : activeProjectId;
  const canManage = scope === "global" || Boolean(activeProjectId);

  const hooksQuery = useStageHooks({
    projectId: listProjectId,
    timing: timingFilter,
    enabled: canManage,
  });
  const upsert = useUpsertStageHook();
  const remove = useDeleteStageHook();

  const stepItems: OrchEntityPickerItem[] = useMemo(
    () =>
      CARD_JOURNEY_STEP_ORDER.map((step) => ({
        id: step,
        label: t(`cardJourney.steps.${step}`),
      })),
    [t],
  );

  const hooks = hooksQuery.data ?? [];

  const resetDraft = () => {
    setEditingId(null);
    setDraft({ ...defaultDraft, id: newHookId(), timing: timingFilter });
  };

  const loadHook = (hookId: string) => {
    const hook = hooks.find((h) => h.id === hookId);
    if (!hook) {
      return;
    }
    setEditingId(hook.id);
    setDraft({
      id: hook.id,
      name: hook.name,
      command: hook.command,
      stage: hook.stage,
      timing: hook.timing,
      timeoutSecs: hook.timeoutSecs,
      failClosed: hook.failClosed,
      enabled: hook.enabled,
    });
  };

  const onSave = () => {
    if (!canManage || !draft.name.trim() || !draft.command.trim()) {
      return;
    }
    void upsert
      .mutateAsync({
        id: draft.id,
        projectId: listProjectId,
        stage: draft.stage,
        timing: draft.timing,
        name: draft.name.trim(),
        command: draft.command.trim(),
        timeoutSecs: draft.timeoutSecs,
        failClosed: draft.failClosed,
        enabled: draft.enabled,
      })
      .then(() => resetDraft());
  };

  return (
    <div
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="settings-stage-hooks"
    >
      <div className="space-y-1">
        <h2 className="text-sm font-medium text-text-primary">{t("settings.stageHooks.title")}</h2>
        <p className="text-sm text-text-secondary">{t("settings.stageHooks.subtitle")}</p>
      </div>

      <Tabs
        value={scope}
        onValueChange={(value) => {
          setScope(value as HookScope);
          resetDraft();
        }}
        aria-label={t("settings.stageHooks.scope.label")}
      >
        <TabsList>
          <TabsTrigger value="project" data-testid="settings-stage-hooks-scope-project">
            {t("settings.stageHooks.scope.project")}
          </TabsTrigger>
          <TabsTrigger value="global" data-testid="settings-stage-hooks-scope-global">
            {t("settings.stageHooks.scope.global")}
          </TabsTrigger>
        </TabsList>
      </Tabs>

      <Tabs
        value={timingFilter}
        onValueChange={(value) => {
          setTimingFilter(value as HookTiming);
          setDraft((d) => ({ ...d, timing: value as HookTiming }));
        }}
        aria-label={t("settings.stageHooks.timing.label")}
      >
        <TabsList>
          <TabsTrigger value="pre_stage" data-testid="settings-stage-hooks-timing-pre">
            {t("settings.stageHooks.timing.pre")}
          </TabsTrigger>
          <TabsTrigger value="post_stage" data-testid="settings-stage-hooks-timing-post">
            {t("settings.stageHooks.timing.post")}
          </TabsTrigger>
        </TabsList>
      </Tabs>

      {scope === "project" && !activeProjectId ? (
        <p className="text-sm text-text-muted">{t("settings.stageHooks.noProject")}</p>
      ) : hooksQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("settings.loading")}</p>
      ) : (
        <ul className="space-y-2">
          {hooks.length === 0 ? (
            <li className="text-sm text-text-muted">{t("settings.stageHooks.empty")}</li>
          ) : (
            hooks.map((hook) => (
              <li
                key={hook.id}
                className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
                data-testid={`settings-stage-hook-${hook.id}`}
              >
                <div className="flex min-w-0 flex-wrap items-center gap-2">
                  <span className="font-medium">{hook.name}</span>
                  <Badge variant="outline">{t(`cardJourney.steps.${hook.stage}`)}</Badge>
                  {!hook.enabled ? (
                    <Badge variant="outline">{t("settings.stageHooks.disabled")}</Badge>
                  ) : null}
                  {hook.failClosed ? (
                    <Badge variant="secondary">{t("settings.stageHooks.failClosed")}</Badge>
                  ) : null}
                </div>
                <div className="flex gap-2">
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    data-testid={`settings-stage-hook-edit-${hook.id}`}
                    onClick={() => loadHook(hook.id)}
                  >
                    {t("settings.stageHooks.edit")}
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="ghost"
                    className="text-destructive"
                    disabled={remove.isPending}
                    data-testid={`settings-stage-hook-delete-${hook.id}`}
                    onClick={() => void remove.mutateAsync(hook.id)}
                  >
                    {t("settings.stageHooks.delete")}
                  </Button>
                </div>
              </li>
            ))
          )}
        </ul>
      )}

      {canManage ? (
        <div className="space-y-3 rounded-md border border-border-hairline p-3">
          <h3 className="text-sm font-medium">
            {editingId ? t("settings.stageHooks.formEdit") : t("settings.stageHooks.formNew")}
          </h3>
          <div className="grid gap-3 md:grid-cols-2">
            <div className="space-y-2">
              <Label>{t("settings.stageHooks.stage")}</Label>
              <OrchEntityPicker
                mode="single"
                items={stepItems}
                value={draft.stage}
                onValueChange={(id) => {
                  if (id) {
                    setDraft({ ...draft, stage: id as CardJourneyStep });
                  }
                }}
                placeholder={t("settings.stageHooks.stagePlaceholder")}
                searchPlaceholder={t("settings.stageHooks.stageSearch")}
                emptyLabel={t("settings.stageHooks.stageEmpty")}
                data-testid="settings-stage-hook-stage-picker"
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="stage-hook-name">{t("settings.stageHooks.name")}</Label>
              <Input
                id="stage-hook-name"
                value={draft.name}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                data-testid="settings-stage-hook-name"
              />
            </div>
            <div className="space-y-2 md:col-span-2">
              <Label htmlFor="stage-hook-command">{t("settings.stageHooks.command")}</Label>
              <Input
                id="stage-hook-command"
                value={draft.command}
                onChange={(e) => setDraft({ ...draft, command: e.target.value })}
                className="font-mono text-xs"
                data-testid="settings-stage-hook-command"
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="stage-hook-timeout">{t("settings.stageHooks.timeout")}</Label>
              <Input
                id="stage-hook-timeout"
                type="number"
                min={1}
                value={draft.timeoutSecs}
                onChange={(e) => setDraft({ ...draft, timeoutSecs: Number(e.target.value) || 1 })}
                data-testid="settings-stage-hook-timeout"
              />
            </div>
            <div className="flex items-center gap-2 text-sm">
              <Checkbox
                id="stage-hook-fail-closed"
                checked={draft.failClosed}
                onCheckedChange={(checked) => setDraft({ ...draft, failClosed: checked === true })}
                data-testid="settings-stage-hook-fail-closed"
              />
              <Label htmlFor="stage-hook-fail-closed">
                {t("settings.stageHooks.failClosedToggle")}
              </Label>
            </div>
            <div className="flex items-center gap-2 text-sm">
              <Checkbox
                id="stage-hook-enabled"
                checked={draft.enabled}
                onCheckedChange={(checked) => setDraft({ ...draft, enabled: checked === true })}
                data-testid="settings-stage-hook-enabled"
              />
              <Label htmlFor="stage-hook-enabled">{t("settings.stageHooks.enabled")}</Label>
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              type="button"
              size="sm"
              disabled={upsert.isPending || !draft.name.trim() || !draft.command.trim()}
              data-testid="settings-stage-hook-save"
              onClick={onSave}
            >
              {t("settings.stageHooks.save")}
            </Button>
            {editingId ? (
              <Button type="button" size="sm" variant="ghost" onClick={resetDraft}>
                {t("settings.stageHooks.cancel")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}
    </div>
  );
}
