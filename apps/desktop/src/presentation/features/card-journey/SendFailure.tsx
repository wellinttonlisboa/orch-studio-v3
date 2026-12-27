import { Bot } from "lucide-react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { useAskAgentAboutCommit } from "@/application/useCases/mergeRequest/useAskAgentAboutCommit";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";

type SendFailureProps = {
  projectId: string;
  cardId: string;
  error: unknown;
  /** The agent began to solve it. */
  onAsked: () => void;
};

/** Why a commit or a branch did not go. The agent can solve what a check refused. */
export function SendFailure({ projectId, cardId, error, onAsked }: SendFailureProps) {
  const { t } = useTranslation();
  const ask = useAskAgentAboutCommit(projectId, cardId);
  const body = error instanceof HttpRequestError ? error.body : null;
  if (body?.code !== "merge_request.commit_refused") {
    return (
      <p className="text-[13px] break-words text-destructive" role="alert">
        <RequestErrorText error={error} />
      </p>
    );
  }
  const output = body.subject ?? "";
  return (
    <div
      className="space-y-2.5 rounded-[10px] border border-status-rose/35 bg-status-rose/8 p-3"
      role="alert"
    >
      <p className="text-[13px] font-semibold">{t("mergeRequests.refused.title")}</p>
      {output ? (
        <pre className="max-h-32 overflow-auto font-mono text-xs whitespace-pre-wrap text-text-secondary">
          {output}
        </pre>
      ) : null}
      <Button
        type="button"
        size="sm"
        variant="outline"
        disabled={ask.isPending}
        onClick={() => ask.mutate(output, { onSuccess: onAsked })}
        data-testid="ask-agent-commit"
      >
        <Bot aria-hidden />
        {t("mergeRequests.agent.ask")}
      </Button>
    </div>
  );
}
