import { useTranslation } from "react-i18next";
import type { UsageKind, UsageMetric } from "@/domain/usage/usageReport";
import { UsageKindHint } from "@/presentation/features/usage/UsageKindHint";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What the tokens were for, as parts of the whole. */
export function UsageByKind({ kinds, metric }: { kinds: UsageKind[]; metric: UsageMetric }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const amountOf = (own: UsageKind) => (metric === "cost" ? own.costUsd : own.tokens);
  const write = metric === "cost" ? formats.usd : formats.compact;
  const seen = kinds.filter((own) => amountOf(own) > 0);
  const whole = seen.reduce((sum, own) => sum + amountOf(own), 0);
  if (seen.length === 0) {
    return null;
  }
  const colorOf = (own: UsageKind) => `var(--usage-kind-${own.kind})`;
  return (
    <section className="space-y-2" data-testid="usage-by-kind">
      <h2 className="text-sm font-semibold">{t(`usage.kinds.${metric}`)}</h2>
      {/* The names below say the same: here it is only for the pointer. */}
      <div className="flex gap-0.5" aria-hidden>
        {seen.map((own) => (
          <UsageKindHint key={own.kind} own={own} share={amountOf(own) / whole}>
            <span
              className="group/kind min-w-1.5 py-1.5"
              style={{ flex: `${amountOf(own)} 1 0` }}
              data-kind={own.kind}
            >
              <span
                className="block h-2.5 rounded-[3px] transition-[filter] group-hover/kind:brightness-125"
                style={{ background: colorOf(own) }}
              />
            </span>
          </UsageKindHint>
        ))}
      </div>
      <ul className="flex flex-wrap gap-x-5 gap-y-1 text-[13px]">
        {seen.map((own) => (
          <li key={own.kind}>
            <UsageKindHint own={own} share={amountOf(own) / whole}>
              <button
                type="button"
                className="flex cursor-default items-center gap-1.5 rounded-sm text-text-secondary"
              >
                <span
                  className="size-2.5 rounded-[3px]"
                  style={{ background: colorOf(own) }}
                  aria-hidden
                />
                {t(`usage.kind.${own.kind}`)}
                <span className="text-text-primary tabular-nums">{write(amountOf(own))}</span>
              </button>
            </UsageKindHint>
          </li>
        ))}
      </ul>
    </section>
  );
}
