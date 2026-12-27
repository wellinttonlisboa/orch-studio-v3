import { Paperclip } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useIssue } from "@/application/useCases/issue/useIssue";
import { IssueStateMark } from "@/presentation/components/common/IssueStateMark";
import { OpenPageButton } from "@/presentation/components/common/OpenPageButton";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { IssueCardAction } from "@/presentation/features/issues/IssueCardAction";
import { useFormats } from "@/presentation/hooks/useFormats";

type IssueDetailsProps = { projectId: string; number: number };

/** The whole issue, beside the list. */
export function IssueDetails({ projectId, number }: IssueDetailsProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { data: issue, error } = useIssue(projectId, number);
  if (!issue) {
    return (
      <Frame>
        <p className="p-4 text-sm text-text-secondary" role="status">
          {error ? <RequestErrorText error={error} /> : t("state.loading")}
        </p>
      </Frame>
    );
  }
  const opened = t("issues.openedBy", {
    person: issue.author,
    time: formats.dateTime(issue.openedAtUnixMs),
  });
  const facts: [string, string | null][] = [
    ["person", issue.assignee ?? t("issues.filter.nobody")],
    ["priority", issue.priority],
    ["version", issue.version],
    ["due", issue.dueDate && formats.isoDay(issue.dueDate)],
    ["author", opened],
  ];
  return (
    <Frame>
      <header className="space-y-2.5 border-b border-border-hairline px-4 py-3.5">
        <div className="flex items-center gap-2">
          <span className="font-mono text-xs text-text-muted">#{issue.number}</span>
          <Badge variant="outline">{issue.kind}</Badge>
          <span className="flex-1" />
          <IssueStateMark state={issue.state} />
        </div>
        <h2 className="text-base leading-snug font-semibold break-words">{issue.title}</h2>
        <div className="flex flex-wrap items-center gap-2">
          <IssueCardAction projectId={projectId} issue={issue} main />
          <OpenPageButton page={issue.page} label={t("issues.openThere")} />
        </div>
      </header>
      <div className="space-y-4 px-4 py-3.5 text-[13px]">
        <dl className="grid grid-cols-[88px_1fr] gap-x-2.5 gap-y-1.5">
          {facts
            .filter(([, value]) => value)
            .map(([name, value]) => (
              <div key={name} className="contents">
                <dt className="text-text-muted">{t(`issues.fact.${name}`)}</dt>
                <dd>{value}</dd>
              </div>
            ))}
        </dl>
        <Part title={t("issues.fact.description")}>
          <p className="break-words whitespace-pre-wrap text-text-secondary">
            {issue.description || t("issues.noDescription")}
          </p>
        </Part>
        {issue.attachments.length > 0 ? (
          <Part title={t("issues.fact.attachments")}>
            <ul className="space-y-1">
              {issue.attachments.map((own) => (
                <li key={own.name} className="flex items-center gap-2 text-text-secondary">
                  <Paperclip className="size-3.5 shrink-0 text-text-muted" aria-hidden />
                  <span className="min-w-0 flex-1 truncate">{own.name}</span>
                  <span className="text-text-muted">{formats.size(own.bytes)}</span>
                </li>
              ))}
            </ul>
          </Part>
        ) : null}
        {issue.comments.length > 0 ? (
          <Part title={t("issues.fact.comments", { count: issue.comments.length })}>
            <ol className="space-y-3">
              {issue.comments.map((own) => (
                <li key={own.id}>
                  <p className="text-xs text-text-muted">
                    {own.author} · {formats.dateTime(own.writtenAtUnixMs)}
                  </p>
                  <p className="break-words whitespace-pre-wrap text-text-secondary">{own.text}</p>
                </li>
              ))}
            </ol>
          </Part>
        ) : null}
      </div>
    </Frame>
  );
}

function Frame({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <aside
      aria-label={t("issues.details")}
      className="w-full shrink-0 overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated xl:w-[372px]"
      data-testid="issue-details"
    >
      {children}
    </aside>
  );
}

function Part({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="space-y-1">
      <h3 className="font-semibold">{title}</h3>
      {children}
    </section>
  );
}
