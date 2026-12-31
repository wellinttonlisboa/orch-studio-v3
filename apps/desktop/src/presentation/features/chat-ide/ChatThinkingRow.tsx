import { ChevronDown, ChevronRight, Sparkles } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem } from "@/domain/agentRun/agentRun";
import { thoughtSummary, toolSeconds } from "@/domain/chatIde/chatTranscript";
import { Button } from "@/presentation/components/ui/button";
import { chatDurationLabel } from "@/presentation/features/chat-ide/chatDurationLabel";

type ChatThinkingRowProps = {
  item: AgentItem;
  steps: number;
};

/** Thinking, collapsed by default. */
export function ChatThinkingRow({ item, steps }: ChatThinkingRowProps) {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(false);
  const text = item.kind.type === "reasoning" ? item.kind.text : "";
  const seconds = toolSeconds(item);
  const title =
    seconds === null
      ? t("chatIde.thinking")
      : t("chatIde.thought", { duration: chatDurationLabel(seconds, i18n.language) });
  return (
    <div
      className="rounded-md border border-border-hairline bg-surface-canvas px-2 py-1 text-[11px] text-text-muted"
      data-testid="chat-ide-thought"
    >
      <Button
        type="button"
        variant="ghost"
        className="h-auto w-full justify-between gap-2 px-0 py-0 text-[11px] font-normal text-text-muted hover:bg-transparent"
        aria-expanded={open}
        aria-label={t("chatIde.thinkingOpen")}
        onClick={() => setOpen((own) => !own)}
      >
        <span className="flex min-w-0 items-center gap-1.5">
          {open ? (
            <ChevronDown className="size-3" aria-hidden />
          ) : (
            <ChevronRight className="size-3" aria-hidden />
          )}
          <Sparkles className="size-3" aria-hidden />
          <span className="truncate">
            <strong className="text-text-primary">{title}</strong>
            {thoughtSummary(text) ? ` · ${thoughtSummary(text)}` : ""}
          </span>
        </span>
        <span className="shrink-0 font-mono text-[10px] text-text-faint">
          {t("chatIde.steps", { count: steps })}
        </span>
      </Button>
      {open ? <p className="mt-1 whitespace-pre-wrap px-5 text-[11px]">{text}</p> : null}
    </div>
  );
}
