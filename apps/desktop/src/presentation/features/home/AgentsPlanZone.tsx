import { CircleCheck, RotateCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useAgentUpdates } from "@/application/useCases/agent/useAgentUpdates";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { LimitMeter } from "@/presentation/features/usage/LimitMeter";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** One block per agent: who it is, and the limits of its plan. */
export function AgentsPlanZone() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { ago } = useFormats();
  const detected = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const { limits, askAgain, asking } = usePlanLimits(true);
  const updates = useAgentUpdates().updates.data;
  const plans = limits.data ?? [];
  if (detected.length === 0 && plans.length === 0) {
    return null;
  }
  const checkedAt = plans[0]?.checkedAtUnixMs;
  return (
    <HomeZone
      title={t("home.agentsPlan.title")}
      aside={
        <span className="flex items-center gap-3">
          <span className="text-xs text-text-muted">
            {checkedAt
              ? t("home.agentsPlan.checked", { when: ago(checkedAt) })
              : t("home.agentsPlan.checkedNow")}
          </span>
          <Button
            size="icon"
            variant="docked"
            className="size-7"
            aria-label={t("home.agentsPlan.refresh")}
            disabled={asking}
            onClick={() => askAgain()}
          >
            <RotateCw className="size-3.5" aria-hidden />
          </Button>
        </span>
      }
      data-testid="home-plans"
    >
      <HomeFrame>
        <ul>
          {detected.map((agent) => {
            const plan = plans.find((own) => own.provider === agent.kind);
            const standing = updates?.agents.find((own) => own.kind === agent.kind);
            return (
              <li
                key={agent.kind}
                className="space-y-3.5 border-t border-border-hairline px-4 py-4 first:border-t-0"
              >
                <div className="flex items-center justify-between gap-4">
                  <div className="flex min-w-0 items-center gap-3">
                    <CliLogo slug={agent.kind} />
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <h3 className="truncate text-[13px] font-semibold">
                          {cliName(agent.kind)}
                        </h3>
                        {plan?.plan ? (
                          <span className="inline-flex items-center rounded-md border border-border-hairline bg-surface-canvas px-1.5 py-0.5 text-[11px] font-medium text-text-secondary">
                            {t("usage.limits.plan", {
                              plan: plan.plan.charAt(0).toUpperCase() + plan.plan.slice(1),
                            })}
                          </span>
                        ) : null}
                      </div>
                      <p className="truncate text-xs text-text-muted">
                        {[
                          agent.version,
                          standing?.installer
                            ? t(`agentUpdates.installer.${standing.installer}`, {
                                name: cliName(agent.kind),
                              })
                            : null,
                        ]
                          .filter(Boolean)
                          .join(" · ")}
                      </p>
                    </div>
                  </div>
                  {standing?.standing === "up_to_date" ? (
                    <span className="inline-flex shrink-0 items-center gap-1.5 text-xs font-medium text-status-emerald">
                      <CircleCheck className="size-3.5 shrink-0" aria-hidden />
                      {t("agentUpdates.situation.up_to_date")}
                    </span>
                  ) : null}
                </div>
                {plan?.state === "known" && plan.windows.length > 0 ? (
                  <div className="grid grid-cols-2 gap-x-8 gap-y-4 pl-11">
                    {plan.windows.map((window) => (
                      <LimitMeter key={`${window.kind}-${window.model ?? ""}`} window={window} />
                    ))}
                  </div>
                ) : null}
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
