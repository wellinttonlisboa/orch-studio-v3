import { useCardIssue } from "@/application/useCases/issue/useCardIssue";
import { useCardMergeRequest } from "@/application/useCases/mergeRequest/useCardMergeRequest";
import { useProjectHost } from "@/application/useCases/mergeRequest/useProjectHost";

/** How many things of other services a card has. */
export function useCardLinkCount(projectId: string, cardId: string): number {
  const host = useProjectHost(projectId).data;
  const signedIn = host !== undefined && host.signIn !== "missing";
  const mergeRequest = useCardMergeRequest(projectId, cardId, signedIn).data;
  const issue = useCardIssue(projectId, cardId).data;
  return [mergeRequest, issue].filter(Boolean).length;
}
