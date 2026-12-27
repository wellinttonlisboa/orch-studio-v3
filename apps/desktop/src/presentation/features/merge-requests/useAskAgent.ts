import { useNavigate } from "@tanstack/react-router";
import { useAskAgentAboutMergeRequest } from "@/application/useCases/mergeRequest/useAskAgentAboutMergeRequest";
import type { AgentRequest, MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";

export type AskAgent = { ask: (request: AgentRequest) => void; busy: boolean };

/** Asks the agent of the card and goes to where it works. Null for one without a card. */
export function useAskAgent(
  projectId: string,
  mergeRequest: MergeRequestSummary | undefined,
): AskAgent | null {
  const navigate = useNavigate();
  const { mutate, isPending } = useAskAgentAboutMergeRequest(projectId);
  const card = mergeRequest?.card;
  if (!card || mergeRequest.state !== "open" || card.stage === "done") {
    return null;
  }
  const params = { cardId: card.id };
  return {
    busy: isPending,
    ask: (request) =>
      mutate(
        { number: mergeRequest.number, cardId: card.id, request },
        {
          onSuccess: () => void navigate({ to: "/board/$cardId", params, search: { tab: "live" } }),
        },
      ),
  };
}
