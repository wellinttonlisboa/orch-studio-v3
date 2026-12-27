import { useTranslation } from "react-i18next";
import { useProjectHost } from "@/application/useCases/mergeRequest/useProjectHost";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { HostErrorNotice, SignInNotice } from "@/presentation/components/common/HostAccessNotice";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { MergeRequestBrowser } from "@/presentation/features/merge-requests/MergeRequestBrowser";

/** Merge requests of the project in use. */
export function MergeRequestsFeature() {
  const { t } = useTranslation();
  const { activeProjectId, projectsQuery } = useActiveProject();
  const { data: host, error, isPending, refetch } = useProjectHost(activeProjectId);

  if (projectsQuery.isPending || (activeProjectId !== null && isPending)) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }
  if (activeProjectId === null) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }
  if (host && host.signIn !== "missing") {
    return (
      <MergeRequestBrowser
        // Another project begins from its own first list.
        key={`${activeProjectId}-${host.address}-${host.path}`}
        projectId={activeProjectId}
        host={host}
      />
    );
  }
  return (
    <section className="max-w-3xl space-y-4" data-testid="merge-requests-feature">
      <h1 className="text-lg font-semibold">{t("mergeRequests.title")}</h1>
      {host ? (
        <SignInNotice host={host.name} />
      ) : (
        <HostErrorNotice error={error} onRetry={() => void refetch()} />
      )}
    </section>
  );
}
