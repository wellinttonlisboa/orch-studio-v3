import { ArrowUpRight, Check, Eye, GitBranch } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLiveRunOutput } from "@/application/useCases/agentRun/useLiveRunOutput";
import { useStopRun } from "@/application/useCases/agentRun/useStopRun";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useAgentSession } from "@/application/useCases/agentSession/useAgentSession";
import { useSendAgentSessionMessage } from "@/application/useCases/agentSession/useSendAgentSessionMessage";
import { useStopAgentSession } from "@/application/useCases/agentSession/useStopAgentSession";
import { useDecideInteractiveApproval } from "@/application/useCases/approvals/useDecideInteractiveApproval";
import { useListInteractiveApprovals } from "@/application/useCases/approvals/useListInteractiveApprovals";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useProjects } from "@/application/useCases/useProjects";
import type { AgentItem, AgentRunStatus, FileChange } from "@/domain/agentRun/agentRun";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/presentation/components/ui/sheet";
import { Textarea } from "@/presentation/components/ui/textarea";
import { ProjectBadge } from "@/presentation/features/mission-control/ProjectBadge";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useNow } from "@/presentation/hooks/useNow";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";
import { cn } from "@/presentation/lib/cn";

const STAGES = ["refinement", "planning", "implementation", "testing", "review"] as const;

const STAGE_OF: Record<string, (typeof STAGES)[number]> = {
  specify: "refinement",
  plan: "planning",
  tasks: "implementation",
  implement: "implementation",
  review: "testing",
  release: "review",
};

type Peek = {
  projectId: string;
  runId: string;
  title: string;
  conversationId?: string | null;
};

function lineOf(item: AgentItem, read: (path: string) => string): string {
  const { kind } = item;
  if (kind.type === "message" || kind.type === "reasoning") {
    return kind.text;
  }
  if (kind.type === "command") {
    return kind.command;
  }
  if (kind.type === "file_read") {
    return read(kind.path);
  }
  if (kind.type === "file_change") {
    return kind.files.map((own) => own.path).join(", ");
  }
  if (kind.type === "error") {
    return kind.message;
  }
  if (kind.type === "unknown") {
    return kind.line;
  }
  return item.output;
}

function filesOf(items: AgentItem[]): FileChange[] {
  const seen = new Map<string, FileChange>();
  for (const item of items) {
    if (item.kind.type === "file_change") {
      for (const file of item.kind.files) {
        seen.set(file.path, file);
      }
    }
  }
  return [...seen.values()];
}

function folderOf(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut === -1 ? "" : path.slice(0, cut);
}

function nameOf(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut === -1 ? path : path.slice(cut + 1);
}

function stillRunning(status: AgentRunStatus | null): boolean {
  return status === "running" || status === "idle";
}

function statusTone(status: AgentRunStatus | null): string {
  if (status === "completed") {
    return "text-status-emerald";
  }
  if (status === "failed") {
    return "text-status-rose";
  }
  if (status === "stopped") {
    return "text-text-muted";
  }
  return "text-status-blue";
}

function statusDot(status: AgentRunStatus | null): string {
  if (status === "completed") {
    return "bg-status-emerald";
  }
  if (status === "failed") {
    return "bg-status-rose";
  }
  if (status === "stopped") {
    return "bg-text-muted";
  }
  return "bg-status-blue";
}

/** A run of another project, without leaving the one that is open. */
export function RunPeekSheet({ peek, onClose }: { peek: Peek | null; onClose: () => void }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { clock, elapsed } = useFormats();
  const { activeProject } = useActiveProject();
  const projects = useProjects().data ?? [];
  const agents = useWorkingAgents(Boolean(peek)).data ?? [];
  const output = useLiveRunOutput(peek?.projectId ?? null, peek?.runId ?? null);
  const stop = useStopRun();
  const openWork = useOpenWork();
  const work = agents.find((own) => own.run.id === peek?.runId);
  const [held, setHeld] = useState<WorkingAgent | null>(null);
  useEffect(() => {
    if (!peek) {
      setHeld(null);
      return;
    }
    if (work) {
      setHeld(work);
    }
  }, [peek, work]);
  const shown = work ?? (held?.run.id === peek?.runId ? held : null);
  const conversationId = peek?.conversationId ?? shown?.conversationId ?? null;
  const session = useAgentSession(peek?.projectId ?? null, conversationId).data;
  const send = useSendAgentSessionMessage(peek?.projectId ?? "", conversationId ?? "");
  const stopSession = useStopAgentSession(peek?.projectId ?? "", conversationId ?? "");
  const decide = useDecideInteractiveApproval();
  const approvals = useListInteractiveApprovals({ projectId: peek?.projectId }).data ?? [];
  const pending = approvals.filter(
    (own) => own.status === "pending" && own.projectId === peek?.projectId,
  );
  const [reply, setReply] = useState("");
  const project = projects.find((own) => own.id === peek?.projectId);
  const run = output.data?.run ?? shown?.run ?? session?.run ?? null;
  const status = run?.status ?? (shown ? "running" : null);
  const running = status === null ? Boolean(shown || session?.run) : stillRunning(status);
  const now = useNow(Boolean(peek) && running);
  const startedAt = run?.startedAtUnixMs ?? shown?.run.startedAtUnixMs ?? null;
  const endedAt = run?.finishedAtUnixMs ?? now;
  const items = output.data?.items ?? [];
  const files = filesOf(items);
  const added = files.reduce((sum, own) => sum + (own.added ?? 0), 0);
  const removed = files.reduce((sum, own) => sum + (own.removed ?? 0), 0);
  const current = STAGE_OF[run?.stage ?? shown?.run.stage ?? ""] ?? "implementation";
  const currentIndex = STAGES.indexOf(current);
  const logs = items
    .filter((item) => item.kind.type !== "file_change")
    .map((item) => ({
      at: item.startedAtUnixMs,
      text: lineOf(item, (path) => t("missionControl.peek.read", { path })),
      live: item.state === "in_progress",
    }))
    .filter((own) => own.text.trim().length > 0)
    .slice(-8);
  return (
    <Sheet open={Boolean(peek)} onOpenChange={(open) => (open ? undefined : onClose())}>
      <SheetContent
        side="right"
        closeLabel={t("missionControl.peek.close")}
        className="w-[540px] gap-0 p-0 sm:max-w-[540px]"
        data-testid="run-peek"
      >
        <SheetHeader className="shrink-0 border-b border-border-hairline px-5 py-4">
          <div className="flex items-center gap-2.5 pr-8">
            <ProjectBadge
              project={project}
              name={shown?.projectName ?? project?.displayName ?? ""}
            />
            <span className="inline-flex items-center gap-1.5 rounded-md bg-accent-muted px-2 py-1 text-[11.5px] font-medium text-accent-brand-bright">
              <Eye className="size-3.5" aria-hidden />
              {t("missionControl.peek.preview", { project: activeProject?.displayName ?? "" })}
            </span>
          </div>
          <SheetTitle className="mt-3 text-lg font-semibold leading-6 tracking-tight">
            {peek?.title || shown?.title || session?.title || ""}
          </SheetTitle>
          <SheetDescription className="sr-only">
            {t("missionControl.peek.description")}
          </SheetDescription>
          <div className="mt-2.5 flex items-center gap-2 text-xs text-text-muted">
            {run ? <CliLogo slug={run.providerSlug} className="size-5" /> : null}
            <span className="font-medium text-text-secondary">
              {run ? cliName(run.providerSlug) : ""}
            </span>
            <span>·</span>
            <span className="inline-flex items-center gap-1">
              <GitBranch className="size-3.5" aria-hidden />
              {shown?.inProjectFolder || session?.copyBranch === null
                ? t("home.inProjectFolder")
                : t("home.isolatedWorktree")}
            </span>
            <span
              className={cn(
                "ml-auto inline-flex items-center gap-1.5 font-medium",
                statusTone(status),
              )}
              data-testid="peek-status"
            >
              <span className={cn("size-2 rounded-full", statusDot(status))} />
              {status === "completed"
                ? t("missionControl.peek.finished")
                : status === "failed"
                  ? t("missionControl.peek.failed")
                  : status === "stopped"
                    ? t("missionControl.peek.stopped")
                    : t("missionControl.peek.running", {
                        elapsed: startedAt ? elapsed(Math.max(0, endedAt - startedAt)) : "",
                      })}
            </span>
          </div>
        </SheetHeader>
        <div className="min-h-0 flex-1 space-y-5 overflow-y-auto bg-surface-canvas px-5 py-5">
          {run?.cardId ? (
            <section className="space-y-2.5">
              <h3 className="text-[13px] font-semibold">{t("missionControl.peek.stages")}</h3>
              <div className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated px-2 py-4">
                <div className="flex items-start">
                  {STAGES.map((stage, index) => {
                    const done = index < currentIndex;
                    const active = index === currentIndex;
                    return (
                      <div key={stage} className="relative flex flex-1 flex-col items-center gap-1">
                        {index > 0 ? (
                          <span
                            className={cn(
                              "absolute top-3 left-0 h-px w-1/2",
                              index <= currentIndex ? "bg-[#86c99b]" : "bg-border-hairline",
                            )}
                          />
                        ) : null}
                        {index < STAGES.length - 1 ? (
                          <span
                            className={cn(
                              "absolute top-3 right-0 h-px w-1/2",
                              index < currentIndex ? "bg-[#86c99b]" : "bg-border-hairline",
                            )}
                          />
                        ) : null}
                        <span
                          className={cn(
                            "relative z-10 grid size-6 place-items-center rounded-full",
                            done && "bg-[#dcfce7] text-status-emerald",
                            active && "bg-accent-brand ring-4 ring-accent-muted",
                            !done &&
                              !active &&
                              "border border-border-subtle bg-surface-elevated text-[10px] text-text-muted",
                          )}
                        >
                          {done ? <Check className="size-3.5" aria-hidden /> : null}
                          {active ? <span className="size-2 rounded-full bg-white" /> : null}
                          {!done && !active ? index + 1 : null}
                        </span>
                        <span
                          className={cn(
                            "mt-1 text-[11.5px]",
                            active
                              ? "font-semibold text-accent-brand-bright"
                              : done
                                ? "font-medium text-text-primary"
                                : "font-medium text-text-muted",
                          )}
                        >
                          {t(`missionControl.peek.stage.${stage}`)}
                        </span>
                        <span className="text-[10.5px] text-text-muted">
                          {done
                            ? t("missionControl.peek.done")
                            : active
                              ? t("missionControl.peek.inProgress")
                              : t("missionControl.peek.pending")}
                        </span>
                      </div>
                    );
                  })}
                </div>
              </div>
            </section>
          ) : null}
          <section className="space-y-2.5">
            <div className="flex items-center justify-between">
              <h3 className="text-[13px] font-semibold">{t("missionControl.peek.log")}</h3>
              {running ? (
                <span className="inline-flex items-center gap-1.5 text-[11px] text-status-blue">
                  <span className="size-1.5 rounded-full bg-status-blue" />
                  {t("missionControl.peek.live")}
                </span>
              ) : null}
            </div>
            <div className="space-y-2.5 overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated px-3.5 py-3.5 font-mono text-[11px] leading-[18px]">
              {logs.length === 0 ? (
                <p className="text-text-muted">{t("missionControl.peek.logEmpty")}</p>
              ) : (
                logs.map((own, index) => (
                  <div key={`${own.at}-${own.text}`} className="flex gap-3">
                    <span className="shrink-0 text-text-muted">{clock(own.at)}</span>
                    <span
                      className={
                        own.live
                          ? "text-status-blue"
                          : index === 0
                            ? "text-text-muted"
                            : "text-text-secondary"
                      }
                    >
                      {own.text}
                    </span>
                  </div>
                ))
              )}
            </div>
          </section>
          <section className="space-y-2.5">
            <div className="flex items-center justify-between">
              <h3 className="text-[13px] font-semibold">
                {t("missionControl.peek.files")}{" "}
                <span className="ml-1 font-normal text-text-muted">{files.length}</span>
              </h3>
              <span className="font-mono text-[11px]">
                <span className="text-status-emerald">+{added}</span>{" "}
                <span className="ml-1 text-status-rose">−{removed}</span>
              </span>
            </div>
            <ul className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
              {files.map((file) => (
                <li key={file.path} className="flex items-center gap-2.5 px-3 py-3">
                  <span
                    className={cn(
                      "grid size-5 shrink-0 place-items-center rounded text-[10px] font-semibold",
                      file.kind === "created"
                        ? "bg-[#dcfce7] text-status-emerald"
                        : "bg-[#fef3c7] text-status-amber",
                    )}
                  >
                    {file.kind === "created" ? "A" : file.kind === "deleted" ? "D" : "M"}
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className="text-xs font-medium text-text-primary">{nameOf(file.path)}</p>
                    <p className="text-[11px] text-text-muted">{folderOf(file.path)}</p>
                  </div>
                  <span className="shrink-0 font-mono text-[11px] text-status-emerald">
                    +{file.added ?? 0}
                  </span>
                  <span className="w-6 shrink-0 text-right font-mono text-[11px] text-status-rose">
                    −{file.removed ?? 0}
                  </span>
                </li>
              ))}
            </ul>
          </section>
          {session ? (
            <section className="space-y-2.5" data-testid="peek-conversation">
              <h3 className="text-[13px] font-semibold">{t("missionControl.peek.conversation")}</h3>
              <div className="space-y-2 rounded-xl border border-border-hairline bg-surface-elevated px-3.5 py-3.5">
                {session.messages.length === 0 ? (
                  <p className="text-xs text-text-muted">{t("missionControl.peek.logEmpty")}</p>
                ) : (
                  session.messages.map((message) => (
                    <p key={`${message.createdAtUnixMs}-${message.role}`} className="text-xs">
                      <span className="font-semibold">
                        {message.role === "user" || message.role === "assistant"
                          ? t(`missionControl.peek.role.${message.role}`)
                          : message.role}
                      </span>{" "}
                      {message.content}
                    </p>
                  ))
                )}
              </div>
              {pending.map((own) => (
                <div
                  key={own.id}
                  className="flex items-center justify-between rounded-lg border border-border-hairline px-3 py-2"
                >
                  <span className="text-xs">{own.commandOrDetail ?? own.riskRationale}</span>
                  <Button
                    size="sm"
                    className="h-7 px-2 text-xs"
                    onClick={() => decide.mutate({ approvalId: own.id, decision: "approve_once" })}
                  >
                    {t("missionControl.peek.approve")}
                  </Button>
                </div>
              ))}
              {conversationId ? (
                <div className="space-y-2">
                  <Textarea
                    value={reply}
                    onChange={(event) => setReply(event.target.value)}
                    placeholder={t("missionControl.peek.replyPlaceholder")}
                    aria-label={t("missionControl.peek.reply")}
                    className="min-h-16 text-xs"
                  />
                  <Button
                    size="sm"
                    className="h-8 px-3 text-xs"
                    disabled={reply.trim().length === 0 || send.isPending}
                    onClick={() => {
                      if (!session) {
                        return;
                      }
                      send.mutate(
                        {
                          message: { content: reply.trim(), attachments: [] },
                          agent: {
                            providerSlug: session.providerSlug,
                            permission: session.permission,
                          },
                        },
                        { onSuccess: () => setReply("") },
                      );
                    }}
                  >
                    {t("missionControl.peek.reply")}
                  </Button>
                </div>
              ) : null}
            </section>
          ) : null}
        </div>
        <div className="flex shrink-0 items-center justify-end gap-2 border-t border-border-hairline bg-surface-elevated px-5 py-3.5">
          <Button
            size="sm"
            variant="outline"
            className="h-8 px-3 text-xs text-status-rose"
            disabled={!peek || !running}
            onClick={() => {
              if (conversationId) {
                stopSession.mutate();
                return;
              }
              if (peek) {
                stop.mutate({ projectId: peek.projectId, runId: peek.runId });
              }
            }}
          >
            {t("home.stop")}
          </Button>
          <Button
            size="sm"
            variant="docked"
            className="inline-flex h-8 items-center gap-1.5 px-3 text-xs"
            onClick={() => {
              if (!peek) {
                return;
              }
              openWork({
                projectId: peek.projectId,
                cardId: run?.cardId ?? shown?.run.cardId ?? null,
                conversationId,
              });
              onClose();
            }}
          >
            {t("missionControl.peek.openIn", {
              project: project?.displayName ?? work?.projectName ?? "",
            })}
            <ArrowUpRight className="size-3.5 shrink-0" aria-hidden />
          </Button>
        </div>
      </SheetContent>
    </Sheet>
  );
}
