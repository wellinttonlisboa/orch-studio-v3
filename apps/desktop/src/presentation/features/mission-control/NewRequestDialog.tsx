import { Clock, TriangleAlert } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useDispatchRequest } from "@/application/useCases/requestQueue/useDispatchRequest";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import type { RequestWorkType } from "@/domain/requestQueue/queuedRequest";
import type { PlanLimits } from "@/domain/usage/planLimits";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Textarea } from "@/presentation/components/ui/textarea";
import { RequestProjectPicker } from "@/presentation/features/mission-control/RequestProjectPicker";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";

const QUEUE_AT = 90;

function peakOf(plan: PlanLimits | undefined): { percent: number; kind: string } | null {
  if (!plan?.windows.length || plan.state !== "known") {
    return null;
  }
  const top = plan.windows.reduce((best, own) => (own.usedPercent > best.usedPercent ? own : best));
  return { percent: top.usedPercent, kind: top.kind };
}

type NewRequestDialogProps = {
  open: boolean;
  projectId: string | null;
  onOpenChange: (open: boolean) => void;
};

/** Dispatch work to any project without leaving Mission Control. */
export function NewRequestDialog({ open, projectId, onOpenChange }: NewRequestDialogProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const projects = useListedProjects().data ?? [];
  const { activeProjectId } = useActiveProject();
  const hub = useProjectsHub().data ?? [];
  const agents = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const { limits } = usePlanLimits(open);
  const working = useWorkingAgents(open).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const dispatch = useDispatchRequest();
  const [target, setTarget] = useState<string | null>(projectId);
  const [pickerOpen, setPickerOpen] = useState(true);
  const [workType, setWorkType] = useState<RequestWorkType>("card");
  const [provider, setProvider] = useState<string | null>(null);
  const [prompt, setPrompt] = useState("");
  const plans = limits.data ?? [];
  const ranked = useMemo(() => {
    return [...agents].sort((left, right) => {
      const a = peakOf(plans.find((own) => own.provider === left.kind))?.percent ?? 0;
      const b = peakOf(plans.find((own) => own.provider === right.kind))?.percent ?? 0;
      return a - b;
    });
  }, [agents, plans]);
  useEffect(() => {
    if (open) {
      setTarget(projectId ?? activeProjectId ?? projects[0]?.id ?? null);
      setPickerOpen(true);
      setWorkType("card");
      setPrompt("");
    }
  }, [open, projectId, activeProjectId, projects]);
  useEffect(() => {
    if (open && !provider) {
      setProvider(ranked[0]?.kind ?? null);
    }
  }, [open, provider, ranked]);
  const full = ranked.find(
    (own) => (peakOf(plans.find((plan) => plan.provider === own.kind))?.percent ?? 0) >= QUEUE_AT,
  );
  const spare = ranked.find(
    (own) => (peakOf(plans.find((plan) => plan.provider === own.kind))?.percent ?? 0) < QUEUE_AT,
  );
  const project = projects.find((own) => own.id === target);
  const send = () => {
    if (!target || !provider || prompt.trim().length === 0) {
      return;
    }
    dispatch.mutate(
      { projectId: target, workType, providerSlug: provider, prompt: prompt.trim() },
      { onSuccess: () => onOpenChange(false) },
    );
  };
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        showCloseButton
        closeLabel={t("ui.dialog.close")}
        className="w-[680px] max-w-[680px] gap-0 overflow-hidden rounded-2xl p-0 sm:max-w-[680px]"
        data-testid="new-request"
        onKeyDown={(event) => {
          if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
            event.preventDefault();
            send();
          }
        }}
      >
        <div className="flex items-center justify-between border-b border-border-hairline px-5 py-3.5">
          <div>
            <DialogTitle className="text-[15px] font-semibold">
              {t("missionControl.request.title")}
            </DialogTitle>
            <DialogDescription className="text-xs text-text-muted">
              {t("missionControl.request.subtitle")}
            </DialogDescription>
          </div>
          <kbd className="mr-8 rounded-md border border-border-hairline bg-surface-canvas px-1.5 py-0.5 font-sans text-[11px] text-text-muted">
            {t("missionControl.request.shortcut")}
          </kbd>
        </div>
        <div className="space-y-4 px-5 py-4">
          <div className="grid grid-cols-[minmax(0,1fr)_270px] gap-4">
            <div>
              <p className="mb-1.5 text-xs font-medium text-text-secondary">
                {t("missionControl.request.project")}
              </p>
              <RequestProjectPicker
                projects={projects}
                value={target}
                activeId={activeProjectId}
                open={pickerOpen}
                onOpenChange={setPickerOpen}
                onPick={setTarget}
                branchOf={(id) => hub.find((own) => own.id === id)?.git.currentBranch ?? null}
                statusOf={(id) => {
                  const runs = working.filter((own) => own.projectId === id).length;
                  const waits = queued.filter((own) => own.projectId === id).length;
                  if (runs > 0) {
                    return {
                      text: t("missionControl.runningCount", { count: runs }),
                      tone: "blue",
                    };
                  }
                  if (waits > 0) {
                    return {
                      text: t("missionControl.queuedCount", { count: waits }),
                      tone: "amber",
                    };
                  }
                  return null;
                }}
              />
            </div>
            <div className="space-y-3.5">
              <div>
                <p className="mb-1.5 text-xs font-medium text-text-secondary">
                  {t("missionControl.request.workType")}
                </p>
                <div className="grid grid-cols-3 rounded-lg border border-border-hairline bg-surface-docked p-0.5 text-[11.5px]">
                  {(["card", "chat", "quick_task"] as const).map((own) => (
                    <button
                      key={own}
                      type="button"
                      className={cn(
                        "rounded-md py-1.5 text-center",
                        workType === own
                          ? "bg-surface-elevated font-semibold text-text-primary shadow-xs"
                          : "text-text-muted",
                      )}
                      onClick={() => setWorkType(own)}
                    >
                      {t(`missionControl.request.type.${own}`)}
                    </button>
                  ))}
                </div>
                <p className="mt-1 text-[11px] text-text-muted">
                  {t(`missionControl.request.typeHint.${workType}`)}
                </p>
              </div>
              <div>
                <p className="mb-1.5 text-xs font-medium text-text-secondary">
                  {t("missionControl.request.agent")}
                </p>
                <div className="space-y-1.5">
                  {ranked.map((agent) => {
                    const peak = peakOf(plans.find((own) => own.provider === agent.kind));
                    const selected = provider === agent.kind;
                    const hot = (peak?.percent ?? 0) >= QUEUE_AT;
                    return (
                      <button
                        key={agent.kind}
                        type="button"
                        className={cn(
                          "flex w-full items-center justify-between rounded-lg px-2.5 py-2",
                          selected
                            ? "border-2 border-accent-brand bg-accent-muted/35"
                            : "border border-border-hairline bg-surface-canvas",
                        )}
                        onClick={() => setProvider(agent.kind)}
                      >
                        <span className="flex items-center gap-2 text-xs font-semibold">
                          <CliLogo slug={agent.kind} className="size-5" />
                          {cliName(agent.kind)}
                        </span>
                        {peak ? (
                          <span
                            className={cn(
                              "rounded-full px-2 py-0.5 text-[10.5px] font-semibold",
                              hot
                                ? "bg-[#fef3c7] text-status-amber"
                                : "bg-[#dcfce7] text-status-emerald",
                            )}
                          >
                            {peak.kind === "week" || peak.kind === "week_of_model"
                              ? t("missionControl.request.planWeek", {
                                  percent: Math.round(peak.percent),
                                })
                              : peak.kind === "month" || peak.kind.startsWith("cycle")
                                ? t("missionControl.request.planMonth", {
                                    percent: Math.round(peak.percent),
                                  })
                                : t("missionControl.request.planSession", {
                                    percent: Math.round(peak.percent),
                                  })}
                          </span>
                        ) : null}
                      </button>
                    );
                  })}
                </div>
                {full && spare ? (
                  <p className="mt-1.5 flex items-start gap-1.5 rounded-lg bg-[#fef3c7]/70 px-2.5 py-1.5 text-[11px] leading-4 text-status-amber">
                    <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden />
                    <span>
                      {t("missionControl.request.warning", {
                        plan: (() => {
                          const named = plans.find((own) => own.provider === full.kind)?.plan;
                          const first = cliName(full.kind).split(" ")[0] ?? cliName(full.kind);
                          return named
                            ? `${first} ${named.charAt(0).toUpperCase()}${named.slice(1)}`
                            : cliName(full.kind);
                        })(),
                        percent: Math.round(
                          peakOf(plans.find((own) => own.provider === full.kind))?.percent ?? 0,
                        ),
                        spare: cliName(spare.kind),
                        short: cliName(full.kind).split(" ")[0] ?? cliName(full.kind),
                      })}
                    </span>
                  </p>
                ) : null}
              </div>
            </div>
          </div>
          <div>
            <label
              className="mb-1.5 block text-xs font-medium text-text-secondary"
              htmlFor="request-prompt"
            >
              {t("missionControl.request.prompt")}
            </label>
            <Textarea
              id="request-prompt"
              value={prompt}
              onChange={(event) => setPrompt(event.target.value)}
              placeholder={t("missionControl.request.promptPlaceholder")}
              className="min-h-[72px] rounded-xl border-border-hairline bg-surface-canvas p-3 text-[13px] leading-5"
            />
          </div>
        </div>
        <div className="flex items-center gap-2 border-t border-border-hairline bg-[#f3f1ff] px-5 py-2.5 text-xs text-text-secondary">
          <Clock className="size-3.5 text-accent-brand-bright" aria-hidden />
          <span>{t("missionControl.request.autoQueue")}</span>
        </div>
        <div className="flex items-center justify-end gap-2 rounded-b-2xl border-t border-border-hairline bg-surface-canvas/70 px-5 py-3">
          <Button
            size="sm"
            variant="outline"
            className="h-8 px-3 text-xs"
            onClick={() => onOpenChange(false)}
          >
            {t("missionControl.request.cancel")}
          </Button>
          <Button
            size="sm"
            className="h-8 px-3.5 text-xs font-semibold"
            onClick={send}
            disabled={dispatch.isPending}
          >
            {t("missionControl.request.dispatch", { project: project?.displayName ?? "" })}
            <kbd className="rounded bg-white/20 px-1 py-0.5 font-sans text-[10.5px]">
              {t("missionControl.request.dispatchShortcut")}
            </kbd>
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
