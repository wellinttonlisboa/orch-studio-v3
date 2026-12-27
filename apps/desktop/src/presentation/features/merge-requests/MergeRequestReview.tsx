import { Link } from "@tanstack/react-router";
import { ArrowLeft, Bot } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useMergeRequest } from "@/application/useCases/mergeRequest/useMergeRequest";
import { useMergeRequestCode } from "@/application/useCases/mergeRequest/useMergeRequestCode";
import { OpenPageButton } from "@/presentation/components/common/OpenPageButton";
import { PipelineMark } from "@/presentation/components/common/PipelineMark";
import { UnreadNotice } from "@/presentation/components/common/UnreadNotice";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { FailedPipeline } from "@/presentation/features/merge-requests/FailedPipeline";
import { MergeRequestCodeTab } from "@/presentation/features/merge-requests/MergeRequestCodeTab";
import { MergeRequestStateBadge } from "@/presentation/features/merge-requests/MergeRequestStateBadge";
import { MERGE_REQUEST_SETTINGS } from "@/presentation/features/merge-requests/mergeRequestSettings";
import { ReviewThreadView } from "@/presentation/features/merge-requests/ReviewThreadView";
import { useAskAgent } from "@/presentation/features/merge-requests/useAskAgent";
import { useFormats } from "@/presentation/hooks/useFormats";

const TABS = ["code", "threads", "activity"] as const;

type MergeRequestReviewProps = { projectId: string; number: number };

/** The code of a merge request and what was said about it. */
export function MergeRequestReview({ projectId, number }: MergeRequestReviewProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const [tab, setTab] = useState<(typeof TABS)[number]>("code");
  const mergeRequest = useMergeRequest(projectId, number);
  const review = useMergeRequestCode(projectId, number);
  const own = mergeRequest.data;
  const agent = useAskAgent(projectId, own);
  const code = review.data;
  const error = mergeRequest.error ?? review.error;
  const waiting = code?.threads.filter((thread) => thread.waits).length ?? 0;

  return (
    <section className="space-y-3.5" data-testid="merge-request-review">
      <header className="flex flex-wrap items-center gap-2.5">
        <Button asChild size="icon-sm" variant="ghost">
          <Link to="/merge-requests" aria-label={t("mergeRequests.back")}>
            <ArrowLeft aria-hidden />
          </Link>
        </Button>
        <span className="font-mono text-[13px] text-text-muted">!{number}</span>
        {own ? (
          <>
            <h1 className="min-w-0 text-lg font-semibold break-words">{own.title}</h1>
            <MergeRequestStateBadge mergeRequest={own} />
            <PipelineMark state={own.pipeline} />
            <span className="flex-1" />
            {agent && waiting > 0 ? (
              <Button
                type="button"
                size="sm"
                disabled={agent.busy}
                onClick={() => agent.ask({ about: "threads", ids: [] })}
                data-testid="ask-agent-threads"
              >
                <Bot aria-hidden />
                {t("mergeRequests.agent.askAll", { count: waiting })}
              </Button>
            ) : null}
            <OpenPageButton page={own.page} label={t("mergeRequests.openThere")} />
          </>
        ) : null}
      </header>
      {error ? (
        <UnreadNotice
          error={error}
          settings={MERGE_REQUEST_SETTINGS}
          readAt={null}
          onRetry={() => {
            void mergeRequest.refetch();
            void review.refetch();
          }}
        />
      ) : null}
      {own ? <FailedPipeline mergeRequest={own} agent={agent} /> : null}
      {code ? (
        <>
          <div className="flex flex-wrap items-center gap-3">
            <Segmented
              label={t("mergeRequests.tab.label")}
              options={TABS.map((value) => ({
                value,
                label:
                  value === "threads"
                    ? `${t("mergeRequests.tab.threads")} ${code.threads.length}`
                    : t(`mergeRequests.tab.${value}`),
              }))}
              value={tab}
              onChange={setTab}
              data-testid="merge-request-tab"
            />
            <span className="flex-1" />
            {agent && waiting > 0 ? (
              <span className="text-[13px] text-text-secondary">
                {t("mergeRequests.agent.explains", { stage: t("cardStage.implement") })}
              </span>
            ) : null}
          </div>
          {code.cut ? (
            <p className="text-[13px] text-status-amber" role="status">
              {t("mergeRequests.code.cut")}
            </p>
          ) : null}
          {tab === "code" ? <MergeRequestCodeTab code={code} agent={agent} /> : null}
          {tab === "threads" ? (
            <div className="max-w-3xl space-y-2.5">
              {code.threads.length === 0 ? (
                <p className="text-sm text-text-secondary">{t("mergeRequests.thread.none")}</p>
              ) : null}
              {code.threads.map((thread) => (
                <ReviewThreadView key={thread.id} thread={thread} agent={agent} showPlace />
              ))}
            </div>
          ) : null}
          {tab === "activity" ? (
            <ol className="max-w-3xl space-y-2 text-[13px]">
              {code.activity.length === 0 ? (
                <li className="text-text-secondary">{t("mergeRequests.noActivity")}</li>
              ) : null}
              {code.activity.map((event, position) => (
                // biome-ignore lint/suspicious/noArrayIndexKey: events only come at the end
                <li key={position} className="flex gap-3">
                  <span className="w-32 shrink-0 text-text-muted">
                    {formats.dateTime(event.atUnixMs)}
                  </span>
                  <span className="min-w-0 break-words text-text-secondary">
                    <strong className="font-semibold text-text-primary">{event.author}</strong>{" "}
                    {event.text}
                  </span>
                </li>
              ))}
            </ol>
          ) : null}
        </>
      ) : error ? null : (
        <p className="text-sm text-text-secondary" role="status">
          {t("state.loading")}
        </p>
      )}
    </section>
  );
}
