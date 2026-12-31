import { ChevronDown, Sparkles } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useProviderModelCatalog } from "@/application/useCases/agentProfile/useProviderModelCatalog";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { PROVIDER_DEFAULT_MODEL_ID } from "@/domain/agentProfile/providerModelCatalog";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { modelLabel } from "@/presentation/features/agents/modelLabel";
import { useCliName } from "@/presentation/hooks/useCliName";

type ChatModelSelectProps = {
  provider: string;
  modelId: string;
  effort: string;
  onProvider: (slug: string) => void;
  onModel: (modelId: string) => void;
  onEffort: (effort: string) => void;
};

/** Provider, model, and effort. Never a native select. */
export function ChatModelSelect({
  provider,
  modelId,
  effort,
  onProvider,
  onModel,
  onEffort,
}: ChatModelSelectProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const agents = useDetectedAgents().data?.agents ?? [];
  const catalog = useProviderModelCatalog().data ?? [];
  const models = catalog.find((own) => own.providerId === provider)?.models ?? [];
  const model = models.find((own) => own.modelId === modelId);
  const efforts = model?.supportedReasoningEfforts ?? ["high"];
  return (
    <Popover>
      <PopoverTrigger asChild>
        <button
          type="button"
          className="inline-flex h-[22px] items-center gap-1 rounded-[5px] border border-border-subtle bg-surface-elevated px-1.5 text-[10.5px] font-semibold text-text-primary"
          data-testid="chat-ide-model"
        >
          <Sparkles className="size-2.5" aria-hidden />
          {t("chatIde.model", {
            provider: cliName(provider),
            model: model ? modelLabel(model, t) : t("agentProfiles.model.providerDefault"),
            effort: effort === "high" || !effort ? t("ide.request.high") : effort,
          })}
          <ChevronDown className="size-2.5" aria-hidden />
        </button>
      </PopoverTrigger>
      <PopoverContent className="w-64 p-0" align="start">
        <Command>
          <CommandInput placeholder={t("chatIde.modelSearch")} />
          <CommandList>
            <CommandEmpty>{t("ide.filters.empty")}</CommandEmpty>
            {agents.map((agent) => (
              <CommandItem
                key={agent.kind}
                value={agent.displayName}
                onSelect={() => {
                  onProvider(agent.kind);
                  onModel(PROVIDER_DEFAULT_MODEL_ID);
                }}
              >
                {agent.displayName}
              </CommandItem>
            ))}
            {models.map((own) => (
              <CommandItem
                key={own.modelId}
                value={own.label}
                onSelect={() => onModel(own.modelId)}
              >
                {modelLabel(own, t)}
              </CommandItem>
            ))}
            {efforts.map((own) => (
              <CommandItem key={own} value={own} onSelect={() => onEffort(own)}>
                {own}
              </CommandItem>
            ))}
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
