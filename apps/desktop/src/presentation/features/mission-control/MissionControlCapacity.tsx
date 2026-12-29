import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { CliLogo } from "@/presentation/components/CliLogo";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";

/** How full each plan is, shared across projects. */
export function MissionControlCapacity() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const detected = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const { limits } = usePlanLimits(true);
  const working = useWorkingAgents(true).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const plans = limits.data ?? [];
  if (detected.length === 0) {
    return null;
  }
  return (
    <HomeZone
      title={t("missionControl.capacity.title")}
      aside={<span className="text-xs text-text-muted">{t("missionControl.capacity.aside")}</span>}
      data-testid="mission-capacity"
    >
      <HomeFrame className="grid grid-cols-2 divide-x divide-border-hairline">
        {detected.slice(0, 2).map((agent) => {
          const plan = plans.find((own) => own.provider === agent.kind);
          const window = plan?.windows.toSorted((a, b) => b.usedPercent - a.usedPercent)[0];
          const runs = working.filter((own) => own.run.providerSlug === agent.kind).length;
          const waits = queued.filter((own) => own.providerSlug === agent.kind).length;
          const hot = (window?.usedPercent ?? 0) >= 80;
          return (
            <div key={agent.kind} className="flex items-center gap-3 px-4 py-3.5">
              <CliLogo slug={agent.kind} />
              <div className="min-w-0 flex-1 space-y-2">
                <div className="flex items-center gap-2">
                  <span className="text-[13px] font-semibold">{cliName(agent.kind)}</span>
                  {plan?.plan ? (
                    <span className="rounded-md border border-border-hairline bg-surface-canvas px-1.5 py-0.5 text-[11px] font-medium text-text-secondary">
                      {t("usage.limits.plan", {
                        plan: plan.plan.charAt(0).toUpperCase() + plan.plan.slice(1),
                      })}
                    </span>
                  ) : null}
                  <span className="ml-auto text-xs font-medium text-status-blue tabular-nums">
                    {t("missionControl.runningCount", { count: runs })}
                  </span>
                  <span className="text-xs text-text-muted">·</span>
                  <span
                    className={cn(
                      "text-xs font-medium tabular-nums",
                      waits > 0 ? "text-status-amber" : "text-text-muted",
                    )}
                  >
                    {t("missionControl.queuedCount", { count: waits })}
                  </span>
                </div>
                {window ? (
                  <div className="flex items-center gap-3 text-xs">
                    <span className="w-10 shrink-0 text-text-secondary">
                      {window.kind === "week" || window.kind === "week_of_model"
                        ? t("missionControl.capacity.week")
                        : window.kind === "month" || window.kind.startsWith("cycle")
                          ? t("missionControl.capacity.month")
                          : t(`usage.window.${window.kind}`, {
                              hours: Math.round((window.lengthMinutes ?? 0) / 60),
                              model: window.model ?? "",
                            })}
                    </span>
                    <div className="h-2 flex-1 overflow-hidden rounded-full bg-surface-interactive">
                      <div
                        className={cn(
                          "h-full rounded-full",
                          hot ? "bg-status-amber" : "bg-accent-brand",
                        )}
                        style={{ width: `${window.usedPercent}%` }}
                      />
                    </div>
                    <span
                      className={cn(
                        "w-[70px] shrink-0 text-right font-semibold tabular-nums",
                        hot ? "text-status-amber" : "text-text-primary",
                      )}
                    >
                      {t("usage.limits.used", { percent: `${Math.round(window.usedPercent)}%` })}
                    </span>
                  </div>
                ) : null}
              </div>
            </div>
          );
        })}
      </HomeFrame>
    </HomeZone>
  );
}
