import { Clock3 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAutomationRuns } from "@/application/useCases/automations/useAutomationRuns";
import { useDeleteScheduledRoutine } from "@/application/useCases/automations/useDeleteScheduledRoutine";
import { useRunScheduledRoutine } from "@/application/useCases/automations/useRunScheduledRoutine";
import { useScheduledRoutines } from "@/application/useCases/automations/useScheduledRoutines";
import { useUpsertScheduledRoutine } from "@/application/useCases/automations/useUpsertScheduledRoutine";
import { useProjects } from "@/application/useCases/useProjects";
import {
  AUTOMATION_ACTION_KINDS,
  type AutomationActionKind,
} from "@/domain/automations/automationActionKind";
import type {
  ScheduledRoutine,
  UpsertScheduledRoutineInput,
} from "@/domain/automations/scheduledRoutine";
import { EntityPicker } from "@/presentation/components/common/EntityPicker";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { Notice } from "@/presentation/components/ui/notice";
import { LabeledSlot } from "@/presentation/features/automations/LabeledSlot";
import { RoutineRow } from "@/presentation/features/automations/RoutineRow";
import { RoutineScheduleField } from "@/presentation/features/automations/RoutineScheduleField";

type ScheduledRoutinesPanelProps = {
  listProjectId: string | null;
  canManage: boolean;
  onShowRuns: () => void;
};

function newRoutine(projectId: string | null): UpsertScheduledRoutineInput {
  return {
    id: `routine-${crypto.randomUUID()}`,
    projectId,
    name: "",
    cronExpression: "0 9 * * 1-5",
    actionKind: "run_doctor",
    actionPayload: null,
    enabled: true,
  };
}

function toInput(routine: ScheduledRoutine): UpsertScheduledRoutineInput {
  const { id, projectId, name, cronExpression, actionKind, actionPayload, enabled } = routine;
  return { id, projectId, name, cronExpression, actionKind, actionPayload, enabled };
}

/** Routines, and the ones that wait for the person to say whether they may run by themselves. */
export function ScheduledRoutinesPanel({
  listProjectId,
  canManage,
  onShowRuns,
}: ScheduledRoutinesPanelProps) {
  const { t } = useTranslation();
  const routinesQuery = useScheduledRoutines(listProjectId, canManage);
  const runs = useAutomationRuns({ sourceKind: "routine", limit: 200, enabled: canManage }).data;
  const projects = useProjects().data;
  const upsert = useUpsertScheduledRoutine();
  const remove = useDeleteScheduledRoutine();
  const runNow = useRunScheduledRoutine();
  const [draft, setDraft] = useState(() => newRoutine(listProjectId));

  const routines = routinesQuery.data ?? [];
  const asking = routines.filter((routine) => routine.enabled && !routine.confirmed);
  const others = routines.filter((routine) => !asking.includes(routine));
  const editing = routines.some((routine) => routine.id === draft.id);
  const reset = () => setDraft(newRoutine(listProjectId));
  const save = () =>
    upsert.mutate(
      {
        ...draft,
        // A routine of every project stays so, whatever project is open.
        projectId: editing ? draft.projectId : listProjectId,
        name: draft.name.trim(),
        cronExpression: draft.cronExpression.trim(),
        actionPayload: draft.actionPayload?.trim() || null,
      },
      { onSuccess: reset },
    );

  return (
    <div className="space-y-4" data-testid="automations-scheduled-routines">
      <p className="text-sm text-text-secondary">{t("automations.routines.whenOpen")}</p>
      {asking.length > 0 ? (
        <Notice
          icon={Clock3}
          tone="you"
          title={t("automations.routines.askTitle", { count: asking.length })}
        >
          {t("automations.routines.askText")}
        </Notice>
      ) : null}
      {routinesQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : routines.length === 0 ? (
        <p className="text-sm text-text-muted">{t("automations.routines.empty")}</p>
      ) : (
        <ul className="rounded-lg border border-border-hairline bg-surface-elevated">
          {[...asking, ...others].map((routine) => (
            <RoutineRow
              key={routine.id}
              routine={routine}
              projectName={
                routine.projectId
                  ? (projects?.find((own) => own.id === routine.projectId)?.displayName ??
                    routine.projectId)
                  : null
              }
              // The newest run comes first.
              failed={runs?.find((run) => run.sourceId === routine.id)?.status === "failed"}
              busy={upsert.isPending || runNow.isPending}
              onTurn={(enabled) => upsert.mutate({ ...toInput(routine), enabled })}
              onRun={() => runNow.mutate(routine.id)}
              onEdit={() => setDraft(toInput(routine))}
              onDelete={() => remove.mutate(routine.id)}
              onShowRuns={onShowRuns}
            />
          ))}
        </ul>
      )}

      {canManage ? (
        <div className="space-y-3 rounded-md border border-border-hairline p-3">
          <h3 className="text-sm font-medium">
            {editing ? t("automations.routines.formEdit") : t("automations.routines.formNew")}
          </h3>
          <div className="grid gap-3 md:grid-cols-2">
            <LabeledSlot label={t("automations.routines.name")}>
              <Input
                value={draft.name}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                data-testid="automations-routine-name"
              />
            </LabeledSlot>
            <LabeledSlot label={t("automations.routines.actionKind")}>
              <EntityPicker
                mode="single"
                items={AUTOMATION_ACTION_KINDS.map((kind) => ({
                  id: kind,
                  label: t(`automations.actionKind.${kind}`),
                }))}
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
            </LabeledSlot>
            <LabeledSlot
              label={t("automations.routines.payload")}
              className="space-y-2 md:col-span-2"
            >
              <Input
                value={draft.actionPayload ?? ""}
                onChange={(e) => setDraft({ ...draft, actionPayload: e.target.value })}
                className="font-mono text-xs"
                data-testid="automations-routine-payload"
              />
            </LabeledSlot>
            <RoutineScheduleField
              value={draft.cronExpression}
              onChange={(cronExpression) => setDraft({ ...draft, cronExpression })}
            />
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
              size="sm"
              disabled={upsert.isPending || !draft.name.trim() || !draft.cronExpression.trim()}
              data-testid="automations-routine-save"
              onClick={save}
            >
              {t("automations.save")}
            </Button>
            {editing ? (
              <Button size="sm" variant="ghost" onClick={reset}>
                {t("automations.cancel")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}
    </div>
  );
}
