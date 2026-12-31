import { useTranslation } from "react-i18next";
import type { ContextWindow } from "@/domain/agentRun/contextWindow";
import { contextFilled } from "@/domain/agentRun/contextWindow";
import { compactTokens } from "@/domain/chatIde/chatTranscript";
import { Ring } from "@/presentation/components/ui/ring";
import { cn } from "@/presentation/lib/cn";

type ChatContextMeterProps = {
  context: ContextWindow | null;
  compact?: boolean;
};

/** How much of the model window is taken. */
export function ChatContextMeter({ context, compact = false }: ChatContextMeterProps) {
  const { t } = useTranslation();
  const filled = context ? contextFilled(context) : null;
  const percent = filled === null ? null : Math.round(filled * 100);
  const used = context ? compactTokens(context.usedTokens) : t("ide.usage.unknown");
  const size =
    context?.sizeTokens !== null && context?.sizeTokens !== undefined
      ? compactTokens(context.sizeTokens)
      : t("ide.usage.unknown");
  const label =
    percent === null
      ? compact
        ? used
        : `${used}/${size}`
      : compact
        ? t("chatIde.contextShort", { percent })
        : t("chatIde.context", { percent, used, size });
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1.5 rounded-full border border-border-hairline bg-surface-docked font-mono text-[10.5px] text-text-muted",
        compact ? "px-1.5 py-px" : "px-2 py-0.5",
      )}
      data-testid="chat-ide-context"
    >
      <Ring filled={filled ?? 0} className="size-[13px]" />
      {label}
    </span>
  );
}
