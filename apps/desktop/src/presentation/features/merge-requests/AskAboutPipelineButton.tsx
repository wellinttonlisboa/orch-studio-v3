import { Bot } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import type { AskAgent } from "@/presentation/features/merge-requests/useAskAgent";

/** Asks the agent of the card to solve the pipeline that failed. */
export function AskAboutPipelineButton({ agent }: { agent: AskAgent }) {
  const { t } = useTranslation();
  return (
    <Button
      type="button"
      size="sm"
      variant="outline"
      disabled={agent.busy}
      onClick={() => agent.ask({ about: "pipeline" })}
      data-testid="ask-agent-pipeline"
    >
      <Bot aria-hidden />
      {t("mergeRequests.agent.ask")}
    </Button>
  );
}
