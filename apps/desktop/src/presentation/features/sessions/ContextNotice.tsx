import { TriangleAlert, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { isNearlyFull } from "@/domain/agentRun/contextWindow";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Says once that the memory of the agent is nearly full. It says it again after it had room. */
export function ContextNotice({ context }: { context: ConversationContext }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const nearly = isNearlyFull(context.now);
  const [dismissed, setDismissed] = useState(false);
  if (dismissed && !nearly) {
    setDismissed(false);
  }
  const { usedTokens, sizeTokens } = context.now;
  if (!nearly || dismissed || sizeTokens === null) {
    return null;
  }
  const left = formats.compact(Math.max(0, sizeTokens - usedTokens));
  return (
    <Notice
      icon={TriangleAlert}
      tone="you"
      role="status"
      title={t("sessions.context.nearlyTitle")}
      data-testid="context-notice"
      actions={
        <>
          {context.sumUp ? (
            <Button size="sm" variant="outline" disabled={!context.ready} onClick={context.sumUp}>
              {t("sessions.context.sumUp")}
            </Button>
          ) : (
            <Button size="sm" variant="outline" disabled={!context.ready} onClick={context.handOff}>
              {t("sessions.handOff.action")}
            </Button>
          )}
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label={t("common.close")}
            onClick={() => setDismissed(true)}
          >
            <X aria-hidden />
          </Button>
        </>
      }
    >
      {t(context.sumUp ? "sessions.context.nearlyText" : "sessions.context.nearlyAlone", {
        left,
        cli: context.cliName,
      })}
    </Notice>
  );
}
