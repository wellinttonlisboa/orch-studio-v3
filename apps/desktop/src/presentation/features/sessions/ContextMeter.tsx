import { useState } from "react";
import { useTranslation } from "react-i18next";
import { contextFilled, isNearlyFull } from "@/domain/agentRun/contextWindow";
import { Button } from "@/presentation/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { Ring } from "@/presentation/components/ui/ring";
import { ContextBreakdown } from "@/presentation/features/sessions/ContextBreakdown";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";
import { useFormats } from "@/presentation/hooks/useFormats";

/** How full the memory of the agent is, where the person writes. It opens what takes it. */
export function ContextMeter({ context }: { context: ConversationContext }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const [open, setOpen] = useState(false);
  const filled = contextFilled(context.now);
  const nearly = isNearlyFull(context.now);
  const shown = filled === null ? formats.compact(context.now.usedTokens) : formats.percent(filled);
  const { sumUp, handOff } = context;
  const closing = (action: () => void) => () => {
    setOpen(false);
    action();
  };
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          className={nearly ? "text-status-amber" : "text-text-secondary"}
          aria-label={t(
            filled === null ? "sessions.context.meterTokens" : "sessions.context.meter",
            { value: shown },
          )}
          data-testid="context-meter"
        >
          {filled === null ? null : <Ring filled={filled} tone={nearly ? "attention" : "normal"} />}
          <span className="tabular-nums">{shown}</span>
        </Button>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-[420px] max-w-[calc(100vw-2rem)] rounded-xl">
        <ContextBreakdown
          context={{
            ...context,
            sumUp: sumUp && closing(sumUp),
            handOff: closing(handOff),
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
