import { Link } from "@tanstack/react-router";
import { Check, Clock3 } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useMergeRequest } from "@/application/useCases/mergeRequest/useMergeRequest";
import { LineCounts } from "@/presentation/components/agent-run/LineCounts";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { MergeSteps } from "@/presentation/components/common/MergeSteps";
import { OpenPageButton } from "@/presentation/components/common/OpenPageButton";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { AskAboutPipelineButton } from "@/presentation/features/merge-requests/AskAboutPipelineButton";
import { MergeRequestCardLink } from "@/presentation/features/merge-requests/MergeRequestCardLink";
import { MergeRequestStateBadge } from "@/presentation/features/merge-requests/MergeRequestStateBadge";
import { useAskAgent } from "@/presentation/features/merge-requests/useAskAgent";

type MergeRequestDetailsProps = { projectId: string; number: number };

/** The whole merge request, beside the list. */
export function MergeRequestDetails({ projectId, number }: MergeRequestDetailsProps) {
  const { t } = useTranslation();
  const { data: own, error } = useMergeRequest(projectId, number);
  const agent = useAskAgent(projectId, own);
  if (!own) {
    return (
      <Frame>
        <p className="p-4 text-sm text-text-secondary" role="status">
          {error ? <RequestErrorText error={error} /> : t("state.loading")}
        </p>
      </Frame>
    );
  }
  return (
    <Frame>
      <header className="space-y-2 border-b border-border-hairline px-4 py-3.5">
        <div className="flex items-center gap-2">
          <span className="font-mono text-xs text-text-muted">!{own.number}</span>
          <MergeRequestStateBadge mergeRequest={own} />
          <span className="flex-1" />
          <LineCounts added={own.added} removed={own.removed} />
        </div>
        <h2 className="text-base leading-snug font-semibold break-words">{own.title}</h2>
        <p className="font-mono text-xs break-all text-text-muted">
          {own.sourceBranch} → {own.targetBranch}
        </p>
        <div className="flex flex-wrap items-center gap-2 pt-1">
          <Button asChild size="sm">
            <Link to="/merge-requests/$number" params={{ number: own.number }}>
              {t("mergeRequests.seeCode")}
            </Link>
          </Button>
          <OpenPageButton page={own.page} label={t("mergeRequests.openThere")} />
        </div>
      </header>
      <div className="space-y-4 px-4 py-3.5 text-[13px]">
        {own.state === "open" ? (
          <Part title={t("mergeRequests.toMerge")}>
            <MergeSteps mergeRequest={own} />
            {own.failedJobs.length > 0 ? (
              <div className="space-y-2 rounded-lg border border-status-rose/35 bg-status-rose/8 p-3">
                <p>
                  {t("mergeRequests.failed.jobs", {
                    count: own.failedJobs.length,
                    jobs: own.failedJobs.join(", "),
                  })}
                </p>
                {agent ? <AskAboutPipelineButton agent={agent} /> : null}
              </div>
            ) : null}
          </Part>
        ) : null}
        <Part title={t("mergeRequests.column.card")}>
          <div className="flex items-center justify-between gap-3">
            {own.card ? <span className="min-w-0 truncate">{own.card.title}</span> : null}
            <MergeRequestCardLink card={own.card} />
          </div>
        </Part>
        {own.reviewers.length > 0 ? (
          <Part title={t("mergeRequests.reviewers")}>
            <ul className="space-y-1">
              {own.reviewers.map((person) => (
                <li key={person.username} className="flex items-center gap-2">
                  {person.approved ? (
                    <Check className="size-3.5 text-status-emerald" aria-hidden />
                  ) : (
                    <Clock3 className="size-3.5 text-text-muted" aria-hidden />
                  )}
                  <span className="min-w-0 flex-1 truncate">{person.name || person.username}</span>
                  <span className="text-text-muted">
                    {t(
                      `mergeRequests.reviewer.${person.approved ? "approved" : person.reviewed ? "reviewed" : "waiting"}`,
                    )}
                  </span>
                </li>
              ))}
            </ul>
          </Part>
        ) : null}
        <Part title={t("mergeRequests.description")}>
          {own.description ? (
            <MarkdownText text={own.description} />
          ) : (
            <p className="text-text-secondary">{t("mergeRequests.noDescription")}</p>
          )}
        </Part>
      </div>
    </Frame>
  );
}

function Frame({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <aside
      aria-label={t("mergeRequests.details")}
      className="w-full shrink-0 overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated xl:w-[372px]"
      data-testid="merge-request-details"
    >
      {children}
    </aside>
  );
}

function Part({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="space-y-1.5">
      <h3 className="font-semibold">{title}</h3>
      {children}
    </section>
  );
}
