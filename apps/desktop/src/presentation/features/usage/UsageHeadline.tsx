import { TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import {
  lateAccounts,
  tokensOf,
  type UsageGap,
  type UsageMetric,
  type UsageReport,
} from "@/domain/usage/usageReport";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** The number of the period, and what is missing from it: nothing unknown is a zero. */
export function UsageHeadline({ report, metric }: { report: UsageReport; metric: UsageMetric }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const { total, gaps, history, pricesTakenOn } = report;
  const say = (gap: UsageGap) => {
    if (gap.kind === "silent_runs") {
      return t("usage.gaps.silentRuns", { count: gap.runs, name: cliName(gap.provider) });
    }
    const tokens = formats.compact(gap.tokens);
    return gap.model
      ? t("usage.gaps.unknownPrice", { model: gap.model, tokens })
      : t("usage.gaps.unknownModel", { tokens });
  };
  const missing = [
    ...lateAccounts(history).map(({ provider, readAtUnixMs }) =>
      readAtUnixMs === null
        ? t("usage.gaps.accountNever", { name: cliName(provider) })
        : t("usage.gaps.account", {
            name: cliName(provider),
            when: formats.dateTime(readAtUnixMs),
          }),
    ),
    ...gaps.map(say),
  ];
  return (
    <div data-testid="usage-headline">
      <p className="text-4xl font-bold tracking-tight tabular-nums">
        {metric === "cost" ? formats.usd(total.costUsd) : formats.compact(tokensOf(total))}
      </p>
      <p className="mt-1 text-[13px] text-text-muted">
        {metric === "cost"
          ? t("usage.headline.cost", { day: formats.isoDay(pricesTakenOn) })
          : t("usage.headline.tokens")}
      </p>
      {missing.length > 0 ? (
        <Popover>
          <PopoverTrigger
            className="mt-1.5 flex items-center gap-1.5 rounded-sm text-[13px] text-status-amber underline-offset-4 hover:underline"
            data-testid="usage-partial"
          >
            <TriangleAlert className="size-3.5" aria-hidden />
            {t("usage.partial", { count: missing.length })}
          </PopoverTrigger>
          <PopoverContent align="start" className="w-80" data-testid="usage-gaps">
            <ul className="list-disc space-y-1.5 pl-4 text-[13px]">
              {missing.map((own) => (
                <li key={own}>{own}</li>
              ))}
            </ul>
          </PopoverContent>
        </Popover>
      ) : null}
    </div>
  );
}
