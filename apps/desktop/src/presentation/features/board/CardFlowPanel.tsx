import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useUpdateCard } from "@/application/useCases/board/useUpdateCard";
import type { BoardCard } from "@/domain/board/card";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Textarea } from "@/presentation/components/ui/textarea";

export function CardFlowPanel({ projectId, card }: { projectId: string; card: BoardCard }) {
  const { t } = useTranslation();
  const { flow } = useGateways();
  const updateCard = useUpdateCard(projectId);
  const queryClient = useQueryClient();

  const gates = useQuery({
    queryKey: ["flow", "gates", projectId, card.id, flow.kind],
    queryFn: () => flow.evaluateGates(projectId, card.id),
  });

  const worktrees = useQuery({
    queryKey: ["flow", "worktrees", projectId, flow.kind],
    queryFn: () => flow.listWorktrees(projectId),
  });

  const createWorktree = useMutation({
    mutationFn: () => flow.createWorktree(projectId, card.id),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["flow", "worktrees", projectId] });
    },
  });

  const worktree = worktrees.data?.find((wt) => wt.cardId === card.id);

  return (
    <div className="mt-3 space-y-3 rounded-md border border-border/60 bg-surface-2/60 p-3">
      <p className="text-xs font-semibold text-text-secondary">{t("board.card.flow.title")}</p>
      <Textarea
        className="min-h-16 text-sm"
        defaultValue={card.description}
        placeholder={t("board.card.descriptionPlaceholder")}
        onBlur={(event) => {
          const description = event.target.value;
          if (description !== card.description) {
            void updateCard.mutateAsync({ cardId: card.id, title: card.title, description });
          }
        }}
      />
      {gates.data ? (
        <ul className="space-y-1 text-xs text-text-secondary">
          {gates.data.checks.map((check) => (
            <li key={check.id}>
              {t(check.messageCode)}
              {": "}
              {t(`flow.verdict.${check.verdict}`)}
            </li>
          ))}
        </ul>
      ) : null}
      <div className="flex flex-wrap gap-2">
        {worktree ? (
          <span className="text-xs text-text-secondary">
            {t("board.card.worktree.attached", { branch: worktree.branch })}
          </span>
        ) : (
          <Button
            type="button"
            size="xs"
            variant="outline"
            onClick={() => void createWorktree.mutateAsync()}
            disabled={createWorktree.isPending}
          >
            {t("board.card.worktree.create")}
          </Button>
        )}
      </div>
      <Input className="hidden" aria-hidden readOnly value={card.id} />
    </div>
  );
}
