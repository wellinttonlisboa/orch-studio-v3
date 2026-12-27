import { CheckIcon } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import { useSchedulePreview } from "@/application/useCases/automations/useSchedulePreview";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useScheduleLabel } from "@/presentation/hooks/useScheduleLabel";
import { useSettled } from "@/presentation/hooks/useSettled";

type RoutineScheduleFieldProps = { value: string; onChange: (value: string) => void };

/** The schedule of a routine, with what it means while it is written. */
export function RoutineScheduleField({ value, onChange }: RoutineScheduleFieldProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const id = useId();
  const settled = useSettled(value.trim());
  const preview = useSchedulePreview(settled);
  const label = useScheduleLabel()(settled);
  const times = preview.data?.map((time) => formats.dateTime(time)).join(" · ");
  return (
    <div className="space-y-2 md:col-span-2">
      <Label htmlFor={id}>{t("automations.routines.cron")}</Label>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <Input
          id={id}
          className="w-64 font-mono text-xs"
          aria-describedby={`${id}-means ${id}-hint`}
          aria-invalid={preview.isError}
          spellCheck={false}
          value={value}
          data-testid="automations-routine-cron"
          onChange={(event) => onChange(event.target.value)}
        />
        <p id={`${id}-means`} role="status" className="text-[13px] text-text-secondary">
          {preview.isError ? (
            <span className="text-destructive">
              <RequestErrorText error={preview.error} />
            </span>
          ) : null}
          {preview.data ? (
            <>
              <CheckIcon className="mr-1.5 inline size-3.5 text-status-emerald" aria-hidden />
              {label ? `${label} · ` : null}
              {times
                ? t("automations.routines.nextTimes", { times })
                : t("automations.routines.never")}
            </>
          ) : null}
        </p>
      </div>
      <p id={`${id}-hint`} className="text-xs text-text-muted">
        {t("automations.routines.cronHint")}
      </p>
    </div>
  );
}
