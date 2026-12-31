import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { CardGitWorkspace } from "@/presentation/features/card-git/CardGitWorkspace";

type GitSearch = {
  card?: string;
  file?: string;
};

export const Route = createFileRoute("/git")({
  validateSearch: (search: Record<string, unknown>): GitSearch => ({
    card: typeof search.card === "string" ? search.card : undefined,
    file: typeof search.file === "string" ? search.file : undefined,
  }),
  component: GitPage,
});

function GitPage() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const { card, file } = Route.useSearch();

  if (!activeProjectId) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  return <CardGitWorkspace projectId={activeProjectId} cardId={card ?? null} file={file ?? null} />;
}
