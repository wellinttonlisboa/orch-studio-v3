import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type { UsageMetric } from "@/domain/usage/usageReport";
import { Button } from "@/presentation/components/ui/button";
import { NUMBERS, Table, TableCell, TableHead } from "@/presentation/components/ui/table";
import { useFormats } from "@/presentation/hooks/useFormats";

const FIRST = 10;
const WIDE = `${NUMBERS} not-first:pl-9`;

export type UsageRow = {
  id: string;
  name: ReactNode;
  costUsd: number;
  /** None when only the cost is known. */
  tokens: number | null;
  /** Of the bar. */
  color?: string;
  /** Cost of what was not made by this app. */
  outsideUsd?: number;
};

type UsageRowsProps = {
  title: string;
  rows: UsageRow[];
  metric: UsageMetric;
  /** Of the metric, everything of the period. */
  whole: number;
  /** Said when there is none. */
  none: string;
  withOutside?: boolean;
};

/** Compares things by what they consumed, the largest first. */
export function UsageRows({ title, rows, metric, whole, none, withOutside }: UsageRowsProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const [all, setAll] = useState(false);
  const amountOf = (own: UsageRow) => (metric === "cost" ? own.costUsd : (own.tokens ?? 0));
  const largest = Math.max(...rows.map(amountOf), Number.MIN_VALUE);
  const sorted = rows.toSorted((left, right) => amountOf(right) - amountOf(left));
  const shareOf = (own: UsageRow) =>
    metric === "tokens" && own.tokens === null
      ? "—"
      : formats.percent(whole > 0 ? amountOf(own) / whole : 0);
  if (rows.length === 0) {
    return <p className="py-3 text-[13px] text-text-secondary">{none}</p>;
  }
  return (
    <>
      <Table>
        <thead>
          <tr>
            <TableHead>{title}</TableHead>
            <TableHead className={WIDE}>{t("usage.column.cost")}</TableHead>
            {withOutside ? (
              <TableHead className={WIDE}>{t("usage.column.outside")}</TableHead>
            ) : null}
            <TableHead className={WIDE}>{t("usage.column.share")}</TableHead>
            <TableHead className={WIDE}>{t("usage.metric.tokens")}</TableHead>
          </tr>
        </thead>
        <tbody>
          {sorted.slice(0, all ? undefined : FIRST).map((own) => (
            <tr key={own.id}>
              <TableCell className="w-full">
                {own.name}
                <span className="mt-1.5 block h-[3px] max-w-60" aria-hidden>
                  <span
                    className="block h-full rounded-full"
                    style={{
                      width: `${(amountOf(own) / largest) * 100}%`,
                      background: own.color ?? "var(--accent-brand)",
                    }}
                  />
                </span>
              </TableCell>
              <TableCell className={WIDE}>{formats.usd(own.costUsd)}</TableCell>
              {withOutside ? (
                <TableCell className={WIDE}>{formats.usd(own.outsideUsd ?? 0)}</TableCell>
              ) : null}
              <TableCell className={WIDE}>{shareOf(own)}</TableCell>
              <TableCell className={WIDE}>
                {own.tokens === null ? "—" : formats.compact(own.tokens)}
              </TableCell>
            </tr>
          ))}
        </tbody>
      </Table>
      {rows.length > FIRST ? (
        <Button size="xs" variant="ghost" onClick={() => setAll((own) => !own)}>
          {t(all ? "usage.less" : "usage.all")}
        </Button>
      ) : null}
    </>
  );
}
