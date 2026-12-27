import { FoldVertical } from "lucide-react";
import { useTranslation } from "react-i18next";
import { type ContextShare, contextShares } from "@/domain/agentRun/contextWindow";
import { Button } from "@/presentation/components/ui/button";
import { Meter } from "@/presentation/components/ui/meter";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Lines that a person reads at a glance. */
const MOST = 4;

/** What takes the memory of the agent, and the way to give it room. */
export function ContextBreakdown({ context }: { context: ConversationContext }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { now, runs, turns, cliName, sumUp, handOff, ready } = context;
  const shares = contextShares(runs, MOST);
  const largest = shares.reduce((most, own) => Math.max(most, own.tokens), 1);
  const nameOf = (share: ContextShare) => {
    switch (share.kind) {
      case "message":
        return (
          turns.find((turn) => turn.runId === share.runId)?.question ??
          t("sessions.context.message")
        );
      case "others":
        return t("sessions.context.others", { count: share.count });
      default:
        return t(`sessions.context.${share.kind}`);
    }
  };
  return (
    <div className="space-y-3 text-[13px]" data-testid="context-breakdown">
      <div className="flex items-baseline gap-2">
        <h3 className="flex-1 text-sm font-semibold">{t("sessions.context.title")}</h3>
        <span className="text-text-secondary tabular-nums">
          {now.sizeTokens === null
            ? t("sessions.context.used", { used: formats.compact(now.usedTokens) })
            : t("sessions.context.usedOf", {
                used: formats.compact(now.usedTokens),
                size: formats.compact(now.sizeTokens),
              })}
        </span>
      </div>
      <p className="text-text-secondary">{t("sessions.context.text", { cli: cliName })}</p>
      {shares.length > 0 ? (
        <div className="space-y-1.5">
          <h4 className="font-semibold">{t("sessions.context.most")}</h4>
          <ul className="space-y-1.5">
            {shares.map((share) => (
              <li
                key={share.kind === "message" ? share.runId : share.kind}
                className="grid grid-cols-[minmax(0,1fr)_96px_64px] items-center gap-2.5"
              >
                <span className="truncate text-text-secondary" title={nameOf(share)}>
                  {nameOf(share)}
                </span>
                <Meter percent={(share.tokens / largest) * 100} className="h-1.5" />
                <span className="text-right tabular-nums">{formats.compact(share.tokens)}</span>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
      <div className="flex flex-wrap gap-2">
        {sumUp ? (
          <Button size="sm" variant="outline" disabled={!ready} onClick={sumUp}>
            <FoldVertical aria-hidden />
            {t("sessions.context.sumUp")}
          </Button>
        ) : null}
        <Button size="sm" variant="ghost" disabled={!ready} onClick={handOff}>
          {t("sessions.handOff.action")}
        </Button>
      </div>
    </div>
  );
}
