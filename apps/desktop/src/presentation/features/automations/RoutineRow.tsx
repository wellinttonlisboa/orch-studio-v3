import { useTranslation } from "react-i18next";
import type { ScheduledRoutine } from "@/domain/automations/scheduledRoutine";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useScheduleLabel } from "@/presentation/hooks/useScheduleLabel";

type RoutineRowProps = {
  routine: ScheduledRoutine;
  /** Null for a routine of every project. */
  projectName: string | null;
  /** Whether it failed the last time it ran. */
  failed: boolean;
  busy: boolean;
  onTurn: (on: boolean) => void;
  onRun: () => void;
  onEdit: () => void;
  onDelete: () => void;
  onShowRuns: () => void;
};

/** What a routine does, when, and what the person can do about it. */
export function RoutineRow({
  routine,
  projectName,
  failed,
  busy,
  onTurn,
  onRun,
  onEdit,
  onDelete,
  onShowRuns,
}: RoutineRowProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const label = useScheduleLabel()(routine.cronExpression);
  // Made when routines did not run by themselves.
  const asks = routine.enabled && !routine.confirmed;
  const next = asks
    ? null
    : !routine.enabled
      ? t("automations.routines.notByItself")
      : routine.nextRunAtUnixMs
        ? t("automations.routines.next", { time: formats.dateTime(routine.nextRunAtUnixMs) })
        : t("automations.routines.never");
  return (
    <li
      className="grid items-center gap-x-4 gap-y-2 border-b border-border-hairline px-3.5 py-3 text-sm last:border-b-0 lg:grid-cols-[minmax(0,1fr)_13rem_auto]"
      data-testid={`automations-scheduled-routine-${routine.id}`}
    >
      <div className="min-w-0">
        <p className="flex flex-wrap items-center gap-2">
          <span className="font-semibold">{routine.name}</span>
          {asks ? <Badge variant="warning">{t("automations.routines.asks")}</Badge> : null}
          {failed ? <Badge variant="warning">{t("automations.routines.failed")}</Badge> : null}
          {!asks ? (
            <Badge variant={routine.enabled ? "success" : "outline"}>
              {t(routine.enabled ? "automations.routines.on" : "automations.routines.off")}
            </Badge>
          ) : null}
        </p>
        <p className="text-[13px] break-words text-text-secondary">
          {t(`automations.actionKind.${routine.actionKind}`)}
          {routine.actionPayload ? (
            <>
              {": "}
              <code>{routine.actionPayload}</code>
            </>
          ) : null}
          {" · "}
          {projectName ?? t("automations.routines.everyProject")}
          {failed ? (
            <>
              {" · "}
              <button
                type="button"
                className="text-status-amber underline-offset-4 hover:underline"
                onClick={onShowRuns}
              >
                {t("automations.routines.seeFailure")}
              </button>
            </>
          ) : null}
        </p>
      </div>
      <div className="text-[13px]">
        <p>{label ?? <code>{routine.cronExpression}</code>}</p>
        <p className="text-xs text-text-muted">
          {next ?? (label ? <code>{routine.cronExpression}</code> : null)}
        </p>
      </div>
      <div className="flex flex-wrap gap-1.5 lg:justify-end">
        {asks ? (
          <>
            <Button size="sm" disabled={busy} onClick={() => onTurn(true)}>
              {t("automations.routines.letRun")}
            </Button>
            <Button size="sm" variant="outline" disabled={busy} onClick={() => onTurn(false)}>
              {t("automations.routines.turnOff")}
            </Button>
          </>
        ) : (
          <Button
            size="sm"
            variant="outline"
            disabled={busy || !routine.enabled}
            data-testid={`automations-routine-run-${routine.id}`}
            onClick={onRun}
          >
            {t("automations.routines.runNow")}
          </Button>
        )}
        <Button
          size="sm"
          variant="outline"
          data-testid={`automations-routine-edit-${routine.id}`}
          onClick={onEdit}
        >
          {t("automations.edit")}
        </Button>
        {asks ? null : (
          <Button
            size="sm"
            variant="ghost"
            className="text-destructive"
            data-testid={`automations-routine-delete-${routine.id}`}
            onClick={onDelete}
          >
            {t("automations.delete")}
          </Button>
        )}
      </div>
    </li>
  );
}
