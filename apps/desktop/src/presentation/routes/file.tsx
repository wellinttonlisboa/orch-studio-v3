import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { IdeFileViewer } from "@/presentation/features/ide/IdeFileViewer";

type FileSearch = {
  card?: string;
  path?: string;
};

export const Route = createFileRoute("/file")({
  validateSearch: (search: Record<string, unknown>): FileSearch => ({
    card: typeof search.card === "string" ? search.card : undefined,
    path: typeof search.path === "string" ? search.path : undefined,
  }),
  component: FilePage,
});

function FilePage() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const { path } = Route.useSearch();

  if (!activeProjectId || !path) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("ide.files.pick")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  return <IdeFileViewer projectId={activeProjectId} path={path} />;
}
