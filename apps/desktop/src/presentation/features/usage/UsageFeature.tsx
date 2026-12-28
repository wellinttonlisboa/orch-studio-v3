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
import { Segmented } from "@/presentation/components/ui/segmented";
import { CliHistoryNotice } from "@/presentation/features/usage/CliHistoryNotice";
import { NoUsage } from "@/presentation/features/usage/NoUsage";
import { PlanLimitsSection } from "@/presentation/features/usage/PlanLimitsSection";
import { UsageAgentFilter } from "@/presentation/features/usage/UsageAgentFilter";
import { UsageOverview } from "@/presentation/features/usage/UsageOverview";
import { UsageRefresh } from "@/presentation/features/usage/UsageRefresh";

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
    ...(data?.providers ?? []).map((own) => own.id),
    ...(history?.accounts ?? []).map((own) => own.provider),
    ...(plans.limits.data ?? []).map((own) => own.provider),
  ];
  const showsLimits = view === "limits";
  const failed = (plans.limits.data ?? []).filter((own) => own.state === "failed");
  const silentPlans = failed.filter(isPicked).map((own) => own.provider);
  const late = report ? lateAccounts(report.history) : [];
  // An account that does not answer is said where the numbers would be.
  const hasSomething = report && (hasUsage(report) || late.length > 0);

  return (
    <div className="h-full overflow-y-auto" data-testid="usage" data-workbench>
      <div className="mx-auto max-w-[90rem] space-y-6 p-6">
        <header className="space-y-3.5">
          <h1 className="text-xl font-semibold tracking-tight">{t("usage.title")}</h1>
          <div className="flex flex-wrap items-center gap-2.5">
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
            <UsageAgentFilter
              known={known}
              usage={data?.providers ?? []}
              picked={picked}
              onPick={setPicked}
            />
            <div className="ml-auto flex flex-wrap items-center gap-2.5">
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
              {showsLimits ? (
                <UsageRefresh
                  label={t("usage.limits.refresh")}
                  busy={plans.asking || plans.limits.isFetching}
                  sessions={null}
                  readAtUnixMs={plans.limits.data?.[0]?.checkedAtUnixMs ?? null}
                  silent={silentPlans}
                  onRefresh={() => plans.askAgain()}
                />
              ) : (
                <UsageRefresh
                  label={t("usage.refresh")}
                  busy={readAgain.isPending || Boolean(history?.reading)}
                  sessions={history?.reading ? history.sessions : null}
                  readAtUnixMs={history?.readAtUnixMs ?? null}
                  silent={late.map((own) => own.provider)}
                  onRefresh={() => readAgain.mutate()}
                />
              )}
            </div>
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
