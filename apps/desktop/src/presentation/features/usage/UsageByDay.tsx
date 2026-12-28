import { useTranslation } from "react-i18next";
import {
  measureOf,
  sumOf,
  tokensOf,
  type UsageBucket,
  type UsageMetric,
  type UsagePeriod,
} from "@/domain/usage/usageReport";
import { NUMBERS, Table, TableCell, TableHead } from "@/presentation/components/ui/table";
import { byCli } from "@/presentation/features/usage/cliColor";
import { UsageRowsEnd } from "@/presentation/features/usage/UsageRowsEnd";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useMoreOnScroll } from "@/presentation/hooks/useMoreOnScroll";

type UsageByDayProps = { buckets: UsageBucket[]; period: UsagePeriod; metric: UsageMetric };

/** Each day or hour with something in it, the last one first, with a column for each agent. */
export function UsageByDay({ buckets, period, metric }: UsageByDayProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const hourly = period === "24h";
  const write = metric === "cost" ? formats.usd : formats.compact;
  const clis = [...new Set(buckets.flatMap((own) => own.providers.map(({ id }) => id)))];
  clis.sort(byCli);
  const seen = buckets.filter((own) => tokensOf(sumOf(own.providers)) > 0).toReversed();
  const more = useMoreOnScroll(seen.length);
  return (
    <>
      <Table>
        <thead>
          <tr>
            <TableHead className="w-full">{t(hourly ? "usage.by.hour" : "usage.by.day")}</TableHead>
            {clis.map((slug) => (
              <TableHead key={slug} className={NUMBERS}>
                {cliName(slug)}
              </TableHead>
            ))}
            <TableHead className={NUMBERS}>{t("usage.column.total")}</TableHead>
          </tr>
        </thead>
        <tbody>
          {seen.slice(0, more.shown).map(({ startsAtUnixMs, providers }) => (
            <tr key={startsAtUnixMs}>
              <TableCell>{(hourly ? formats.time : formats.day)(startsAtUnixMs)}</TableCell>
              {clis.map((slug) => {
                const own = providers.find(({ id }) => id === slug);
                return (
                  <TableCell key={slug} className={`${NUMBERS} text-text-secondary`}>
                    {own ? write(measureOf(own.amount, metric)) : "—"}
                  </TableCell>
                );
              })}
              <TableCell className={`${NUMBERS} font-semibold`}>
                {write(measureOf(sumOf(providers), metric))}
              </TableCell>
            </tr>
          ))}
        </tbody>
      </Table>
      <UsageRowsEnd {...more} total={seen.length} />
    </>
  );
}
