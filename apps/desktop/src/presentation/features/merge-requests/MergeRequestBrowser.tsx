import { RefreshCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useMergeRequests } from "@/application/useCases/mergeRequest/useMergeRequests";
import {
  MERGE_REQUEST_VIEWS,
  type MergeRequestSearch,
  type MergeRequestView,
} from "@/domain/mergeRequest/mergeRequestSearch";
import type { ProjectHost } from "@/domain/mergeRequest/projectHost";
import { SlashSearch } from "@/presentation/components/common/SlashSearch";
import { UnreadNotice } from "@/presentation/components/common/UnreadNotice";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { MergeRequestDetails } from "@/presentation/features/merge-requests/MergeRequestDetails";
import { MergeRequestTable } from "@/presentation/features/merge-requests/MergeRequestTable";
import { MERGE_REQUEST_SETTINGS } from "@/presentation/features/merge-requests/mergeRequestSettings";
import { NoMergeRequests } from "@/presentation/features/merge-requests/NoMergeRequests";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useSettledValue } from "@/presentation/hooks/useSettledValue";

type MergeRequestBrowserProps = { projectId: string; host: ProjectHost };

/** The list of merge requests and the one that is open. */
export function MergeRequestBrowser({ projectId, host }: MergeRequestBrowserProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const [search, setSearch] = useState<MergeRequestSearch>({ view: "open", text: "" });
  const [picked, setPicked] = useState<number | null>(null);
  const text = useSettledValue(search.text);
  const list = useMergeRequests(projectId, { view: search.view, text });
  const { found, counts, readAt, error, more } = list;
  // Without a choice, the first one of the list is open.
  const shown = found?.some((own) => own.number === picked) ? picked : (found?.[0]?.number ?? null);
  const label = (view: MergeRequestView) => {
    const count = { open: counts?.open, mine: counts?.mine, to_review: counts?.toReview };
    const own = view === "merged" ? undefined : count[view];
    return [t(`mergeRequests.view.${view}`), own].filter((part) => part !== undefined).join(" ");
  };

  return (
    <section className="space-y-3.5" data-testid="merge-requests-feature">
      <header className="flex flex-wrap items-center gap-3">
        <h1 className="text-lg font-semibold">{t("mergeRequests.title")}</h1>
        <span className="text-sm text-text-secondary">
          {t("mergeRequests.from", { project: host.path })}
        </span>
        <span className="flex-1" />
        {readAt !== null && !error ? (
          <span className="text-[13px] text-text-muted">
            {t("mergeRequests.readAt", { ago: formats.ago(readAt) })}
          </span>
        ) : null}
        <Button
          type="button"
          size="sm"
          variant="outline"
          disabled={list.isFetching}
          onClick={() => void list.refetch()}
        >
          <RefreshCw className={list.isFetching ? "animate-spin" : undefined} aria-hidden />
          {t("mergeRequests.refresh")}
        </Button>
      </header>
      <div className="flex flex-wrap items-center gap-2.5">
        <Segmented
          label={t("mergeRequests.view.label")}
          options={MERGE_REQUEST_VIEWS.map((view) => ({ value: view, label: label(view) }))}
          value={search.view}
          onChange={(view) => setSearch({ ...search, view })}
          data-testid="merge-requests-view"
        />
        <SlashSearch
          value={search.text}
          label={t("mergeRequests.search")}
          onChange={(own) => setSearch({ ...search, text: own })}
          data-testid="merge-requests-search"
        />
      </div>
      {error ? (
        <UnreadNotice
          error={error}
          settings={MERGE_REQUEST_SETTINGS}
          readAt={readAt}
          onRetry={() => void list.refetch()}
        />
      ) : null}
      {found?.length === 0 ? (
        <NoMergeRequests search={search} onClear={() => setSearch({ ...search, text: "" })} />
      ) : null}
      {found && found.length > 0 ? (
        <div className="flex flex-col items-start gap-3.5 xl:flex-row">
          <div className="w-full min-w-0 flex-1 space-y-2">
            <MergeRequestTable mergeRequests={found} shown={shown} onShow={setPicked} />
            {more ? (
              <Button
                type="button"
                size="sm"
                variant="outline"
                disabled={more.busy}
                onClick={() => void more.read()}
              >
                {t("mergeRequests.more")}
              </Button>
            ) : null}
          </div>
          {shown === null ? null : (
            <MergeRequestDetails key={shown} projectId={projectId} number={shown} />
          )}
        </div>
      ) : null}
      {list.isPending && !found && !error ? (
        <p className="text-sm text-text-secondary" role="status">
          {t("state.loading")}
        </p>
      ) : null}
    </section>
  );
}
