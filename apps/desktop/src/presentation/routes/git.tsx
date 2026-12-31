import { createFileRoute } from "@tanstack/react-router";
import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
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
    return <ShellEmptyState testId="git-empty" icon={GitBranch} title={t("projects.noneActive")} />;
  }

  return <CardGitWorkspace projectId={activeProjectId} cardId={card ?? null} file={file ?? null} />;
}
