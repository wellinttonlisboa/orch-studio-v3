import { Link } from "@tanstack/react-router";
import { ChartColumn } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useHasProject } from "@/application/useCases/useHasProject";
import { isNearTheEnd, needsAttention, weekOf } from "@/domain/usage/planLimits";
import { Button } from "@/presentation/components/ui/button";
import { Meter } from "@/presentation/components/ui/meter";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What was spent lately. Only asked for while it is seen. */
function RecentSpend() {
  const { t } = useTranslation();
  const formats = useFormats();
  const { activeProject, activeProjectId } = useActiveProject();
  const report = useUsageReport({ period: "7d", projectId: activeProjectId }).data;
  return (
    <p className="flex justify-between gap-3 border-t border-border-hairline pt-3 text-[13px]">
      <span className="min-w-0 truncate text-text-secondary">
        {t("usage.popover.recent", { name: activeProject?.displayName ?? t("scope.global") })}
      </span>
      <span className="font-semibold tabular-nums">
        {report ? formats.usd(report.total.costUsd) : "—"}
      </span>
    </p>
  );
}

/** The plans at a glance. The button warns when the week of one is ending. */
export function UsagePopover() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const [open, setOpen] = useState(false);
  const [hint, setHint] = useState(false);
  const { limits } = usePlanLimits(open);
  const hasProject = useHasProject();
  const plans = (limits.data ?? []).flatMap((own) => {
    const week = weekOf(own);
    return week ? [{ provider: own.provider, week }] : [];
  });
  const ending = plans.filter(({ week }) => isNearTheEnd(week));
  const near = ending.length > 0;
  const checkedAt = limits.data?.[0]?.checkedAtUnixMs;
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <Tooltip open={hint && !open} onOpenChange={setHint}>
        <TooltipTrigger asChild>
          <PopoverTrigger asChild>
            <Button
              size="icon-sm"
              variant="ghost"
              className="relative"
              aria-label={t(near ? "usage.popover.near" : "usage.title")}
              data-testid="usage-popover"
            >
              <ChartColumn aria-hidden />
              {near ? (
                <span
                  className="absolute top-1 right-1 size-2 rounded-full bg-status-amber"
                  data-testid="usage-popover-near"
                />
              ) : null}
            </Button>
          </PopoverTrigger>
        </TooltipTrigger>
        <TooltipContent side="bottom" sideOffset={6}>
          <p>{t("usage.title")}</p>
          {ending.map(({ provider, week }) => (
            <p key={provider}>
              {t("usage.popover.used", {
                name: cliName(provider),
                percent: formats.percent(week.usedPercent / 100),
              })}
            </p>
          ))}
        </TooltipContent>
      </Tooltip>
      <PopoverContent align="end" className="w-80 space-y-3" data-testid="usage-popover-content">
        <header className="flex items-baseline justify-between gap-3">
          <h2 className="text-sm font-semibold">{t("usage.title")}</h2>
          <span className="text-xs text-text-muted">
            {checkedAt ? formats.ago(checkedAt) : null}
          </span>
        </header>
        {plans.length > 0 ? (
          <div className="space-y-2.5">
            <p className="text-xs text-text-muted">{t("usage.popover.weeks")}</p>
            {plans.map(({ provider, week }) => (
              <div key={provider} className="flex items-center gap-3 text-[13px]">
                <span className="w-24 truncate font-semibold">{cliName(provider)}</span>
                <Meter
                  className="h-1.5 flex-1"
                  label={cliName(provider)}
                  percent={week.usedPercent}
                  tone={needsAttention(week, Date.now()) ? "attention" : "normal"}
                />
                <span className="w-10 text-right text-text-secondary tabular-nums">
                  {formats.percent(week.usedPercent / 100)}
                </span>
              </div>
            ))}
          </div>
        ) : (
          <p className="text-[13px] text-text-secondary" role="status">
            {t(limits.isPending ? "usage.limits.asking" : "usage.popover.noWeeks")}
          </p>
        )}
        <RecentSpend />
        {hasProject ? (
          <Button asChild size="sm" variant="outline" className="w-full">
            <Link to="/usage" onClick={() => setOpen(false)}>
              {t("usage.popover.open")}
            </Link>
          </Button>
        ) : null}
      </PopoverContent>
    </Popover>
  );
}
