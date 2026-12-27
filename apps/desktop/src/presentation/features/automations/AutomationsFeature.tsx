import { type ReactNode, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAutomationRuns } from "@/application/useCases/automations/useAutomationRuns";
import { useDeleteEventTrigger } from "@/application/useCases/automations/useDeleteEventTrigger";
import { useDeleteScheduledRoutine } from "@/application/useCases/automations/useDeleteScheduledRoutine";
import { useEventTriggers } from "@/application/useCases/automations/useEventTriggers";
import { useRunScheduledRoutine } from "@/application/useCases/automations/useRunScheduledRoutine";
import { useScheduledRoutines } from "@/application/useCases/automations/useScheduledRoutines";
import { useUpsertEventTrigger } from "@/application/useCases/automations/useUpsertEventTrigger";
import { useUpsertScheduledRoutine } from "@/application/useCases/automations/useUpsertScheduledRoutine";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import type { AutomationActionKind } from "@/domain/automations/automationActionKind";
import { AUTOMATION_ACTION_KINDS } from "@/domain/automations/automationActionKind";
import type { AutomationEventKind } from "@/domain/automations/automationEventKind";
import { AUTOMATION_EVENT_KINDS } from "@/domain/automations/automationEventKind";
import { CARD_WORK_STAGES, type CardWorkStage } from "@/domain/board/cardStage";
import { EntityPicker, type EntityPickerItem } from "@/presentation/components/common/EntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { activityTextLabel } from "@/presentation/lib/activityTextLabel";

function newTriggerId(): string {
  return `trigger-${crypto.randomUUID()}`;
}

function newRoutineId(): string {
  return `routine-${crypto.randomUUID()}`;
}

export function AutomationsFeature() {
  const { t } = useTranslation();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("automations");
  const listProjectId = scope === "global" ? null : activeProjectId;
  const canManage = scope === "global" || Boolean(activeProjectId);
  const [mainTab, setMainTab] = useState<"triggers" | "routines" | "runs">("triggers");

  return (
    <section className="mx-auto max-w-6xl space-y-6" data-testid="automations-feature">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PanelHeader
          title={t("automations.section.title")}
          description={t("automations.section.subtitle")}
        />
        <ScopeSwitcher
          scope={scope}
          onScopeChange={setScope}
          projectLabel={projectLabel}
          data-testid="automations-scope-switcher"
        />
      </div>

      {scope === "project" && !canUseProjectScope ? (
        <p className="text-sm text-text-muted">{t("automations.noProject")}</p>
      ) : (
        <Tabs value={mainTab} onValueChange={(v) => setMainTab(v as typeof mainTab)}>
          <TabsList aria-label={t("automations.tabs.label")}>
            <TabsTrigger value="triggers" data-testid="automations-tab-triggers">
              {t("automations.tabs.triggers")}
            </TabsTrigger>
            <TabsTrigger value="routines" data-testid="automations-tab-routines">
              {t("automations.tabs.routines")}
            </TabsTrigger>
            <TabsTrigger value="runs" data-testid="automations-tab-runs">
              {t("automations.tabs.runs")}
            </TabsTrigger>
          </TabsList>
          <TabsContent value="triggers" className="mt-4">
            <EventTriggersPanel listProjectId={listProjectId} canManage={canManage} />
          </TabsContent>
          <TabsContent value="routines" className="mt-4">
            <ScheduledRoutinesPanel listProjectId={listProjectId} canManage={canManage} />
          </TabsContent>
          <TabsContent value="runs" className="mt-4">
            <AutomationRunsPanel listProjectId={listProjectId} canManage={canManage} />
          </TabsContent>
        </Tabs>
      )}
    </section>
  );
}

function EventTriggersPanel({
  listProjectId,
  canManage,
}: {
  listProjectId: string | null;
  canManage: boolean;
}) {
  const { t } = useTranslation();
  const triggersQuery = useEventTriggers({ projectId: listProjectId, enabled: canManage });
  const upsert = useUpsertEventTrigger();
  const remove = useDeleteEventTrigger();
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draft, setDraft] = useState({
    id: newTriggerId(),
    name: "",
    eventKind: "card_stage_changed" as AutomationEventKind,
    stageFilter: null as CardWorkStage | null,
    actionKind: "run_doctor" as AutomationActionKind,
    actionPayload: "",
    enabled: true,
  });

  const eventItems: EntityPickerItem[] = useMemo(
    () =>
      AUTOMATION_EVENT_KINDS.map((kind) => ({
        id: kind,
        label: t(`automations.eventKind.${kind}`),
      })),
    [t],
  );
  const actionItems: EntityPickerItem[] = useMemo(
    () =>
      AUTOMATION_ACTION_KINDS.map((kind) => ({
        id: kind,
        label: t(`automations.actionKind.${kind}`),
      })),
    [t],
  );
  const stepItems: EntityPickerItem[] = useMemo(
    () =>
      CARD_WORK_STAGES.map((step) => ({
        id: step,
        label: t(`cardStage.${step}`),
      })),
    [t],
  );

  const triggers = triggersQuery.data ?? [];

  const resetDraft = () => {
    setEditingId(null);
    setDraft({
      id: newTriggerId(),
      name: "",
      eventKind: "card_stage_changed",
      stageFilter: null,
      actionKind: "run_doctor",
      actionPayload: "",
      enabled: true,
    });
  };

  const loadTrigger = (id: string) => {
    const row = triggers.find((tr) => tr.id === id);
    if (!row) {
      return;
    }
    setEditingId(row.id);
    setDraft({
      id: row.id,
      name: row.name,
      eventKind: row.eventKind,
      stageFilter: row.stageFilter,
      actionKind: row.actionKind,
      actionPayload: row.actionPayload ?? "",
      enabled: row.enabled,
    });
  };

  const onSave = () => {
    if (!canManage || !draft.name.trim()) {
      return;
    }
    void upsert
      .mutateAsync({
        id: draft.id,
        projectId: listProjectId,
        name: draft.name.trim(),
        eventKind: draft.eventKind,
        stageFilter: draft.stageFilter,
        actionKind: draft.actionKind,
        actionPayload: draft.actionPayload.trim() || null,
        enabled: draft.enabled,
      })
      .then(() => resetDraft());
  };

  return (
    <div className="space-y-4" data-testid="automations-event-triggers">
      {triggersQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : (
        <ul className="space-y-2">
          {triggers.length === 0 ? (
            <li className="text-sm text-text-muted">{t("automations.triggers.empty")}</li>
          ) : (
            triggers.map((trigger) => (
              <li
                key={trigger.id}
                className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
                data-testid={`automations-event-trigger-${trigger.id}`}
              >
                <div className="flex min-w-0 flex-wrap items-center gap-2">
                  <span className="font-medium">{trigger.name}</span>
                  <Badge variant="outline">{t(`automations.eventKind.${trigger.eventKind}`)}</Badge>
                  <Badge variant="secondary">
                    {t(`automations.actionKind.${trigger.actionKind}`)}
                  </Badge>
                  {!trigger.enabled ? (
                    <Badge variant="outline">{t("automations.disabled")}</Badge>
                  ) : null}
                </div>
                <div className="flex gap-2">
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    data-testid={`automations-event-trigger-edit-${trigger.id}`}
                    onClick={() => loadTrigger(trigger.id)}
                  >
                    {t("automations.edit")}
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="ghost"
                    className="text-destructive"
                    data-testid={`automations-event-trigger-delete-${trigger.id}`}
                    onClick={() => void remove.mutateAsync(trigger.id)}
                  >
                    {t("automations.delete")}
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
            {editingId ? t("automations.triggers.formEdit") : t("automations.triggers.formNew")}
          </h3>
          <div className="grid gap-3 md:grid-cols-2">
            <FormField label={t("automations.triggers.eventKind")}>
              <EntityPicker
                mode="single"
                items={eventItems}
                value={draft.eventKind}
                onValueChange={(id) => {
                  if (id && AUTOMATION_EVENT_KINDS.includes(id as AutomationEventKind)) {
                    setDraft({ ...draft, eventKind: id as AutomationEventKind });
                  }
                }}
                placeholder={t("automations.triggers.eventKindPlaceholder")}
                searchPlaceholder={t("automations.triggers.eventKindSearch")}
                emptyLabel={t("automations.triggers.eventKindEmpty")}
                data-testid="automations-event-kind-picker"
              />
            </FormField>
            <FormField label={t("automations.triggers.actionKind")}>
              <EntityPicker
                mode="single"
                items={actionItems}
                value={draft.actionKind}
                onValueChange={(id) => {
                  if (id && AUTOMATION_ACTION_KINDS.includes(id as AutomationActionKind)) {
                    setDraft({ ...draft, actionKind: id as AutomationActionKind });
                  }
                }}
                placeholder={t("automations.triggers.actionKindPlaceholder")}
                searchPlaceholder={t("automations.triggers.actionKindSearch")}
                emptyLabel={t("automations.triggers.actionKindEmpty")}
                data-testid="automations-action-kind-picker"
              />
            </FormField>
            <FormField label={t("automations.triggers.stageFilter")}>
              <EntityPicker
                mode="single"
                items={stepItems}
                value={draft.stageFilter}
                onValueChange={(id) =>
                  setDraft({
                    ...draft,
                    stageFilter: id ? (id as CardWorkStage) : null,
                  })
                }
                allowClear
                placeholder={t("automations.triggers.stageFilterPlaceholder")}
                searchPlaceholder={t("automations.triggers.stageFilterSearch")}
                emptyLabel={t("automations.triggers.stageFilterEmpty")}
                data-testid="automations-stage-filter-picker"
              />
            </FormField>
            <FormField label={t("automations.triggers.name")}>
              <Input
                value={draft.name}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                data-testid="automations-event-trigger-name"
              />
            </FormField>
            <FormField label={t("automations.triggers.payload")} className="md:col-span-2">
              <Input
                value={draft.actionPayload}
                onChange={(e) => setDraft({ ...draft, actionPayload: e.target.value })}
                className="font-mono text-xs"
                data-testid="automations-event-trigger-payload"
              />
            </FormField>
            <div className="flex items-center gap-2 text-sm">
              <Checkbox
                id="automations-trigger-enabled"
                checked={draft.enabled}
                onCheckedChange={(checked) => setDraft({ ...draft, enabled: checked === true })}
                data-testid="automations-event-trigger-enabled"
              />
              <Label htmlFor="automations-trigger-enabled">{t("automations.enabled")}</Label>
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              type="button"
              size="sm"
              disabled={upsert.isPending || !draft.name.trim()}
              data-testid="automations-event-trigger-save"
              onClick={onSave}
            >
              {t("automations.save")}
            </Button>
            {editingId ? (
              <Button type="button" size="sm" variant="ghost" onClick={resetDraft}>
                {t("automations.cancel")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}
    </div>
  );
}

function ScheduledRoutinesPanel({
  listProjectId,
  canManage,
}: {
  listProjectId: string | null;
  canManage: boolean;
}) {
  const { t } = useTranslation();
  const routinesQuery = useScheduledRoutines(listProjectId, canManage);
  const upsert = useUpsertScheduledRoutine();
  const remove = useDeleteScheduledRoutine();
  const runNow = useRunScheduledRoutine();
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draft, setDraft] = useState({
    id: newRoutineId(),
    name: "",
    cronExpression: "@every 1h",
    actionKind: "run_doctor" as AutomationActionKind,
    actionPayload: "",
    enabled: true,
  });

  const actionItems: EntityPickerItem[] = useMemo(
    () =>
      AUTOMATION_ACTION_KINDS.map((kind) => ({
        id: kind,
        label: t(`automations.actionKind.${kind}`),
      })),
    [t],
  );

  const routines = routinesQuery.data ?? [];

  const resetDraft = () => {
    setEditingId(null);
    setDraft({
      id: newRoutineId(),
      name: "",
      cronExpression: "@every 1h",
      actionKind: "run_doctor",
      actionPayload: "",
      enabled: true,
    });
  };

  const loadRoutine = (id: string) => {
    const row = routines.find((r) => r.id === id);
    if (!row) {
      return;
    }
    setEditingId(row.id);
    setDraft({
      id: row.id,
      name: row.name,
      cronExpression: row.cronExpression,
      actionKind: row.actionKind,
      actionPayload: row.actionPayload ?? "",
      enabled: row.enabled,
    });
  };

  const onSave = () => {
    if (!canManage || !draft.name.trim() || !draft.cronExpression.trim()) {
      return;
    }
    void upsert
      .mutateAsync({
        id: draft.id,
        projectId: listProjectId,
        name: draft.name.trim(),
        cronExpression: draft.cronExpression.trim(),
        actionKind: draft.actionKind,
        actionPayload: draft.actionPayload.trim() || null,
        enabled: draft.enabled,
      })
      .then(() => resetDraft());
  };

  return (
    <div className="space-y-4" data-testid="automations-scheduled-routines">
      {routinesQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : (
        <ul className="space-y-2">
          {routines.length === 0 ? (
            <li className="text-sm text-text-muted">{t("automations.routines.empty")}</li>
          ) : (
            routines.map((routine) => (
              <li
                key={routine.id}
                className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
                data-testid={`automations-scheduled-routine-${routine.id}`}
              >
                <div className="flex min-w-0 flex-wrap items-center gap-2">
                  <span className="font-medium">{routine.name}</span>
                  <Badge variant="outline" className="font-mono text-xs">
                    {routine.cronExpression}
                  </Badge>
                  <Badge variant="secondary">
                    {t(`automations.actionKind.${routine.actionKind}`)}
                  </Badge>
                </div>
                <div className="flex gap-2">
                  <Button
                    type="button"
                    size="sm"
                    variant="secondary"
                    disabled={runNow.isPending}
                    data-testid={`automations-routine-run-${routine.id}`}
                    onClick={() => void runNow.mutateAsync(routine.id)}
                  >
                    {t("automations.routines.runNow")}
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    data-testid={`automations-routine-edit-${routine.id}`}
                    onClick={() => loadRoutine(routine.id)}
                  >
                    {t("automations.edit")}
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="ghost"
                    className="text-destructive"
                    data-testid={`automations-routine-delete-${routine.id}`}
                    onClick={() => void remove.mutateAsync(routine.id)}
                  >
                    {t("automations.delete")}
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
            {editingId ? t("automations.routines.formEdit") : t("automations.routines.formNew")}
          </h3>
          <div className="grid gap-3 md:grid-cols-2">
            <FormField label={t("automations.routines.name")}>
              <Input
                value={draft.name}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                data-testid="automations-routine-name"
              />
            </FormField>
            <FormField label={t("automations.routines.cron")}>
              <Input
                value={draft.cronExpression}
                onChange={(e) => setDraft({ ...draft, cronExpression: e.target.value })}
                className="font-mono text-xs"
                data-testid="automations-routine-cron"
              />
            </FormField>
            <FormField label={t("automations.routines.actionKind")}>
              <EntityPicker
                mode="single"
                items={actionItems}
                value={draft.actionKind}
                onValueChange={(id) => {
                  if (id && AUTOMATION_ACTION_KINDS.includes(id as AutomationActionKind)) {
                    setDraft({ ...draft, actionKind: id as AutomationActionKind });
                  }
                }}
                placeholder={t("automations.routines.actionKindPlaceholder")}
                searchPlaceholder={t("automations.routines.actionKindSearch")}
                emptyLabel={t("automations.routines.actionKindEmpty")}
                data-testid="automations-routine-action-picker"
              />
            </FormField>
            <FormField label={t("automations.routines.payload")} className="md:col-span-2">
              <Input
                value={draft.actionPayload}
                onChange={(e) => setDraft({ ...draft, actionPayload: e.target.value })}
                className="font-mono text-xs"
                data-testid="automations-routine-payload"
              />
            </FormField>
            <div className="flex items-center gap-2 text-sm">
              <Checkbox
                id="automations-routine-enabled"
                checked={draft.enabled}
                onCheckedChange={(checked) => setDraft({ ...draft, enabled: checked === true })}
                data-testid="automations-routine-enabled"
              />
              <Label htmlFor="automations-routine-enabled">{t("automations.enabled")}</Label>
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              type="button"
              size="sm"
              disabled={upsert.isPending || !draft.name.trim() || !draft.cronExpression.trim()}
              data-testid="automations-routine-save"
              onClick={onSave}
            >
              {t("automations.save")}
            </Button>
            {editingId ? (
              <Button type="button" size="sm" variant="ghost" onClick={resetDraft}>
                {t("automations.cancel")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}
    </div>
  );
}

function AutomationRunsPanel({
  listProjectId,
  canManage,
}: {
  listProjectId: string | null;
  canManage: boolean;
}) {
  const { t } = useTranslation();
  const runsQuery = useAutomationRuns({
    projectId: listProjectId,
    limit: 50,
    enabled: canManage,
  });
  const runs = runsQuery.data ?? [];

  return (
    <div className="space-y-2" data-testid="automations-runs">
      {runsQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : runs.length === 0 ? (
        <p className="text-sm text-text-muted">{t("automations.runs.empty")}</p>
      ) : (
        <ul className="space-y-2">
          {runs.map((run) => (
            <li
              key={run.id}
              className="rounded-md border border-border-hairline px-3 py-2 text-sm"
              data-testid={`automations-run-${run.id}`}
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="font-medium">{run.sourceName}</span>
                <Badge
                  variant={
                    run.status === "succeeded"
                      ? "secondary"
                      : run.status === "failed"
                        ? "destructive"
                        : "outline"
                  }
                >
                  {t(`automations.runStatus.${run.status}`)}
                </Badge>
              </div>
              <p className="mt-1 text-xs text-text-secondary">
                {activityTextLabel(run.summary, t)}
              </p>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function FormField({
  label,
  children,
  className,
}: {
  label: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <div className={className ?? "space-y-2"}>
      <Label>{label}</Label>
      {children}
    </div>
  );
}
