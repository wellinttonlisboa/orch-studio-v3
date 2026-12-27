import { useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useDeleteCard } from "@/application/useCases/board/useDeleteCard";
import { useCreateCardFromIssue } from "@/application/useCases/issue/useCreateCardFromIssue";
import type { IssueSummary } from "@/domain/issue/issue";

/** Turns an issue into a card with one click, and offers to open it or to undo. */
export function useTurnIntoCard(projectId: string) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const create = useCreateCardFromIssue(projectId);
  const undo = useDeleteCard(projectId);
  const turn = async ({ number, title }: IssueSummary) => {
    let cardId: string;
    try {
      cardId = await create.mutateAsync(number);
    } catch {
      // The mutation already told why.
      return;
    }
    toast.success(t("issues.card.turned", { number }), {
      description: title,
      cancel: { label: t("settings.undo"), onClick: () => undo.mutate(cardId) },
      action: {
        label: t("issues.card.open"),
        onClick: () => void navigate({ to: "/board/$cardId", params: { cardId } }),
      },
    });
  };
  return { turn: (issue: IssueSummary) => void turn(issue), busy: create.isPending };
}
