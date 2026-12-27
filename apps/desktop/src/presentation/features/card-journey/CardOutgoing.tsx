import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useBringCardBranch } from "@/application/useCases/mergeRequest/useBringCardBranch";
import { useCardChanges } from "@/application/useCases/mergeRequest/useCardChanges";
import { useSendCardChanges } from "@/application/useCases/mergeRequest/useSendCardChanges";
import { outgoingWork } from "@/domain/mergeRequest/cardChanges";
import { Button } from "@/presentation/components/ui/button";
import { SendChangesDialog } from "@/presentation/features/card-journey/SendChangesDialog";
import { SendFailure } from "@/presentation/features/card-journey/SendFailure";

type CardOutgoingProps = {
  projectId: string;
  cardId: string;
  /** Number of the merge request that is open. */
  number: number;
};

/** What the card has that its merge request does not. Nothing when the server has everything. */
export function CardOutgoing({ projectId, cardId, number }: CardOutgoingProps) {
  const { t } = useTranslation();
  const [reviewing, setReviewing] = useState(false);
  const changes = useCardChanges(projectId, cardId).data;
  const working = useCardLiveRun(projectId, cardId).data?.status === "running";
  const send = useSendCardChanges(projectId, cardId);
  const bring = useBringCardBranch(projectId, cardId);
  const work = changes ? outgoingWork(changes) : null;

  if (working) {
    return (
      <Box title={t("mergeRequests.outgoing.working.title")}>
        {t("mergeRequests.outgoing.working.text")}
      </Box>
    );
  }
  if (!changes || !work) {
    return null;
  }
  const count = work.kind === "bring" ? changes.commitsToBring : work.count;
  const actions = {
    bring: (
      <Button
        type="button"
        size="sm"
        variant="outline"
        disabled={bring.isPending}
        onClick={() => bring.mutate()}
        data-testid="card-bring"
      >
        {t("mergeRequests.outgoing.bring.action")}
      </Button>
    ),
    files: (
      <Button
        type="button"
        size="sm"
        onClick={() => setReviewing(true)}
        data-testid="card-review-and-send"
      >
        {t("mergeRequests.outgoing.files.action")}
      </Button>
    ),
    commits: (
      <Button
        type="button"
        size="sm"
        disabled={send.isPending}
        onClick={() => send.mutate({ commit: null, send: true })}
        data-testid="card-send"
      >
        {t(send.isPending ? "mergeRequests.open.sending" : "mergeRequests.outgoing.commits.action")}
      </Button>
    ),
  };
  return (
    <>
      <Box
        title={t(`mergeRequests.outgoing.${work.kind}.title`, { count })}
        actions={actions[work.kind]}
      >
        {t(`mergeRequests.outgoing.${work.kind}.text`)}
      </Box>
      {send.error ? (
        <SendFailure
          projectId={projectId}
          cardId={cardId}
          error={send.error}
          onAsked={send.reset}
        />
      ) : null}
      {reviewing ? (
        <SendChangesDialog
          projectId={projectId}
          cardId={cardId}
          number={number}
          changes={changes}
          onClose={() => setReviewing(false)}
        />
      ) : null}
    </>
  );
}

type BoxProps = { title: string; actions?: ReactNode; children: ReactNode };

function Box({ title, actions, children }: BoxProps) {
  return (
    <div
      className="space-y-2.5 rounded-[10px] border border-accent-brand/40 bg-accent-brand/8 p-3 text-[13px]"
      role="status"
      data-testid="card-outgoing"
    >
      <div>
        <p className="font-semibold">{title}</p>
        <p className="text-text-secondary">{children}</p>
      </div>
      {actions}
    </div>
  );
}
