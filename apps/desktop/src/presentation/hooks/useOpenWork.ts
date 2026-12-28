import { useNavigate } from "@tanstack/react-router";
import { useUiStore } from "@/stores/uiStore";

type Work = { projectId: string; cardId: string | null; conversationId: string | null };

/** Goes to the card or to the conversation that an agent works for. */
export function useOpenWork(): (work: Work) => void {
  const navigate = useNavigate();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  return ({ projectId, cardId, conversationId }) => {
    setActiveProjectId(projectId);
    if (cardId) {
      void navigate({ to: "/board/$cardId", params: { cardId } });
    } else if (conversationId) {
      void navigate({ to: "/sessions/$sessionId", params: { sessionId: conversationId } });
    }
  };
}
