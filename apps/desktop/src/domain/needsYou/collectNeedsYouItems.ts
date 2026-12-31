import { waitingChecks } from "@/domain/doctor/healthFacts";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import type { NeedsYouSources } from "@/domain/needsYou/needsYouSources";

const ATTENTION_ALREADY_COUNTED = new Set(["pending_approval", "blocking_question"]);

function titleOf(cards: NeedsYouSources["cards"], cardId: string): string {
  return cards.find((card) => card.id === cardId)?.title ?? cardId;
}

/** Every waiting item, once, in the order the popover shows them. */
export function collectNeedsYouItems(sources: NeedsYouSources): NeedsYouItem[] {
  const health = waitingChecks(sources.checks).map(
    (check): NeedsYouItem => ({
      id: `health:${check.id}`,
      group: "health",
      checkId: check.id,
    }),
  );

  const pendingApprovals = sources.approvals.filter(
    (approval) => approval.required && approval.status === "pending",
  );
  const boardApprovals = pendingApprovals.map(
    (approval): NeedsYouItem => ({
      id: `board:approval:${approval.id}`,
      group: "board",
      cardId: approval.cardId,
      cardTitle: titleOf(sources.cards, approval.cardId),
      reason: "pending_approval",
    }),
  );

  const clarifications = sources.cards
    .filter((card) => card.needsYouReason === "unresolved_clarification")
    .map(
      (card): NeedsYouItem => ({
        id: `board:clarification:${card.id}`,
        group: "board",
        cardId: card.id,
        cardTitle: card.title,
        reason: "unresolved_clarification",
      }),
    );

  const blocking = sources.questions.filter(
    (question) => question.blocking && question.status === "open",
  );
  const conversations = blocking.map(
    (question): NeedsYouItem => ({
      id: `conversations:${question.id}`,
      group: "conversations",
      cardId: question.cardId,
      cardTitle: titleOf(sources.cards, question.cardId),
      questionId: question.id,
      prompt: question.prompt,
    }),
  );

  const attention = sources.attention
    .filter(
      (item) => item.acknowledgedAtUnixMs == null && !ATTENTION_ALREADY_COUNTED.has(item.kind),
    )
    .map(
      (item): NeedsYouItem => ({
        id: `attention:${item.id}`,
        group: "attention",
        item,
      }),
    );

  const permissions = sources.permissions.map(
    (approval): NeedsYouItem => ({
      id: `permissions:${approval.id}`,
      group: "permissions",
      approvalId: approval.id,
      target: approval.target,
    }),
  );

  const worktrees = (sources.worktreeAsks ?? []).map(
    (ask): NeedsYouItem => ({
      id: `worktree:${ask.cardId}`,
      group: "worktree",
      cardId: ask.cardId,
      cardTitle: titleOf(sources.cards, ask.cardId),
      path: ask.path,
      dirty: ask.dirty,
    }),
  );

  return [
    ...health,
    ...boardApprovals,
    ...clarifications,
    ...conversations,
    ...attention,
    ...permissions,
    ...worktrees,
  ];
}
