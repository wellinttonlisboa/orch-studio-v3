import {
  ArrowUp,
  Clock,
  Columns3,
  MessageSquare,
  Paperclip,
  TriangleAlert,
  Workflow,
  Zap,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProviderModelCatalog } from "@/application/useCases/agentProfile/useProviderModelCatalog";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useCreateInitiative } from "@/application/useCases/initiative/useCreateInitiative";
import { useDispatchRequest } from "@/application/useCases/requestQueue/useDispatchRequest";
import { usePreflightRequest } from "@/application/useCases/requestQueue/usePreflightRequest";
import { useQueuedRequests } from "@/application/useCases/requestQueue/useQueuedRequests";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { useListProjectWorkspaces } from "@/application/useCases/workspace/useListProjectWorkspaces";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import type { NewAttachment } from "@/domain/agentSession/attachment";
import type {
  DispatchResult,
  RequestPermission,
  RequestWorkType,
} from "@/domain/requestQueue/queuedRequest";
import type { PlanLimits } from "@/domain/usage/planLimits";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Textarea } from "@/presentation/components/ui/textarea";
import { InitiativeHowItWorks } from "@/presentation/features/mission-control/InitiativeHowItWorks";
import { RequestInitiativeProjectPicker } from "@/presentation/features/mission-control/RequestInitiativeProjectPicker";
import { RequestModelPicker } from "@/presentation/features/mission-control/RequestModelPicker";
import { RequestProjectPicker } from "@/presentation/features/mission-control/RequestProjectPicker";
import { RequestWorkTypePicker } from "@/presentation/features/mission-control/RequestWorkTypePicker";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";
import { cn } from "@/presentation/lib/cn";

const QUEUE_AT = 90;
const GROK = "cursor_cli";

function peakOf(plan: PlanLimits | undefined): { percent: number; kind: string } | null {
  if (!plan?.windows.length || plan.state !== "known") {
    return null;
  }
  const top = plan.windows.reduce((best, own) => (own.usedPercent > best.usedPercent ? own : best));
  return { percent: top.usedPercent, kind: top.kind };
}

async function attachmentsOf(files: FileList): Promise<NewAttachment[]> {
  const next: NewAttachment[] = [];
  for (const file of [...files]) {
    if (file.type.startsWith("image/")) {
      const data = await new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result ?? ""));
        reader.onerror = () => reject(reader.error);
        reader.readAsDataURL(file);
      });
      next.push({ type: "image", name: file.name, data });
    } else {
      next.push({ type: "text", name: file.name, terminal: false, text: await file.text() });
    }
  }
  return next;
}

type NewRequestDialogProps = {
  open: boolean;
  projectId: string | null;
  onOpenChange: (open: boolean) => void;
  onStarted?: (result: DispatchResult, workType: RequestWorkType, projectId: string) => void;
  onInitiative?: (initiativeId: string) => void;
};

/** Chat-style composer that dispatches work to any project. */
export function NewRequestDialog({
  open,
  projectId,
  onOpenChange,
  onStarted,
  onInitiative,
}: NewRequestDialogProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const projects = useListedProjects().data ?? [];
  const { activeProjectId } = useActiveProject();
  const hub = useProjectsHub().data ?? [];
  const agents = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const catalog = useProviderModelCatalog(open).data ?? [];
  const { limits } = usePlanLimits(open);
  const working = useWorkingAgents(open).data ?? [];
  const queued = useQueuedRequests().data ?? [];
  const dispatch = useDispatchRequest();
  const createInitiative = useCreateInitiative();
  const workspaces = useListProjectWorkspaces().data ?? [];
  const openWork = useOpenWork();
  const fileRef = useRef<HTMLInputElement | null>(null);
  const [target, setTarget] = useState<string | null>(projectId);
  const [projectOpen, setProjectOpen] = useState(false);
  const [typeOpen, setTypeOpen] = useState(false);
  const [modelOpen, setModelOpen] = useState(false);
  const [workType, setWorkType] = useState<RequestWorkType>("chat");
  const [provider, setProvider] = useState<string | null>(null);
  const [modelId, setModelId] = useState<string | null>(PROVIDER_DEFAULT_MODEL_ID);
  const [effort, setEffort] = useState<string | null>("high");
  const [permission, setPermission] = useState<RequestPermission>("approval_required");
  const [prompt, setPrompt] = useState("");
  const [attachments, setAttachments] = useState<NewAttachment[]>([]);
  const [failure, setFailure] = useState<unknown>(null);
  const [cardDone, setCardDone] = useState<{ projectId: string; cardId: string } | null>(null);
  const [workspaceId, setWorkspaceId] = useState<string | null>(null);
  const [initiativeProjects, setInitiativeProjects] = useState<string[]>([]);
  const plans = limits.data ?? [];
  const preflight = usePreflightRequest(target, workType, open);
  const ranked = useMemo(() => {
    return [...agents].sort((left, right) => {
      const a = peakOf(plans.find((own) => own.provider === left.kind))?.percent ?? 0;
      const b = peakOf(plans.find((own) => own.provider === right.kind))?.percent ?? 0;
      return a - b;
    });
  }, [agents, plans]);
  useEffect(() => {
    if (!open) {
      return;
    }
    setTarget((own) => own ?? projectId ?? activeProjectId ?? projects[0]?.id ?? null);
    setProjectOpen(false);
    setTypeOpen(false);
    setModelOpen(false);
    setFailure(null);
    setCardDone(null);
  }, [open, projectId, activeProjectId, projects]);
  useEffect(() => {
    if (!open) {
      return;
    }
    const first = workspaces[0];
    if (!workspaceId && first) {
      setWorkspaceId(first.id);
      setInitiativeProjects(first.projectIds);
    }
  }, [open, workspaceId, workspaces]);
  useEffect(() => {
    if (open && projectId) {
      setTarget(projectId);
    }
  }, [open, projectId]);
  useEffect(() => {
    if (open && !provider) {
      setProvider(ranked[0]?.kind ?? null);
    }
  }, [open, provider, ranked]);
  const models = catalog.find((own) => own.providerId === provider)?.models ?? [];
  useEffect(() => {
    if (!open || models.length === 0) {
      return;
    }
    if (!modelId || !models.some((own) => own.modelId === modelId)) {
      setModelId(models[0]?.modelId ?? PROVIDER_DEFAULT_MODEL_ID);
    }
  }, [modelId, models, open]);
  const efforts = models.find((own) => own.modelId === modelId)?.supportedReasoningEfforts ?? [];
  useEffect(() => {
    if (efforts.length === 0) {
      return;
    }
    if (!effort || !efforts.includes(effort)) {
      setEffort(efforts.includes("high") ? "high" : (efforts[0] ?? null));
    }
  }, [effort, efforts]);
  const full = ranked.find(
    (own) => (peakOf(plans.find((plan) => plan.provider === own.kind))?.percent ?? 0) >= QUEUE_AT,
  );
  const grok = agents.find((own) => own.kind === GROK);
  const project = projects.find((own) => own.id === target);
  const chatBlocked =
    workType === "chat" && preflight.data && !preflight.data.ready
      ? (preflight.data.code ?? "session.copy_needs_commit")
      : null;
  const initiative = workType === "initiative";
  const blocked = initiative
    ? !workspaceId || initiativeProjects.length < 2
      ? t("missionControl.request.initiative.needProjects")
      : !provider
        ? t("missionControl.request.needAgent")
        : prompt.trim().length === 0
          ? t("missionControl.request.needPrompt")
          : null
    : !target
      ? t("missionControl.request.needProject")
      : !provider
        ? t("missionControl.request.needAgent")
        : prompt.trim().length === 0
          ? t("missionControl.request.needPrompt")
          : chatBlocked
            ? t("missionControl.request.chatNeedsCommit")
            : null;
  const send = () => {
    if (blocked || !provider) {
      return;
    }
    if (initiative) {
      if (!workspaceId) {
        return;
      }
      setFailure(null);
      createInitiative.mutate(
        {
          workspaceId,
          projectIds: initiativeProjects,
          prompt: prompt.trim(),
          providerSlug: provider,
        },
        {
          onSuccess: (created) => {
            setPrompt("");
            setAttachments([]);
            onOpenChange(false);
            onInitiative?.(created.id);
          },
          onError: (error) => setFailure(error),
        },
      );
      return;
    }
    if (!target) {
      return;
    }
    setFailure(null);
    dispatch.mutate(
      {
        projectId: target,
        workType,
        providerSlug: provider,
        prompt: prompt.trim(),
        choice: {
          modelId,
          reasoningEffort: effort,
          permissionCeiling: permission,
          attachments,
        },
      },
      {
        onSuccess: (result) => {
          onStarted?.(result, workType, target);
          if (workType === "card" && result.cardId) {
            setCardDone({ projectId: target, cardId: result.cardId });
            setPrompt("");
            setAttachments([]);
            return;
          }
          setPrompt("");
          setAttachments([]);
          onOpenChange(false);
        },
        onError: (error) => setFailure(error),
      },
    );
  };
  const empty = prompt.trim().length === 0 && attachments.length === 0;
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        showCloseButton
        closeLabel={t("ui.dialog.close")}
        className={
          initiative
            ? "flex h-[min(694px,calc(100vh-2rem))] w-[918px] max-w-[918px] flex-col gap-0 overflow-hidden rounded-2xl p-0 sm:max-w-[918px]"
            : "flex h-[min(660px,calc(100vh-2rem))] w-[760px] max-w-[760px] flex-col gap-0 overflow-hidden rounded-2xl p-0 sm:max-w-[760px]"
        }
        data-testid="new-request"
        onKeyDown={(event) => {
          if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
            event.preventDefault();
            send();
          }
        }}
      >
        <div className="flex items-start justify-between border-b border-border-hairline px-5 py-3.5">
          <div>
            <DialogTitle className="text-[15px] font-semibold">
              {t("missionControl.request.title")}
            </DialogTitle>
            <DialogDescription className="text-xs text-text-muted">
              {t("missionControl.request.subtitle")}
            </DialogDescription>
          </div>
          <kbd className="mr-8 rounded-md border border-border-hairline bg-surface-canvas px-1.5 py-0.5 font-sans text-[11px] text-text-muted">
            {t("missionControl.request.escape")}
          </kbd>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto px-6 pt-8 pb-4">
          {empty ? (
            <div className={cn("mx-auto text-center", initiative ? "w-full" : "max-w-[42rem]")}>
              <span className="mx-auto mb-3 grid size-10 place-items-center rounded-xl bg-accent-muted text-accent-brand-bright">
                {initiative ? (
                  <Workflow className="size-5" aria-hidden />
                ) : (
                  <MessageSquare className="size-5" aria-hidden />
                )}
              </span>
              <h2 className="text-xl font-semibold tracking-tight">
                {initiative
                  ? t("missionControl.request.initiative.ask")
                  : t("missionControl.request.ask")}
              </h2>
              <p className="mt-1 text-sm text-text-muted">
                {initiative
                  ? t("missionControl.request.initiative.askHint", {
                      project: project?.displayName ?? "",
                    })
                  : t("missionControl.request.askHint", { project: project?.displayName ?? "" })}
              </p>
              <div
                className={cn(
                  "mt-5 grid items-stretch gap-3",
                  initiative ? "grid-cols-4" : "grid-cols-3",
                )}
              >
                {(initiative
                  ? ([
                      ["card", Columns3],
                      ["chat", MessageSquare],
                      ["quick_task", Zap],
                      ["initiative", Workflow],
                    ] as const)
                  : ([
                      ["card", Columns3],
                      ["chat", MessageSquare],
                      ["quick_task", Zap],
                    ] as const)
                ).map(([own, Icon]) => (
                  <button
                    key={own}
                    type="button"
                    className={cn(
                      "min-h-[92px] rounded-xl border px-3.5 py-3 text-left",
                      workType === own
                        ? "border-accent-brand bg-accent-muted/40"
                        : "border-border-hairline bg-surface-elevated",
                    )}
                    onClick={() => setWorkType(own)}
                  >
                    <span className="mb-1.5 flex items-center gap-1.5 text-sm font-semibold">
                      <Icon className="size-4 shrink-0" aria-hidden />
                      {t(`missionControl.request.type.${own}`)}
                    </span>
                    <span className="block text-[12px] leading-4 text-text-muted">
                      {t(`missionControl.request.emptyHint.${own}`)}
                    </span>
                  </button>
                ))}
              </div>
              {initiative ? <InitiativeHowItWorks /> : null}
              {initiative ? (
                <p className="mt-3 flex items-center justify-center gap-1.5 text-[12px] text-text-muted">
                  <Clock className="size-3.5" aria-hidden />
                  {t("missionControl.request.autoQueueShort")}
                </p>
              ) : null}
            </div>
          ) : null}
          {cardDone ? (
            <div
              className="mt-4 rounded-xl border border-border-hairline bg-surface-elevated px-4 py-3 text-sm"
              data-testid="request-card-created"
            >
              <p>
                {t("missionControl.request.cardCreated", {
                  project: projects.find((own) => own.id === cardDone.projectId)?.displayName ?? "",
                })}
              </p>
              <button
                type="button"
                className="mt-2 text-xs font-medium text-accent-brand-bright"
                onClick={() => {
                  openWork({
                    projectId: cardDone.projectId,
                    cardId: cardDone.cardId,
                    conversationId: null,
                  });
                  onOpenChange(false);
                }}
              >
                {t("missionControl.request.openCard")}
              </button>
            </div>
          ) : null}
        </div>
        {full ? (
          <div className="mx-5 mb-2 flex items-center justify-between gap-3 rounded-lg bg-[#fef3c7]/70 px-3 py-2 text-[12px] text-status-amber">
            <span className="flex items-start gap-1.5">
              <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden />
              {t("missionControl.request.limitWarning", {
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
              })}
            </span>
            {grok ? (
              <button
                type="button"
                className="shrink-0 font-medium text-accent-brand-bright"
                onClick={() => setProvider(GROK)}
              >
                {t("missionControl.request.useAgent", { agent: cliName(GROK) })}
              </button>
            ) : null}
          </div>
        ) : null}
        {chatBlocked ? (
          <p
            className="mx-5 mb-2 rounded-lg border border-border-hairline bg-surface-elevated px-3 py-2 text-[12px] text-text-secondary"
            data-testid="request-chat-needs-commit"
          >
            {t("missionControl.request.chatNeedsCommit")}
          </p>
        ) : null}
        {failure ? (
          <p className="mx-5 mb-2 text-[12px] text-status-rose" data-testid="request-error">
            <RequestErrorText error={failure} />
          </p>
        ) : null}
        {blocked && prompt.trim().length > 0 && !chatBlocked ? (
          <p className="mx-5 mb-2 text-[12px] text-text-muted">{blocked}</p>
        ) : null}
        <div className="mx-5 mb-3 rounded-2xl border border-accent-brand/40 bg-surface-elevated p-3 shadow-[0_0_0_3px_rgba(108,87,255,0.08)]">
          <Textarea
            value={prompt}
            onChange={(event) => setPrompt(event.target.value)}
            placeholder={
              initiative
                ? t("missionControl.request.initiative.placeholder")
                : t("missionControl.request.askAnything")
            }
            aria-label={
              initiative
                ? t("missionControl.request.initiative.placeholder")
                : t("missionControl.request.askAnything")
            }
            className="min-h-[88px] resize-none border-0 bg-transparent p-1 text-[13px] shadow-none focus-visible:ring-0"
          />
          {attachments.length > 0 ? (
            <p className="px-1 text-[11px] text-text-muted">
              {t("missionControl.request.attached", { count: attachments.length })}
            </p>
          ) : null}
          <div className="mt-2 flex items-center gap-1.5">
            <input
              ref={fileRef}
              type="file"
              className="sr-only"
              multiple
              aria-label={t("missionControl.request.attach")}
              onChange={(event) => {
                const files = event.target.files;
                if (!files) {
                  return;
                }
                void attachmentsOf(files).then((own) =>
                  setAttachments((prev) => [...prev, ...own]),
                );
                event.target.value = "";
              }}
            />
            <button
              type="button"
              className="grid size-8 place-items-center rounded-lg text-text-muted hover:bg-surface-interactive"
              aria-label={t("missionControl.request.attach")}
              onClick={() => fileRef.current?.click()}
            >
              <Paperclip className="size-4" aria-hidden />
            </button>
            {initiative ? (
              <RequestInitiativeProjectPicker
                projects={projects}
                workspaces={workspaces}
                workspaceId={workspaceId}
                selected={initiativeProjects}
                open={projectOpen}
                onOpenChange={setProjectOpen}
                onChange={(id, projectIds) => {
                  setWorkspaceId(id);
                  setInitiativeProjects(projectIds);
                }}
              />
            ) : (
              <RequestProjectPicker
                projects={projects}
                value={target}
                activeId={activeProjectId}
                open={projectOpen}
                onOpenChange={setProjectOpen}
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
            )}
            <RequestWorkTypePicker
              value={workType}
              open={typeOpen}
              onOpenChange={setTypeOpen}
              onPick={setWorkType}
            />
            <span className="ml-auto">
              <RequestModelPicker
                agents={ranked}
                catalog={catalog}
                plans={plans}
                provider={provider}
                modelId={modelId}
                effort={effort}
                permission={permission}
                workTypeChat={workType === "chat"}
                open={modelOpen}
                onOpenChange={setModelOpen}
                onProvider={(slug) => {
                  setProvider(slug);
                  setModelId(PROVIDER_DEFAULT_MODEL_ID);
                }}
                onModel={setModelId}
                onEffort={setEffort}
                onPermission={setPermission}
              />
            </span>
            <button
              type="button"
              className="grid size-8 place-items-center rounded-full bg-accent-brand text-white disabled:opacity-40"
              aria-label={t("missionControl.request.send")}
              disabled={Boolean(blocked) || dispatch.isPending || createInitiative.isPending}
              title={blocked ?? undefined}
              onClick={send}
            >
              <ArrowUp className="size-4" aria-hidden />
            </button>
          </div>
        </div>
        <div className="flex items-center justify-between px-5 pb-3 text-[11px] text-text-muted">
          <span>
            {initiative
              ? t("missionControl.request.footer.initiative", {
                  count: initiativeProjects.length,
                  project: projects.find((own) => own.id === activeProjectId)?.displayName ?? "",
                })
              : t(`missionControl.request.footer.${workType}`, {
                  project: projects.find((own) => own.id === activeProjectId)?.displayName ?? "",
                })}
          </span>
          <span>
            {initiative
              ? t("missionControl.request.initiative.enter")
              : t("missionControl.request.queueShortcut")}
          </span>
        </div>
      </DialogContent>
    </Dialog>
  );
}
