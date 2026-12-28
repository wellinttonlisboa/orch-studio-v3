import { useTranslation } from "react-i18next";
import { tokensOf, type UsageAmount } from "@/domain/usage/usageReport";
import { useFormats } from "@/presentation/hooks/useFormats";

/** The tokens of the period, and what the cache spared. */
export function UsageFigures({ total }: { total: UsageAmount }) {
  const { t } = useTranslation();
  const { compact, usd } = useFormats();
  const figures = [
    ["tokens", compact(tokensOf(total))],
    ["cached", compact(total.cachedTokens)],
    ["input", compact(total.inputTokens)],
    ["output", compact(total.outputTokens)],
    ["saved", usd(total.savedUsd)],
  ] as const;
  return (
    <dl
      className="grid grid-cols-2 gap-x-6 gap-y-3 border-y border-border-hairline py-3.5 sm:grid-cols-5"
      data-testid="usage-figures"
    >
      {figures.map(([name, value]) => (
        <div key={name}>
          <dt className="text-xs text-text-muted">{t(`usage.figure.${name}`)}</dt>
          <dd className="text-[17px] font-semibold tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
