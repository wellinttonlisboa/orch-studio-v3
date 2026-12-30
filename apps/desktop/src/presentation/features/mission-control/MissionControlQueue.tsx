import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useQueuedRequestActions } from "@/application/useCases/requestQueue/useQueuedRequestActions";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useProjects } from "@/application/useCases/useProjects";
import type { LimitWindow } from "@/domain/usage/planLimits";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import { HomeFrame, HomeZone } from "@/presentation/features/home/HomeZone";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

function windowName(kind: LimitWindow["kind"], t: (key: string) => string): string {
  if (kind === "week" || kind === "week_of_model") {
    return t("missionControl.queue.weekly");
  }
  if (kind === "month" || kind.startsWith("cycle")) {
    return t("missionControl.capacity.month").toLowerCase();
  }
  return t("missionControl.capacity.week").toLowerCase();
}

/** Requests that wait because a plan is above 90%. */
export function MissionControlQueue() {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { shortReset } = useFormats();
  const projects = useProjects().data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const { limits } = usePlanLimits(true);
  const { runNow, cancel } = useQueuedRequestActions();
  const plans = limits.data ?? [];
  if (queued.length === 0) {
    return null;
  }
  return (
    <HomeZone
      title={t("missionControl.queue.title")}
      count={queued.length}
      countTone="amber"
      aside={<span className="text-xs text-text-muted">{t("missionControl.queue.aside")}</span>}
      data-testid="mission-queue"
    >
      <HomeFrame>
        <ul>
          {queued.map((own) => {
            const project = projects.find((item) => item.id === own.projectId);
            const plan = plans.find((item) => item.provider === own.providerSlug);
            const window = plan?.windows.toSorted((a, b) => b.usedPercent - a.usedPercent)[0];
            const planName = plan?.plan
              ? `${cliName(own.providerSlug).split(" ")[0]} ${plan.plan.charAt(0).toUpperCase()}${plan.plan.slice(1)}`
              : cliName(own.providerSlug);
            const waiting =
              window && plan?.plan
                ? t("missionControl.queue.waitingPlan", {
                    plan: planName,
                    window: windowName(window.kind, t),
                    when: window.resetsAtUnixMs ? shortReset(window.resetsAtUnixMs) : "",
                  })
                : t("missionControl.queue.waitingReset", { agent: cliName(own.providerSlug) });
            return (
              <li key={own.id} className="flex items-center gap-3 px-4 py-3">
                <span className="grid size-7 shrink-0 place-items-center rounded-md bg-[#fef3c7] text-xs font-semibold text-status-amber tabular-nums">
                  {t("missionControl.queue.position", { position: own.position })}
                </span>
                <CliLogo slug={own.providerSlug} className="size-7" />
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <p className="text-[13px] font-semibold text-text-primary">{own.prompt}</p>
                    <span className="text-xs text-text-muted">
                      {t(`missionControl.request.type.${own.workType}`)}
                      {own.workType === "card" ? ` · ${t("home.isolatedWorktree")}` : ""}
                    </span>
                  </div>
                  <p
                    className={`mt-0.5 flex items-center gap-1.5 whitespace-nowrap text-xs ${own.status === "failed" ? "text-status-rose" : "text-status-amber"}`}
                  >
                    <Clock className="size-3.5 shrink-0" aria-hidden />
                    <span>
                      {own.status === "failed"
                        ? `${t("missionControl.queue.failed")}${own.failureCode ? ` · ${t(`errors.${own.failureCode}`, { subject: own.failureSubject ?? "" })}` : ""}`
                        : waiting}
                    </span>
                  </p>
                </div>
                <span className="w-[144px] shrink-0">
                  <ProjectBadge project={project} name={project?.displayName ?? ""} />
                </span>
                <div className="flex shrink-0 items-center gap-1.5">
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-7 px-2.5 text-xs"
                    onClick={() => runNow.mutate(own.id)}
                  >
                    {t("missionControl.queue.runNow")}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    className="h-7 px-2.5 text-xs text-text-muted"
                    onClick={() => cancel.mutate(own.id)}
                  >
                    {t("missionControl.queue.cancel")}
                  </Button>
                </div>
              </li>
            );
          })}
        </ul>
      </HomeFrame>
    </HomeZone>
  );
}
