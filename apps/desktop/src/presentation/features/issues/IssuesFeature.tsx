import { useTranslation } from "react-i18next";
import { useIssueSource } from "@/application/useCases/issue/useIssueSource";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { canListIssues } from "@/domain/issue/issueSource";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { IssueAccessNotice } from "@/presentation/features/issues/IssueAccessNotice";
import { IssueBrowser } from "@/presentation/features/issues/IssueBrowser";

/** Issues of the tracker of the project in use, that become cards. */
export function IssuesFeature() {
  const { t } = useTranslation();
  const { activeProjectId, projectsQuery } = useActiveProject();
  const source = useIssueSource(activeProjectId);

  if (projectsQuery.isPending || (activeProjectId !== null && source.isPending)) {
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
  if (source.data?.project && canListIssues(source.data)) {
    return (
      <IssueBrowser
        // Another project begins from its own first list.
        key={`${activeProjectId}-${source.data.address}-${source.data.project.id}`}
        projectId={activeProjectId}
        trackerProject={source.data.project.name}
      />
    );
  }
  return (
    <section className="max-w-3xl space-y-4" data-testid="issues-feature">
      <h1 className="text-lg font-semibold">{t("issues.title")}</h1>
      {source.isError ? (
        <p className="text-sm text-destructive">
          <RequestErrorText error={source.error} />
        </p>
      ) : (
        <IssueAccessNotice source={source.data ?? null} />
      )}
    </section>
  );
}
