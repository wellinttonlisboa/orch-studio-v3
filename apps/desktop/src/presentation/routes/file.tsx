import { createFileRoute } from "@tanstack/react-router";
import { Files } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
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
    return <ShellEmptyState testId="file-empty" icon={Files} title={t("ide.files.pick")} />;
  }

  return <IdeFileViewer projectId={activeProjectId} path={path} />;
}
