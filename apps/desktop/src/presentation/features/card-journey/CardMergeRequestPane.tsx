import { Link } from "@tanstack/react-router";
import { GitPullRequest } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardMergeRequest } from "@/application/useCases/mergeRequest/useCardMergeRequest";
import { useProjectHost } from "@/application/useCases/mergeRequest/useProjectHost";
import { HostErrorNotice, SignInNotice } from "@/presentation/components/common/HostAccessNotice";
import { MergeSteps } from "@/presentation/components/common/MergeSteps";
import { OpenPageButton } from "@/presentation/components/common/OpenPageButton";
import { PipelineMark } from "@/presentation/components/common/PipelineMark";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { Pane } from "@/presentation/components/ui/pane";
import { CardOutgoing } from "@/presentation/features/card-journey/CardOutgoing";
import { OpenMergeRequestDialog } from "@/presentation/features/card-journey/OpenMergeRequestDialog";

type CardMergeRequestPaneProps = { projectId: string; cardId: string };

/** The merge request that brings the branch of the card, or how to open one. */
export function CardMergeRequestPane({ projectId, cardId }: CardMergeRequestPaneProps) {
  const { t } = useTranslation();
  const [opening, setOpening] = useState(false);
  const host = useProjectHost(projectId);
  const signedIn = host.data !== undefined && host.data.signIn !== "missing";
  const { data: own, error } = useCardMergeRequest(projectId, cardId, signedIn);

  const content = () => {
    if (host.error) {
      return <HostErrorNotice error={host.error} onRetry={() => void host.refetch()} />;
    }
    if (host.data?.signIn === "missing") {
      return <SignInNotice host={host.data.name} />;
    }
    if (error || own === undefined) {
      return (
        <p className="text-[13px] text-text-secondary" role="status">
          {error ? <RequestErrorText error={error} /> : t("state.loading")}
        </p>
      );
    }
    if (own?.state === "open") {
      return (
        <div className="space-y-2.5 text-[13px]">
          <div className="flex items-start justify-between gap-2">
            <p className="min-w-0 font-medium break-words">{own.title}</p>
            <PipelineMark state={own.pipeline} />
          </div>
          <MergeSteps mergeRequest={own} onlyMissing />
          <div className="flex flex-wrap gap-2">
            <Button asChild size="sm" variant="outline">
              <Link to="/merge-requests/$number" params={{ number: own.number }}>
                {t("mergeRequests.seeCode")}
              </Link>
            </Button>
            <OpenPageButton page={own.page} label={t("mergeRequests.openThere")} />
          </div>
          <CardOutgoing projectId={projectId} cardId={cardId} number={own.number} />
        </div>
      );
    }
    return (
      <div className="space-y-2.5 text-[13px]">
        <p className="text-text-secondary">
          {own
            ? t(`mergeRequests.ofCard.${own.state}`, { number: own.number })
            : t("mergeRequests.ofCard.none")}
        </p>
        <div className="flex flex-wrap gap-2">
          <Button
            type="button"
            size="sm"
            variant={own ? "outline" : "default"}
            onClick={() => setOpening(true)}
            data-testid="card-open-merge-request"
          >
            <GitPullRequest aria-hidden />
            {t(own ? "mergeRequests.ofCard.openAnother" : "mergeRequests.ofCard.open")}
          </Button>
          {own ? <OpenPageButton page={own.page} label={t("mergeRequests.openThere")} /> : null}
        </div>
      </div>
    );
  };

  return (
    <Pane
      title={t("cardJourney.pane.mergeRequest")}
      aside={own ? `!${own.number}` : undefined}
      data-testid="card-merge-request"
    >
      {content()}
      {opening ? (
        <OpenMergeRequestDialog
          projectId={projectId}
          cardId={cardId}
          onClose={() => setOpening(false)}
        />
      ) : null}
    </Pane>
  );
}
