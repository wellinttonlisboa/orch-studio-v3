import { useTranslation } from "react-i18next";
import { contextFilled, isNearlyFull } from "@/domain/agentRun/contextWindow";
import { Meter } from "@/presentation/components/ui/meter";
import { Pane } from "@/presentation/components/ui/pane";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";
import { useFormats } from "@/presentation/hooks/useFormats";

/** How much more fits in the memory of the agent. */
export function ContextPane({ context }: { context: ConversationContext }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { usedTokens, sizeTokens } = context.now;
  const filled = contextFilled(context.now);
  return (
    <Pane title={t("sessions.context.title")} data-testid="context-pane">
      {filled === null || sizeTokens === null ? (
        <p className="text-[13px] text-text-secondary">
          {t("sessions.context.unknownSize", {
            used: formats.compact(usedTokens),
            cli: context.cliName,
          })}
        </p>
      ) : (
        <div className="space-y-2">
          <p className="flex items-baseline gap-1.5">
            <span className="text-xl font-bold tabular-nums">{formats.percent(filled)}</span>
            <span className="text-[12.5px] text-text-secondary">
              {t("sessions.context.usedOf", {
                used: formats.compact(usedTokens),
                size: formats.compact(sizeTokens),
              })}
            </span>
          </p>
          <Meter
            percent={filled * 100}
            tone={isNearlyFull(context.now) ? "attention" : "normal"}
            className="h-1.5"
          />
          <p className="text-[12.5px] text-text-secondary">
            {t("sessions.context.left", {
              left: formats.compact(Math.max(0, sizeTokens - usedTokens)),
              cli: context.cliName,
            })}
          </p>
        </div>
      )}
    </Pane>
  );
}
