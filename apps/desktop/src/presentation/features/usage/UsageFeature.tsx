import { RotateCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useReadUsageAgain } from "@/application/useCases/usage/useReadUsageAgain";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import {
  hasUsage,
  lateAccounts,
  USAGE_PERIODS,
  type UsagePeriod,
  type UsageView,
} from "@/domain/usage/usageReport";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Spinner } from "@/presentation/components/ui/spinner";
import { CliHistoryNotice } from "@/presentation/features/usage/CliHistoryNotice";
import { NoUsage } from "@/presentation/features/usage/NoUsage";
import { PlanLimitsSection } from "@/presentation/features/usage/PlanLimitsSection";
import { UsageAgentFilter } from "@/presentation/features/usage/UsageAgentFilter";
import { UsageOverview } from "@/presentation/features/usage/UsageOverview";
import { cn } from "@/presentation/lib/cn";

const VIEWS: readonly UsageView[] = ["cost", "tokens", "limits"];

/** What the agents consumed, and what is left of the plans. */
export function UsageFeature() {
  const { t } = useTranslation();
  const { projectsQuery, activeProject, setActiveProjectId } = useActiveProject();
  const [all, setAll] = useState(false);
  const [period, setPeriod] = useState<UsagePeriod>("30d");
  const [view, setView] = useState<UsageView>("cost");
  const projectId = (all ? null : activeProject?.id) ?? null;
  const [picked, setPicked] = useState<string[]>([]);
  const input = { period, projectId, providers: picked };
  // Until the projects come, it is not known which one is open.
  const { data, error } = useUsageReport(input, !projectsQuery.isPending);
  const readAgain = useReadUsageAgain(input);
  const plans = usePlanLimits(view === "limits");
  const isPicked = ({ provider }: { provider: string }) =>
    picked.length === 0 || picked.includes(provider);
  const history = data?.history;
  const report = data && {
    ...data,
    history: { ...data.history, accounts: data.history.accounts.filter(isPicked) },
  };
  const known = [
    ...(data?.providers ?? []),
    ...(history?.accounts ?? []).map((own) => own.provider),
    ...(plans.limits.data ?? []).map((own) => own.provider),
  ];
  const showsLimits = view === "limits";
  const busy = showsLimits
    ? plans.asking || plans.limits.isFetching
    : readAgain.isPending || Boolean(history?.reading);
  // An account that does not answer is said where the numbers would be.
  const hasSomething = report && (hasUsage(report) || lateAccounts(report.history).length > 0);

  return (
    <div className="h-full overflow-y-auto" data-testid="usage" data-workbench>
      <div className="mx-auto max-w-[90rem] space-y-6 p-6">
        <header className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold tracking-tight">{t("usage.title")}</h1>
          {activeProject && !showsLimits ? (
            <Segmented
              label={t("usage.scope.label")}
              options={[
                { value: "project", label: activeProject.displayName },
                { value: "all", label: t("usage.scope.all") },
              ]}
              value={all ? "all" : "project"}
              onChange={(own) => setAll(own === "all")}
              data-testid="usage-scope"
            />
          ) : null}
          <UsageAgentFilter known={known} picked={picked} onPick={setPicked} />
          {history?.reading && !showsLimits ? (
            <p
              className="flex items-center gap-1.5 text-[13px] text-text-muted"
              role="status"
              data-testid="usage-reading"
            >
              <Spinner className="size-3.5" />
              {t("usage.history.reading", { count: history.sessions })}
            </p>
          ) : null}
          <div className="ml-auto flex flex-wrap items-center gap-3">
            {showsLimits ? null : (
              <Segmented
                label={t("usage.period.label")}
                options={USAGE_PERIODS.map((value) => ({
                  value,
                  label: t(`usage.period.${value}`),
                }))}
                value={period}
                onChange={setPeriod}
                data-testid="usage-period"
              />
            )}
            <Segmented
              label={t("usage.view.label")}
              options={VIEWS.map((value) => ({ value, label: t(`usage.view.${value}`) }))}
              value={view}
              onChange={setView}
              data-testid="usage-view"
            />
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label={t(showsLimits ? "usage.limits.refresh" : "usage.refresh")}
              disabled={busy}
              onClick={() => (showsLimits ? plans.askAgain() : readAgain.mutate())}
              data-testid="usage-refresh"
            >
              <RotateCw className={cn(busy && "animate-spin")} aria-hidden />
            </Button>
          </div>
        </header>
        {showsLimits ? (
          <PlanLimitsSection {...plans} isPicked={isPicked} />
        ) : (
          <>
            {history?.permission === "not_asked" ? <CliHistoryNotice /> : null}
            {error ? <RequestErrorText error={error} /> : null}
            {report && !hasSomething ? <NoUsage /> : null}
            {report && hasSomething ? (
              <UsageOverview
                report={report}
                period={period}
                metric={view}
                projectId={projectId}
                onOpenProject={(id) => {
                  setActiveProjectId(id);
                  setAll(false);
                }}
              />
            ) : null}
          </>
        )}
      </div>
    </div>
  );
}
