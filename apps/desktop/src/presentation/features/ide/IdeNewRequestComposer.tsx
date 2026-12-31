import { ArrowUp, Columns3, MessageSquare, Paperclip, Shield, Zap } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useDispatchRequest } from "@/application/useCases/requestQueue/useDispatchRequest";
import { usePreflightRequest } from "@/application/useCases/requestQueue/usePreflightRequest";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import type { RequestWorkType } from "@/domain/requestQueue/queuedRequest";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Textarea } from "@/presentation/components/ui/textarea";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";

const TYPES: { type: RequestWorkType; icon: typeof Columns3; title: string; hint: string }[] = [
  { type: "card", icon: Columns3, title: "ide.request.card", hint: "ide.request.cardHint" },
  { type: "chat", icon: MessageSquare, title: "ide.request.chat", hint: "ide.request.chatHint" },
  { type: "quick_task", icon: Zap, title: "ide.request.quick", hint: "ide.request.quickHint" },
];

export function IdeNewRequestComposer() {
  const { t } = useTranslation();
  const open = useIdeStore((s) => s.composerOpen);
  const workType = useIdeStore((s) => s.composerType);
  const openComposer = useIdeStore((s) => s.openComposer);
  const closeComposer = useIdeStore((s) => s.closeComposer);
  const { activeProject, activeProjectId } = useActiveProject();
  const agents = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const dispatch = useDispatchRequest();
  const preflight = usePreflightRequest(activeProjectId, workType, open);
  const openWork = useOpenWork();
  const cliName = useCliName();
  const [prompt, setPrompt] = useState("");
  const [failure, setFailure] = useState<unknown>(null);
  const provider = agents[0]?.kind ?? null;
  const chatBlocked = workType === "chat" && preflight.data && !preflight.data.ready;

  useEffect(() => {
    if (open) {
      setPrompt("");
      setFailure(null);
    }
  }, [open]);

  const send = () => {
    if (!activeProjectId || !provider || !prompt.trim() || chatBlocked) {
      return;
    }
    dispatch.mutate(
      {
        projectId: activeProjectId,
        workType,
        providerSlug: provider,
        prompt: prompt.trim(),
        choice: {
          modelId: PROVIDER_DEFAULT_MODEL_ID,
          reasoningEffort: "high",
          permissionCeiling: "approval_required",
          attachments: [],
        },
      },
      {
        onSuccess: (result) => {
          closeComposer();
          openWork({
            projectId: activeProjectId,
            cardId: result.cardId,
            conversationId: result.sessionId,
          });
        },
        onError: (error) => setFailure(error),
      },
    );
  };

  return (
    <Dialog open={open} onOpenChange={(next) => (next ? openComposer(workType) : closeComposer())}>
      <DialogContent
        className="max-w-[760px] gap-0 overflow-hidden bg-surface-elevated p-0 sm:max-w-[760px]"
        data-testid="ide-new-request-dialog"
        showCloseButton
        closeLabel={t("ui.dialog.close")}
        onKeyDown={(event) => {
          if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
            event.preventDefault();
            send();
          }
        }}
      >
        <div className="flex items-start justify-between border-b border-border-hairline px-5 py-3">
          <div>
            <DialogTitle className="text-[15px] font-semibold">{t("ide.request.new")}</DialogTitle>
            <DialogDescription className="text-[12px] text-text-muted">
              {t("ide.request.dispatch")}
            </DialogDescription>
          </div>
          <div className="mr-8 flex items-center gap-2 text-[11px] text-text-muted">
            <span>{t("ide.request.example")}</span>
            <kbd className="rounded border border-border-hairline px-1 font-mono text-[10px]">
              {t("ide.request.esc")}
            </kbd>
          </div>
        </div>
        <div className="px-8 pt-10 pb-6 text-center">
          <span className="mx-auto mb-4 grid size-10 place-items-center rounded-lg bg-accent-muted text-accent-brand">
            <MessageSquare className="size-5" aria-hidden />
          </span>
          <p className="text-[22px] font-semibold">{t("ide.request.heading")}</p>
          <p className="mt-1 text-[13px] text-text-muted">{t("ide.request.subtitle")}</p>
        </div>
        <div className="grid grid-cols-3 gap-2 px-6">
          {TYPES.map((item) => {
            const Icon = item.icon;
            const selected = workType === item.type;
            return (
              <button
                key={item.type}
                type="button"
                className={cn(
                  "rounded-lg border border-border-hairline p-3 text-left",
                  selected && "border-accent-brand bg-accent-muted",
                )}
                onClick={() => openComposer(item.type)}
              >
                <Icon className="mb-2 size-4 text-text-muted" aria-hidden />
                <p className="text-[13px] font-semibold">{t(item.title)}</p>
                <p className="mt-1 text-[11px] text-text-muted">{t(item.hint)}</p>
              </button>
            );
          })}
        </div>
        <div className="mx-6 mt-8 mb-3 rounded-xl border border-accent-brand/40 p-3">
          <Textarea
            value={prompt}
            onChange={(event) => setPrompt(event.target.value)}
            placeholder={t("ide.request.placeholder")}
            aria-label={t("ide.request.placeholder")}
            className="min-h-20 border-0 p-0 shadow-none"
          />
          <div className="mt-2 flex items-center justify-between gap-2">
            <div className="flex items-center gap-1.5 text-[11px] text-text-muted">
              <Paperclip className="size-3.5" aria-hidden />
              {activeProject ? (
                <span className="rounded-md border border-border-hairline px-1.5 py-0.5">
                  {activeProject.displayName}
                </span>
              ) : null}
              {TYPES.map((item) => (
                <button
                  key={item.type}
                  type="button"
                  className={cn(
                    "rounded-md px-1.5 py-0.5",
                    workType === item.type && "bg-accent-muted text-accent-brand",
                  )}
                  onClick={() => openComposer(item.type)}
                >
                  {t(item.title)}
                </button>
              ))}
            </div>
            <div className="flex items-center gap-2 text-[11px] text-text-muted">
              <span className="inline-flex items-center gap-1">
                <Shield className="size-3" aria-hidden />
                {t("ide.request.approval")}
              </span>
              <span>
                {provider ? cliName(provider) : t("ide.request.agent")} · {t("ide.request.high")}
              </span>
              <button
                type="button"
                aria-label={t("ide.request.send")}
                className="grid size-7 place-items-center rounded-full bg-accent-brand text-accent-brand-foreground"
                onClick={send}
              >
                <ArrowUp className="size-3.5" aria-hidden />
              </button>
            </div>
          </div>
        </div>
        {failure ? (
          <p className="px-6 pb-2 text-xs text-destructive" role="alert">
            <RequestErrorText error={failure} />
          </p>
        ) : null}
        <div className="flex items-center justify-between border-t border-border-hairline px-5 py-2 text-[11px] text-text-muted">
          <span>{t("ide.request.footer")}</span>
          <span>{t("ide.request.queue")}</span>
        </div>
      </DialogContent>
    </Dialog>
  );
}
