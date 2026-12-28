import { useTranslation } from "react-i18next";
import { useAnswerAgentRequest } from "@/application/useCases/agentRun/useAnswerAgentRequest";
import { useFollowedRun } from "@/application/useCases/agentRun/useFollowedRun";
import { waitsForPerson } from "@/domain/agentRun/agentRun";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { AgentRequestCard } from "@/presentation/components/agent-run/AgentRequestCard";
import { GoThere } from "@/presentation/features/projects/answers/GoThere";

/** What an agent asks in the middle of its work, as it shows in the run. */
export function RequestAnswer({ item, runId }: { item: AttentionItem; runId: string }) {
  const { t } = useTranslation();
  const output = useFollowedRun(item.projectId, runId);
  const answer = useAnswerAgentRequest(item.projectId, item.cardId ?? undefined);
  return (
    <>
      {output ? (
        output.items
          .filter(waitsForPerson)
          .map((own) => (
            <AgentRequestCard
              key={own.id}
              item={own}
              busy={answer.isPending}
              onAnswer={(given) => answer.mutate({ runId, itemId: own.id, answer: given })}
            />
          ))
      ) : (
        <p className="text-[13px]">{t("state.loading")}</p>
      )}
      <GoThere item={item} />
    </>
  );
}
