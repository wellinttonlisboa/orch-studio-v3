import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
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
  const [description, setDescription] = useState(card.description);

  // Reset local draft when the selected card or its server description changes.
  useEffect(() => {
    setDescription(card.description);
    // biome-ignore lint/correctness/useExhaustiveDependencies: card.id selects a different card even when description text matches
  }, [card.id, card.description]);

  const invalidateFlow = () => queryClient.invalidateQueries({ queryKey: ["flow", projectId] });

  const gates = useQuery({
    queryKey: ["flow", "gates", projectId, card.id, flow.kind],
    queryFn: () => flow.evaluateGates(projectId, card.id),
  });

  const approvals = useQuery({
    queryKey: ["flow", "approvals", projectId, card.id, flow.kind],
    queryFn: () => flow.listApprovals(projectId, card.id),
  });

  const questions = useQuery({
    queryKey: ["flow", "questions", projectId, card.id, flow.kind],
    queryFn: () => flow.listQuestions(projectId, card.id),
  });

  const worktrees = useQuery({
    queryKey: ["flow", "worktrees", projectId, flow.kind],
    queryFn: () => flow.listWorktrees(projectId),
  });

  const createWorktree = useMutation({
    mutationFn: () => flow.createWorktree(projectId, card.id),
    onSuccess: async () => {
      await invalidateFlow();
    },
  });

  const removeWorktree = useMutation({
    mutationFn: (force: boolean) => flow.removeWorktree(projectId, card.id, force),
    onSuccess: async () => {
      await invalidateFlow();
    },
  });

  const decideApproval = useMutation({
    mutationFn: (input: { approvalId: string; decision: "approve" | "deny" }) =>
      flow.decideApproval(projectId, input.approvalId, input.decision),
    onSuccess: async () => {
      await invalidateFlow();
    },
  });

  const answerQuestion = useMutation({
    mutationFn: (input: { questionId: string; answer: string }) =>
      flow.answerQuestion(projectId, input.questionId, input.answer),
    onSuccess: async () => {
      await invalidateFlow();
    },
  });

  const dismissQuestion = useMutation({
    mutationFn: (questionId: string) => flow.dismissQuestion(projectId, questionId),
    onSuccess: async () => {
      await invalidateFlow();
    },
  });

  const worktree = worktrees.data?.find((wt) => wt.cardId === card.id);
  const pendingApprovals = approvals.data?.filter((item) => item.status === "pending") ?? [];
  const openQuestions = questions.data?.filter((item) => item.status === "open") ?? [];

  return (
    <div className="mt-3 space-y-3 rounded-md border border-border/60 bg-surface-2/60 p-3">
      <p className="text-xs font-semibold text-text-secondary">{t("board.card.flow.title")}</p>
      <Textarea
        className="min-h-16 text-sm"
        value={description}
        placeholder={t("board.card.descriptionPlaceholder")}
        onChange={(event) => setDescription(event.target.value)}
        onBlur={() => {
          if (description !== card.description) {
            updateCard.mutate({ cardId: card.id, title: card.title, description });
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
      {pendingApprovals.length > 0 ? (
        <div className="space-y-2">
          <p className="text-xs font-medium text-text-secondary">
            {t("board.card.flow.approvalsPending")}
          </p>
          {pendingApprovals.map((approval) => (
            <div key={approval.id} className="flex flex-wrap items-center gap-2 text-xs">
              <span className="text-text-secondary">{approval.scopeLabel}</span>
              <Button
                type="button"
                size="xs"
                variant="outline"
                disabled={decideApproval.isPending}
                onClick={() =>
                  decideApproval.mutate({ approvalId: approval.id, decision: "approve" })
                }
              >
                {t("board.card.flow.approve")}
              </Button>
              <Button
                type="button"
                size="xs"
                variant="ghost"
                disabled={decideApproval.isPending}
                onClick={() => decideApproval.mutate({ approvalId: approval.id, decision: "deny" })}
              >
                {t("board.card.flow.deny")}
              </Button>
            </div>
          ))}
        </div>
      ) : null}
      {openQuestions.length > 0 ? (
        <div className="space-y-2">
          <p className="text-xs font-medium text-text-secondary">
            {t("board.card.flow.questionsOpen")}
          </p>
          {openQuestions.map((question) => (
            <QuestionRow
              key={question.id}
              prompt={question.prompt}
              answerPending={answerQuestion.isPending}
              dismissPending={dismissQuestion.isPending}
              onAnswer={(answer) => answerQuestion.mutate({ questionId: question.id, answer })}
              onDismiss={() => dismissQuestion.mutate(question.id)}
              answerPlaceholder={t("board.card.flow.answerPlaceholder")}
              answerLabel={t("board.card.flow.answerSubmit")}
              dismissLabel={t("board.card.flow.dismiss")}
            />
          ))}
        </div>
      ) : null}
      <div className="flex flex-wrap gap-2">
        {worktree ? (
          <>
            <span className="text-xs text-text-secondary">
              {t("board.card.worktree.attached", { branch: worktree.branch })}
            </span>
            <Button
              type="button"
              size="xs"
              variant="outline"
              disabled={removeWorktree.isPending}
              onClick={() => removeWorktree.mutate(false)}
            >
              {t("board.card.worktree.remove")}
            </Button>
          </>
        ) : (
          <Button
            type="button"
            size="xs"
            variant="outline"
            onClick={() => createWorktree.mutate()}
            disabled={createWorktree.isPending}
          >
            {t("board.card.worktree.create")}
          </Button>
        )}
      </div>
      {updateCard.isError ? (
        <p className="text-xs text-destructive">{t("board.card.flow.updateError")}</p>
      ) : null}
    </div>
  );
}

function QuestionRow({
  prompt,
  answerPlaceholder,
  answerLabel,
  dismissLabel,
  answerPending,
  dismissPending,
  onAnswer,
  onDismiss,
}: {
  prompt: string;
  answerPlaceholder: string;
  answerLabel: string;
  dismissLabel: string;
  answerPending: boolean;
  dismissPending: boolean;
  onAnswer: (answer: string) => void;
  onDismiss: () => void;
}) {
  const [draft, setDraft] = useState("");
  return (
    <div className="space-y-1 rounded border border-border/40 p-2 text-xs">
      <p className="text-text-primary">{prompt}</p>
      <div className="flex flex-wrap gap-2">
        <Input
          className="h-8 flex-1 min-w-[8rem] text-xs"
          value={draft}
          placeholder={answerPlaceholder}
          onChange={(event) => setDraft(event.target.value)}
        />
        <Button
          type="button"
          size="xs"
          disabled={answerPending || draft.trim().length === 0}
          onClick={() => onAnswer(draft.trim())}
        >
          {answerLabel}
        </Button>
        <Button
          type="button"
          size="xs"
          variant="ghost"
          disabled={dismissPending}
          onClick={onDismiss}
        >
          {dismissLabel}
        </Button>
      </div>
    </div>
  );
}
