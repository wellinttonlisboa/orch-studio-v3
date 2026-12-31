import { useNavigate } from "@tanstack/react-router";
import { useCallback } from "react";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { attentionSearch } from "@/domain/notifications/attentionSearch";
import { useUiStore } from "@/stores/uiStore";

/** Goes to where the person answers an attention item. */
export function useOpenAttentionItem(): (item: AttentionItem) => void {
  const navigate = useNavigate();
  const setActiveProjectId = useUiStore((state) => state.setActiveProjectId);
  return useCallback(
    (item) => {
      setActiveProjectId(item.projectId);
      if (item.cardId) {
        void navigate({
          to: "/board/$cardId",
          params: { cardId: item.cardId },
          search: attentionSearch(item),
        });
      } else {
        void navigate({ to: item.targetRoute });
      }
    },
    [navigate, setActiveProjectId],
  );
}
