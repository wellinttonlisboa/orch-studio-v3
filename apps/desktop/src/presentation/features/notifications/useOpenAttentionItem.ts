import { useNavigate } from "@tanstack/react-router";
import { useCallback } from "react";
import type { AttentionItem } from "@/domain/notifications/attentionItem";

/** Goes to where the person answers an attention item. */
export function useOpenAttentionItem(): (item: AttentionItem) => void {
  const navigate = useNavigate();
  return useCallback(
    (item) => {
      if (item.cardId) {
        void navigate({
          to: "/board/$cardId",
          params: { cardId: item.cardId },
          search: item.targetTab ? { tab: item.targetTab } : {},
        });
      } else {
        void navigate({ to: item.targetRoute });
      }
    },
    [navigate],
  );
}
