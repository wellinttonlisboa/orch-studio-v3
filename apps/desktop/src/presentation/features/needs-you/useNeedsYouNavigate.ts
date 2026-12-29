import { useNavigate } from "@tanstack/react-router";
import { useCallback } from "react";
import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";
import { useOpenAttentionItem } from "@/presentation/features/notifications/useOpenAttentionItem";

const BANNER = "approvals-banner";

function focusApprovalsBanner() {
  const banner = document.querySelector<HTMLElement>(`[data-testid="${BANNER}"]`);
  if (!banner) {
    return;
  }
  banner.scrollIntoView({ block: "nearest", behavior: "smooth" });
  banner.focus();
}

/** Opens the place that a Needs you destination names. */
export function useNeedsYouNavigate(): (destination: NeedsYouDestination) => void {
  const navigate = useNavigate();
  const openAttention = useOpenAttentionItem();
  return useCallback(
    (destination) => {
      switch (destination.type) {
        case "loading":
        case "none":
        case "choose":
          return;
        case "healthProblems":
          void navigate({ to: "/doctor", search: { highlight: "problems" } });
          return;
        case "healthCheck":
          void navigate({ to: "/doctor", search: { check: destination.checkId } });
          return;
        case "boardCard":
          void navigate({
            to: "/board/$cardId",
            params: { cardId: destination.cardId },
            search: destination.tab ? { tab: destination.tab } : {},
          });
          return;
        case "boardFocusYou":
          void navigate({ to: "/board", search: { focus: "you" } });
          return;
        case "attention":
          openAttention(destination.item);
          return;
        case "approvalsBanner":
          focusApprovalsBanner();
      }
    },
    [navigate, openAttention],
  );
}
