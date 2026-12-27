import { RefreshCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useIssues } from "@/application/useCases/issue/useIssues";
import { FIRST_SEARCH, type IssueSearch } from "@/domain/issue/issueSearch";
import { UnreadNotice } from "@/presentation/components/common/UnreadNotice";
import { Button } from "@/presentation/components/ui/button";
import { IssueDetails } from "@/presentation/features/issues/IssueDetails";
import { IssueFilterBar } from "@/presentation/features/issues/IssueFilterBar";
import { IssuePages } from "@/presentation/features/issues/IssuePages";
import { IssueTable } from "@/presentation/features/issues/IssueTable";
import { NoIssues } from "@/presentation/features/issues/NoIssues";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useSettledValue } from "@/presentation/hooks/useSettledValue";

/** Refusals that only the settings solve. */
const SETTINGS = {
  section: "issues",
  solves: ["issue.key_refused", "issue.missing_key", "issue.moved"],
};

type IssueBrowserProps = {
  projectId: string;
  /** Name of the project in the tracker. */
  trackerProject: string;
};

/** The list of issues, its filters, and the issue that is open. */
export function IssueBrowser({ projectId, trackerProject }: IssueBrowserProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const [search, setSearch] = useState<IssueSearch>(FIRST_SEARCH);
  const [picked, setPicked] = useState<number | null>(null);
  const issues = useIssues(projectId, useSettledValue(search));
  const { found, readAt, error } = issues;
  // Without a choice, the first one of the list is open.
  const shown = found?.issues.some((own) => own.number === picked)
    ? picked
    : (found?.issues[0]?.number ?? null);

  return (
    <section className="space-y-3.5" data-testid="issues-feature">
      <header className="flex flex-wrap items-center gap-3">
        <h1 className="text-lg font-semibold">{t("issues.title")}</h1>
        <span className="text-sm text-text-secondary">
          {t("issues.from", { project: trackerProject })}
        </span>
        <span className="flex-1" />
        {readAt !== null && !error ? (
          <span className="text-[13px] text-text-muted">
            {t("issues.readAt", { ago: formats.ago(readAt) })}
          </span>
        ) : null}
        <Button
          type="button"
          size="sm"
          variant="outline"
          disabled={issues.isFetching}
          onClick={() => void issues.refetch()}
        >
          <RefreshCw className={issues.isFetching ? "animate-spin" : undefined} aria-hidden />
          {t("issues.refresh")}
        </Button>
      </header>
      <IssueFilterBar
        projectId={projectId}
        search={search}
        total={found?.total ?? null}
        onChange={(own) => setSearch({ ...search, page: 0, ...own })}
      />
      {error ? (
        <UnreadNotice
          error={error}
          settings={SETTINGS}
          readAt={readAt}
          onRetry={() => void issues.refetch()}
        />
      ) : null}
      {found && found.issues.length === 0 ? (
        <NoIssues search={search} onClear={() => setSearch(FIRST_SEARCH)} />
      ) : null}
      {found && found.issues.length > 0 ? (
        <div className="flex flex-col items-start gap-3.5 xl:flex-row">
          <div className="w-full min-w-0 flex-1 space-y-2">
            <IssueTable
              projectId={projectId}
              issues={found.issues}
              shown={shown}
              onShow={setPicked}
            />
            <IssuePages
              page={search.page}
              total={found.total}
              pageSize={found.pageSize}
              onChange={(page) => setSearch({ ...search, page })}
            />
          </div>
          {shown === null ? null : <IssueDetails projectId={projectId} number={shown} />}
        </div>
      ) : null}
      {issues.isPending && !found ? (
        <p className="text-sm text-text-secondary" role="status">
          {t("state.loading")}
        </p>
      ) : null}
    </section>
  );
}
