import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { type LimitWindow, needsAttention, paceOf } from "@/domain/usage/planLimits";
import { Meter } from "@/presentation/components/ui/meter";
import { useFormats } from "@/presentation/hooks/useFormats";

/** One limit: how much was used, where that should be by now, and when it is whole again. */
export function LimitMeter({ window }: { window: LimitWindow }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const now = Date.now();
  const pace = paceOf(window, now);
  const name = t(`usage.window.${window.kind}`, {
    model: window.model,
    hours: Math.round((window.lengthMinutes ?? 0) / 60),
  });
  const back =
    window.resetsAtUnixMs === null
      ? null
      : t("usage.limits.back", { when: formats.soon(window.resetsAtUnixMs) });
  const ends = pace?.endsAtUnixMs;
  return (
    <div className="space-y-1.5 text-[13px]" data-testid={`limit-${window.kind}`}>
      <div className="flex justify-between gap-3">
        <span className="text-text-secondary">{name}</span>
        <span className="font-semibold tabular-nums">
          {t("usage.limits.used", { percent: formats.percent(window.usedPercent / 100) })}
        </span>
      </div>
      <Meter
        label={name}
        percent={window.usedPercent}
        mark={pace?.expectedPercent}
        tone={needsAttention(window, now) ? "attention" : "normal"}
      />
      {ends ? (
        <p className="flex items-start gap-1.5 text-xs text-status-amber">
          <Clock className="mt-0.5 size-3 shrink-0" aria-hidden />
          <span>
            {t("usage.limits.fast", { when: formats.soon(ends) })} {back}
          </span>
        </p>
      ) : (
        <p className="text-xs text-text-muted">{back}</p>
      )}
    </div>
  );
}
