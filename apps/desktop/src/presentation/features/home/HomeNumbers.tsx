import { Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useWorkOverview } from "@/application/useCases/overview/useWorkOverview";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { costByWeek, deliveriesByWeek, type WeekByWeek } from "@/domain/overview/workOverview";
import { sumOf } from "@/domain/usage/usageReport";
import { HomeFrame } from "@/presentation/features/home/HomeZone";
import { Spark } from "@/presentation/features/home/Spark";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useUiStore } from "@/stores/uiStore";

const PART =
  "flex min-w-0 items-center gap-3 border-border-hairline px-4.5 py-3.5 not-first:border-t sm:nth-2:border-t-0 sm:even:border-l xl:not-first:border-t-0 xl:not-first:border-l";

type NumberProps = { label: string; value: string | null; text: string; aside?: ReactNode };

function Value({ label, value, text, aside }: NumberProps) {
  return (
    <>
      <span className="min-w-0 flex-1">
        <span className="block truncate text-xs text-text-secondary">{label}</span>
        <span className="block text-2xl font-bold tracking-tight whitespace-nowrap tabular-nums">
          {value ?? "—"}
        </span>
        <span className="block truncate text-xs text-text-muted">{value === null ? "" : text}</span>
      </span>
      {aside}
    </>
  );
}

/** Four numbers of every project. */
export function HomeNumbers() {
  const { t } = useTranslation();
  const formats = useFormats();
  const work = useWorkOverview().data;
  // The same report has the week before.
  const usage = useUsageReport({ period: "30d", projectId: null }).data;
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);

  const delivered = work ? deliveriesByWeek(work.deliveredAtUnixMs, Date.now()) : null;
  const cost = usage ? costByWeek(usage.buckets) : null;
  const learned = work?.proposals.reduce((sum, own) => sum + own.count, 0) ?? null;
  const [first] = work?.proposals ?? [];

  const deliveredText = ({ now, before }: WeekByWeek) =>
    now === before
      ? t("home.delivered.same")
      : t(now > before ? "home.delivered.more" : "home.delivered.less", {
          count: Math.abs(now - before),
        });
  const costText = ({ now, before }: WeekByWeek) => {
    if (before <= 0) {
      return t("home.spend.first");
    }
    const change = now / before - 1;
    const percent = formats.percent(Math.abs(change));
    return t(change > 0 ? "home.spend.more" : "home.spend.less", { percent });
  };

  return (
    <HomeFrame className="grid sm:grid-cols-2 xl:grid-cols-4" data-testid="home-numbers">
      <div className={PART}>
        <Value
          label={t("home.delivered.label")}
          value={delivered && t("home.delivered.value", { count: delivered.now })}
          text={delivered ? deliveredText(delivered) : ""}
        />
      </div>
      <div className={PART}>
        <Value
          label={t("home.runs.label")}
          value={work ? formats.number(work.completedToday + work.failedToday) : null}
          text={t("home.runs.text", { well: work?.completedToday, failed: work?.failedToday })}
        />
      </div>
      <Link to="/usage" className={`${PART} hover:bg-surface-interactive/40`}>
        <Value
          label={t("home.spend.label")}
          value={cost && formats.usd(cost.now)}
          text={cost ? costText(cost) : ""}
          aside={
            <Spark
              values={usage?.buckets.slice(-7).map((day) => sumOf(day.providers).costUsd) ?? []}
            />
          }
        />
      </Link>
      <Link
        to="/knowledge"
        className={`${PART} hover:bg-surface-interactive/40`}
        onClick={() => first && setActiveProjectId(first.projectId)}
      >
        <Value
          label={t("home.learned.label")}
          value={learned === null ? null : t("home.learned.value", { count: learned })}
          text={t(learned ? "home.learned.text" : "home.learned.none")}
        />
      </Link>
    </HomeFrame>
  );
}
