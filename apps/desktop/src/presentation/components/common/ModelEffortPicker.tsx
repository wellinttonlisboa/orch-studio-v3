import { Check, ChevronDown, Plus, Sparkles, Star } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProviderModelCatalog } from "@/application/useCases/agentProfile/useProviderModelCatalog";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import type { PlanLimits } from "@/domain/usage/planLimits";
import { CliLogo } from "@/presentation/components/CliLogo";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Switch } from "@/presentation/components/ui/switch";
import { modelLabel } from "@/presentation/features/agents/modelLabel";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";

type ModelEffortPickerProps = {
  provider: string | null;
  modelId: string | null;
  effort: string | null;
  onProvider: (slug: string) => void;
  onModel: (modelId: string) => void;
  onEffort: (effort: string) => void;
  density?: "compact" | "full";
  workTypeChat?: boolean;
};

function peakOf(plan: PlanLimits | undefined): number {
  if (!plan?.windows.length || plan.state !== "known") {
    return 0;
  }
  return plan.windows.reduce((best, own) => Math.max(best, own.usedPercent), 0);
}

function weekOf(plan: PlanLimits | undefined) {
  return plan?.windows.find((own) => own.kind === "week" || own.kind === "week_of_model");
}

function ModelPlanUsage({ provider }: { provider: string | null }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { limits } = usePlanLimits(true);
  const plan = (limits.data ?? []).find((own) => own.provider === provider);
  const week = weekOf(plan);
  if (week) {
    return (
      <div>
        <div className="mb-1 flex items-center justify-between text-[11px]">
          <span>
            {t("missionControl.request.planWeekName", {
              plan: plan?.plan ?? cliName(provider ?? ""),
            })}
          </span>
          <span className="font-semibold text-status-amber">
            {t("missionControl.request.planUsed", {
              percent: Math.round(week.usedPercent),
            })}
          </span>
        </div>
        <div className="h-1.5 overflow-hidden rounded-full bg-surface-docked">
          <div
            className="h-full rounded-full bg-status-amber"
            style={{ width: `${Math.min(week.usedPercent, 100)}%` }}
          />
        </div>
        <p className="mt-1 text-[10.5px] text-text-muted">
          {t("missionControl.request.autoQueueNote")}
        </p>
      </div>
    );
  }
  if (peakOf(plan) > 0) {
    return (
      <p className="text-[11px] text-text-muted">
        {t("missionControl.request.planUsed", { percent: Math.round(peakOf(plan)) })}
      </p>
    );
  }
  return null;
}

/** Shared provider, model, and effort picker. Never a native select. */
export function ModelEffortPicker({
  provider,
  modelId,
  effort,
  onProvider,
  onModel,
  onEffort,
  density = "compact",
  workTypeChat = true,
}: ModelEffortPickerProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const agents = useDetectedAgents().data?.agents.filter((own) => own.installed) ?? [];
  const catalog = useProviderModelCatalog().data ?? [];
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const [favorites, setFavorites] = useState<string[]>([]);
  const models = catalog.find((own) => own.providerId === provider)?.models ?? [];
  const chosen = models.find((own) => own.modelId === modelId) ?? models[0];
  const efforts = chosen?.supportedReasoningEfforts ?? [];
  const filtered = useMemo(() => {
    const needle = search.trim().toLowerCase();
    if (!needle) {
      return models;
    }
    return models.filter(
      (own) =>
        own.label.toLowerCase().includes(needle) || own.modelId.toLowerCase().includes(needle),
    );
  }, [models, search]);
  useEffect(() => {
    if (!open) {
      return;
    }
    const onKey = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey)) {
        return;
      }
      const index = Number(event.key) - 1;
      const model = filtered[index];
      if (index >= 0 && index < 9 && model) {
        event.preventDefault();
        onModel(model.modelId);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [filtered, onModel, open]);
  const modelText =
    chosen?.modelId === PROVIDER_DEFAULT_MODEL_ID
      ? t("missionControl.request.defaultModel")
      : chosen
        ? modelLabel(chosen, t)
        : t("agentProfiles.model.providerDefault");
  const effortText = effort
    ? t(`missionControl.request.effort.${effort}`, { defaultValue: effort })
    : "";
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        {density === "compact" ? (
          <button
            type="button"
            className="inline-flex h-[22px] items-center gap-1 rounded-[5px] border border-border-subtle bg-surface-elevated px-1.5 text-[10.5px] font-semibold text-text-primary"
            data-testid="chat-ide-model"
          >
            <Sparkles className="size-2.5" aria-hidden />
            {t("chatIde.model", {
              provider: provider ? cliName(provider) : "",
              model: modelText,
              effort: effort === "high" || !effort ? t("ide.request.high") : effort,
            })}
            <ChevronDown className="size-2.5" aria-hidden />
          </button>
        ) : (
          <button
            type="button"
            className="inline-flex h-8 max-w-[16rem] items-center gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated px-2 text-xs font-medium"
            aria-label={t("missionControl.request.agent")}
            data-testid="request-model"
          >
            {provider ? <CliLogo slug={provider} className="size-4" /> : null}
            <span className="truncate">
              {[provider ? cliName(provider) : "", modelText, effortText]
                .filter(Boolean)
                .join(" · ")}
            </span>
            <ChevronDown className="size-3 shrink-0 text-text-muted" aria-hidden />
          </button>
        )}
      </PopoverTrigger>
      <PopoverContent
        align={density === "compact" ? "start" : "end"}
        side={density === "compact" ? "bottom" : "top"}
        className="flex w-[36rem] flex-col overflow-hidden rounded-xl border-border-subtle p-0"
      >
        <div className="flex min-h-0">
          <div className="flex w-12 shrink-0 flex-col items-center gap-1 border-r border-border-hairline py-2">
            <button
              type="button"
              className="grid size-8 place-items-center rounded-md text-text-muted hover:bg-surface-interactive"
              aria-label={t("missionControl.request.favorites")}
              onClick={() => {
                if (!provider) {
                  return;
                }
                setFavorites((own) =>
                  own.includes(provider) ? own.filter((id) => id !== provider) : [...own, provider],
                );
              }}
            >
              <Star
                className={cn("size-4", provider && favorites.includes(provider) && "fill-current")}
                aria-hidden
              />
            </button>
            {agents.map((agent) => (
              <button
                key={agent.kind}
                type="button"
                className={cn(
                  "grid size-8 place-items-center rounded-md",
                  provider === agent.kind
                    ? "bg-accent-muted ring-1 ring-accent-brand"
                    : "hover:bg-surface-interactive",
                )}
                aria-label={cliName(agent.kind)}
                onClick={() => {
                  onProvider(agent.kind);
                  onModel(PROVIDER_DEFAULT_MODEL_ID);
                }}
              >
                <CliLogo slug={agent.kind} className="size-5" />
              </button>
            ))}
            <button
              type="button"
              className="mt-auto grid size-8 place-items-center rounded-md text-text-muted hover:bg-surface-interactive"
              aria-label={t("missionControl.request.addAgent")}
            >
              <Plus className="size-4" aria-hidden />
            </button>
          </div>
          <div className="min-w-0 flex-1 border-r border-border-hairline">
            <Command shouldFilter={false}>
              <CommandInput
                value={search}
                onValueChange={setSearch}
                placeholder={t("chatIde.modelSearch")}
                aria-label={t("chatIde.modelSearch")}
              />
              {provider ? (
                <p className="flex items-center justify-between px-3 pt-2 text-[11px] text-text-muted">
                  <span className="font-medium text-text-secondary">{cliName(provider)}</span>
                  <span>{t("missionControl.request.modelCount", { count: models.length })}</span>
                </p>
              ) : null}
              <CommandList>
                <CommandEmpty>{t("missionControl.request.noModel")}</CommandEmpty>
                <div className="max-h-64 overflow-auto p-1">
                  {filtered.map((model, index) => {
                    const selected = model.modelId === (chosen?.modelId ?? modelId);
                    const label =
                      model.modelId === PROVIDER_DEFAULT_MODEL_ID
                        ? t("missionControl.request.defaultModel")
                        : modelLabel(model, t);
                    return (
                      <CommandItem
                        key={model.modelId}
                        value={model.modelId}
                        className={cn(
                          "flex items-center gap-2 rounded-lg px-2.5 py-2 text-xs",
                          selected && "bg-accent-muted",
                        )}
                        onSelect={() => onModel(model.modelId)}
                      >
                        {provider ? <CliLogo slug={provider} className="size-5" /> : null}
                        <span className="min-w-0 flex-1">
                          <span className="block truncate font-semibold">{label}</span>
                          {model.modelId === PROVIDER_DEFAULT_MODEL_ID ? (
                            <span className="block truncate text-[11px] text-text-muted">
                              {t("missionControl.request.defaultHint", {
                                agent: provider ? cliName(provider) : "",
                              })}
                            </span>
                          ) : null}
                        </span>
                        {selected ? (
                          <Check className="size-3.5 text-accent-brand-bright" aria-hidden />
                        ) : null}
                        {index < 9 ? (
                          <kbd className="rounded border border-border-hairline px-1 text-[10px] text-text-muted">
                            {t("missionControl.request.modelShortcut", { n: index + 1 })}
                          </kbd>
                        ) : null}
                      </CommandItem>
                    );
                  })}
                </div>
              </CommandList>
            </Command>
          </div>
          <div className="w-52 shrink-0 space-y-3 p-3">
            <div>
              <div className="mb-1.5 flex items-center justify-between text-[11px] text-text-muted">
                <span>{t("missionControl.request.effort")}</span>
                <span>{modelText}</span>
              </div>
              <div className="space-y-0.5">
                {efforts.map((own) => (
                  <button
                    key={own}
                    type="button"
                    className={cn(
                      "flex w-full items-center justify-between rounded-md px-2 py-1 text-xs",
                      effort === own
                        ? "bg-accent-muted font-semibold"
                        : "hover:bg-surface-interactive",
                    )}
                    onClick={() => onEffort(own)}
                  >
                    {t(`missionControl.request.effort.${own}`)}
                    {effort === own ? (
                      <Check className="size-3.5 text-accent-brand-bright" aria-hidden />
                    ) : null}
                  </button>
                ))}
              </div>
            </div>
            <div className="flex items-center justify-between text-xs">
              <span>
                <span className="block font-medium">{t("missionControl.request.context")}</span>
                <span className="text-[11px] text-text-muted">
                  {t("missionControl.request.managedByCli")}
                </span>
              </span>
              <span className="text-text-muted">{t("missionControl.request.contextDefault")}</span>
            </div>
            <div className="flex items-center justify-between text-xs">
              <span>
                <span className="block font-medium">{t("missionControl.request.thinking")}</span>
                <span className="text-[11px] text-text-muted">
                  {t("missionControl.request.managedByCli")}
                </span>
              </span>
              <Switch checked={false} disabled aria-label={t("missionControl.request.thinking")} />
            </div>
            {density === "full" ? <ModelPlanUsage provider={provider} /> : null}
          </div>
        </div>
        {density === "full" ? (
          <div className="border-t border-border-hairline px-3 py-2 text-[11px] text-text-muted">
            {workTypeChat
              ? t("missionControl.request.isolatedWorktree")
              : t("missionControl.request.projectFolder")}
          </div>
        ) : null}
      </PopoverContent>
    </Popover>
  );
}
