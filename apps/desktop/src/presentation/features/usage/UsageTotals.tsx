import { useTranslation } from "react-i18next";
import { cachedShare, tokensOf, type UsageReport } from "@/domain/usage/usageReport";
import { Badge } from "@/presentation/components/ui/badge";
import { UsageCard } from "@/presentation/features/usage/UsageCard";
import { useFormats } from "@/presentation/hooks/useFormats";

function Total({ name, value, hint }: { name: string; value: string; hint: string }) {
  return (
    <div>
      <dt className="text-[13px] text-text-secondary">{name}</dt>
      <dd className="text-2xl font-bold tracking-tight">{value}</dd>
      <dd className="text-xs text-text-secondary">{hint}</dd>
    </div>
  );
}

/** Everything of the period together. */
export function UsageTotals({ report }: { report: UsageReport }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { total, gaps } = report;
  return (
    <UsageCard
      title={t("usage.totals.title")}
      aside={gaps.length > 0 ? <Badge variant="warning">{t("usage.totals.partial")}</Badge> : null}
      data-testid="usage-totals"
    >
      <dl className="flex flex-col gap-4">
        <Total
          name={t("usage.totals.cost")}
          value={formats.usd(total.costUsd)}
          hint={t("usage.totals.costHint")}
        />
        <Total
          name={t("usage.totals.tokens")}
          value={formats.compact(tokensOf(total))}
          hint={t("usage.totals.tokensHint", { share: formats.percent(cachedShare(total)) })}
        />
        <Total
          name={t("usage.totals.saved")}
          value={formats.usd(total.savedUsd)}
          hint={t("usage.totals.savedHint")}
        />
      </dl>
    </UsageCard>
  );
}
