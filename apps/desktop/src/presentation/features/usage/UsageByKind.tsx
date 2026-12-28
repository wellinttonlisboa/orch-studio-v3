import { useTranslation } from "react-i18next";
import type { UsageKind, UsageKindName, UsageMetric } from "@/domain/usage/usageReport";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Shades of one color: the other ones are of the agents. */
const SHADES: Record<UsageKindName, string> = {
  input: "color-mix(in oklab, var(--accent-brand) 100%, transparent)",
  cached: "color-mix(in oklab, var(--accent-brand) 38%, transparent)",
  written: "color-mix(in oklab, var(--accent-brand) 65%, transparent)",
  output: "var(--accent-brand-bright)",
  untold: "var(--border-subtle)",
};

/** What the tokens were for, as parts of the whole. */
export function UsageByKind({ kinds, metric }: { kinds: UsageKind[]; metric: UsageMetric }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const amountOf = (own: UsageKind) => (metric === "cost" ? own.costUsd : own.tokens);
  const write = metric === "cost" ? formats.usd : formats.compact;
  const seen = kinds.filter((own) => amountOf(own) > 0);
  if (seen.length === 0) {
    return null;
  }
  return (
    <section className="space-y-2.5" data-testid="usage-by-kind">
      <h2 className="text-sm font-semibold">{t(`usage.kinds.${metric}`)}</h2>
      <div className="flex h-2 gap-0.5 overflow-hidden rounded-full" aria-hidden>
        {seen.map((own) => (
          <span
            key={own.kind}
            className="min-w-1"
            style={{ flex: `${amountOf(own)} 1 0`, background: SHADES[own.kind] }}
          />
        ))}
      </div>
      <ul className="flex flex-wrap gap-x-5 gap-y-1 text-[13px]">
        {seen.map((own) => (
          <li key={own.kind} className="flex items-center gap-1.5 text-text-secondary">
            <span
              className="size-2.5 rounded-[3px]"
              style={{ background: SHADES[own.kind] }}
              aria-hidden
            />
            {t(`usage.kind.${own.kind}`)}
            <span className="text-text-primary tabular-nums">{write(amountOf(own))}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
