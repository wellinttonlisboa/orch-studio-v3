import {
  ArrowUp,
  Bot,
  ChevronDown,
  Columns3,
  GitBranch,
  MessageSquare,
  Paperclip,
  Shield,
  Zap,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProviderModelCatalog } from "@/application/useCases/agentProfile/useProviderModelCatalog";
import { useDispatchRequest } from "@/application/useCases/requestQueue/useDispatchRequest";
import { usePreflightRequest } from "@/application/useCases/requestQueue/usePreflightRequest";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useListedProjects } from "@/application/useCases/useListedProjects";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import type { RequestPermission, RequestWorkType } from "@/domain/requestQueue/queuedRequest";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Textarea } from "@/presentation/components/ui/textarea";
import { modelLabel } from "@/presentation/features/agents/modelLabel";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

const TYPES: { type: RequestWorkType; icon: typeof Columns3; title: string; hint: string }[] = [
  { type: "card", icon: Columns3, title: "ide.request.card", hint: "ide.request.cardHint" },
  { type: "chat", icon: MessageSquare, title: "ide.request.chat", hint: "ide.request.chatHint" },
  { type: "quick_task", icon: Zap, title: "ide.request.quick", hint: "ide.request.quickHint" },
];

const PERMISSIONS: RequestPermission[] = ["approval_required", "read_only", "workspace_write"];

function shortModelName(label: string, provider: string): string {
  const head = provider.split(" ")[0] ?? "";
  if (head && label.toLowerCase().startsWith(`${head.toLowerCase()} `)) {
    return label.slice(head.length + 1);
  }
  return label;
}

export function IdeNewRequestComposer() {
  const { t } = useTranslation();
  const open = useIdeStore((s) => s.composerOpen);
  const workType = useIdeStore((s) => s.composerType);
  const openComposer = useIdeStore((s) => s.openComposer);
  const closeComposer = useIdeStore((s) => s.closeComposer);
  const { activeProject, activeProjectId } = useActiveProject();
  const projects = useListedProjects().data ?? [];
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const agents = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const catalog = useProviderModelCatalog(open).data ?? [];
  const dispatch = useDispatchRequest();
  const preflight = usePreflightRequest(activeProjectId, workType, open);
  const openWork = useOpenWork();
  const cliName = useCliName();
  const [prompt, setPrompt] = useState("");
  const [failure, setFailure] = useState<unknown>(null);
  const [provider, setProvider] = useState<string | null>(null);
  const [modelId, setModelId] = useState(PROVIDER_DEFAULT_MODEL_ID);
  const [modelPicked, setModelPicked] = useState(false);
  const [permission, setPermission] = useState<RequestPermission>("approval_required");
  const chatBlocked = workType === "chat" && preflight.data && !preflight.data.ready;
  const chosenProvider = provider ?? agents[0]?.kind ?? null;
  const models = catalog.find((entry) => entry.providerId === chosenProvider)?.models ?? [];
  const chosenModel = modelPicked
    ? (models.find((model) => model.modelId === modelId) ?? models[0])
    : (models.find((model) => /opus/i.test(model.modelId) || /opus/i.test(model.label)) ??
      models.find((model) => model.modelId === modelId) ??
      models[0]);
  const providerName = chosenProvider ? cliName(chosenProvider) : t("ide.request.agent");
  const modelText = chosenModel
    ? shortModelName(modelLabel(chosenModel, t), providerName)
    : t("ide.request.agent");

  useEffect(() => {
    if (open) {
      setPrompt("");
      setFailure(null);
      setPermission("approval_required");
      setModelPicked(false);
      setModelId(PROVIDER_DEFAULT_MODEL_ID);
    }
  }, [open]);

  const send = () => {
    if (!activeProjectId || !chosenProvider || !prompt.trim() || chatBlocked) {
      return;
    }
    dispatch.mutate(
      {
        projectId: activeProjectId,
        workType,
        providerSlug: chosenProvider,
        prompt: prompt.trim(),
        choice: {
          modelId: chosenModel?.modelId ?? PROVIDER_DEFAULT_MODEL_ID,
          reasoningEffort: "high",
          permissionCeiling: permission,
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

  const projectChoices = useMemo(
    () => projects.map((project) => ({ id: project.id, name: project.displayName })),
    [projects],
  );

  return (
    <Dialog open={open} onOpenChange={(next) => (next ? openComposer(workType) : closeComposer())}>
      <DialogContent
        className="flex h-[min(820px,calc(100vh-36px))] max-w-[920px] flex-col gap-0 overflow-hidden bg-surface-elevated p-0 sm:max-w-[920px]"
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
        <div className="flex min-h-0 flex-1 flex-col">
          <div className="px-8 pt-8 pb-5 text-center">
            <span className="mx-auto mb-4 grid size-10 place-items-center rounded-lg bg-accent-muted text-accent-brand">
              <MessageSquare className="size-5" aria-hidden />
            </span>
            <p className="text-[22px] font-semibold">{t("ide.request.heading")}</p>
            <p className="mt-1 text-[13px] text-text-muted">{t("ide.request.subtitle")}</p>
          </div>
          <div className="grid grid-cols-3 gap-3 px-6">
            {TYPES.map((item) => {
              const Icon = item.icon;
              const selected = workType === item.type;
              return (
                <button
                  key={item.type}
                  type="button"
                  className={cn(
                    "min-h-[108px] rounded-lg border border-border-hairline p-3 text-left",
                    selected && "border-accent-brand bg-accent-muted",
                  )}
                  onClick={() => openComposer(item.type)}
                >
                  <Icon className="mb-2 size-4 text-text-muted" aria-hidden />
                  <p className="text-[13px] font-semibold">{t(item.title)}</p>
                  <p className="mt-1 text-[11px] leading-relaxed text-text-muted">{t(item.hint)}</p>
                </button>
              );
            })}
          </div>
          <div className="mx-6 mt-auto mb-3 flex min-h-[168px] flex-col rounded-xl border border-accent-brand/40 p-3">
            <Textarea
              value={prompt}
              onChange={(event) => setPrompt(event.target.value)}
              placeholder={t("ide.request.placeholder")}
              aria-label={t("ide.request.placeholder")}
              className="min-h-24 flex-1 border-0 p-0 shadow-none"
            />
            <div className="mt-2 flex items-center justify-between gap-2">
              <div className="flex items-center gap-1.5 text-[11px] text-text-muted">
                <button
                  type="button"
                  aria-label={t("ide.request.attach")}
                  className="grid size-7 place-items-center rounded-md border border-border-hairline"
                >
                  <Paperclip className="size-3.5" aria-hidden />
                </button>
                <Popover>
                  <PopoverTrigger asChild>
                    <button
                      type="button"
                      className="inline-flex h-7 items-center gap-1 rounded-md border border-border-hairline px-1.5"
                    >
                      <span className="grid size-4 place-items-center rounded bg-accent-brand text-[8px] font-bold text-accent-brand-foreground">
                        {(activeProject?.displayName ?? "").slice(0, 2).toUpperCase()}
                      </span>
                      {activeProject?.displayName}
                      <ChevronDown className="size-3" aria-hidden />
                    </button>
                  </PopoverTrigger>
                  <PopoverContent className="w-56 p-0" align="start">
                    <Command>
                      <CommandInput placeholder={t("ide.request.project")} />
                      <CommandList>
                        <CommandEmpty>{t("ide.filters.empty")}</CommandEmpty>
                        {projectChoices.map((project) => (
                          <CommandItem
                            key={project.id}
                            value={project.name}
                            onSelect={() => setActiveProjectId(project.id)}
                          >
                            {project.name}
                          </CommandItem>
                        ))}
                      </CommandList>
                    </Command>
                  </PopoverContent>
                </Popover>
                <div className="inline-flex h-7 items-center rounded-md border border-border-hairline p-0.5">
                  {TYPES.map((item) => (
                    <button
                      key={item.type}
                      type="button"
                      className={cn(
                        "rounded px-1.5 py-0.5",
                        workType === item.type && "bg-accent-muted text-accent-brand",
                      )}
                      onClick={() => openComposer(item.type)}
                    >
                      {t(item.title)}
                    </button>
                  ))}
                </div>
              </div>
              <div className="flex items-center gap-1.5 text-[11px] text-text-muted">
                <Popover>
                  <PopoverTrigger asChild>
                    <button
                      type="button"
                      className="inline-flex h-7 items-center gap-1 rounded-md border border-border-hairline px-1.5"
                    >
                      <Shield className="size-3" aria-hidden />
                      {t(`ide.request.permission.${permission}`)}
                      <ChevronDown className="size-3" aria-hidden />
                    </button>
                  </PopoverTrigger>
                  <PopoverContent className="w-52 p-0" align="end">
                    <Command>
                      <CommandList>
                        {PERMISSIONS.map((value) => (
                          <CommandItem
                            key={value}
                            value={value}
                            onSelect={() => setPermission(value)}
                          >
                            {t(`ide.request.permission.${value}`)}
                          </CommandItem>
                        ))}
                      </CommandList>
                    </Command>
                  </PopoverContent>
                </Popover>
                <Popover>
                  <PopoverTrigger asChild>
                    <button
                      type="button"
                      className="inline-flex h-7 items-center gap-1 rounded-md border border-border-hairline px-1.5"
                    >
                      <Bot className="size-3" aria-hidden />
                      {t("ide.request.model", {
                        provider: providerName,
                        model: modelText,
                        effort: t("ide.request.high"),
                      })}
                      <ChevronDown className="size-3" aria-hidden />
                    </button>
                  </PopoverTrigger>
                  <PopoverContent className="w-64 p-0" align="end">
                    <Command>
                      <CommandInput placeholder={t("ide.request.modelSearch")} />
                      <CommandList>
                        <CommandEmpty>{t("ide.filters.empty")}</CommandEmpty>
                        {agents.map((agent) => (
                          <CommandItem
                            key={agent.kind}
                            value={agent.displayName}
                            onSelect={() => {
                              setProvider(agent.kind);
                              setModelId(PROVIDER_DEFAULT_MODEL_ID);
                              setModelPicked(false);
                            }}
                          >
                            {agent.displayName}
                          </CommandItem>
                        ))}
                        {models.map((model) => (
                          <CommandItem
                            key={model.modelId}
                            value={model.label}
                            onSelect={() => {
                              setModelId(model.modelId);
                              setModelPicked(true);
                            }}
                          >
                            {modelLabel(model, t)}
                          </CommandItem>
                        ))}
                      </CommandList>
                    </Command>
                  </PopoverContent>
                </Popover>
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
        </div>
        {failure ? (
          <p className="px-6 pb-2 text-xs text-destructive" role="alert">
            <RequestErrorText error={failure} />
          </p>
        ) : null}
        <div className="flex items-center justify-between border-t border-border-hairline px-5 py-2 text-[11px] text-text-muted">
          <span className="inline-flex items-center gap-1">
            <GitBranch className="size-3" aria-hidden />
            {t("ide.request.footer", {
              type: t(
                workType === "card"
                  ? "ide.request.card"
                  : workType === "quick_task"
                    ? "ide.request.quick"
                    : "ide.request.chat",
              ),
              project: activeProject?.displayName ?? "",
            })}
          </span>
          <span>{t("ide.request.queue")}</span>
        </div>
      </DialogContent>
    </Dialog>
  );
}
