import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { ChangesGitPanel } from "@/presentation/components/ChangesGitPanel";
import { ProjectFilesPanel } from "@/presentation/components/ProjectFilesPanel";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { ChangesWorkspaceRootsPanel } from "@/presentation/features/changes/ChangesWorkspaceRootsPanel";

export function ChangesPanel() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();

  if (!activeProjectId) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  return (
    <Tabs defaultValue="git" className="space-y-4">
      <TabsList>
        <TabsTrigger value="git">{t("changes.tabs.git")}</TabsTrigger>
        <TabsTrigger value="files" data-testid="changes-tab-files">
          {t("changes.tabs.files")}
        </TabsTrigger>
        <TabsTrigger value="roots" data-testid="changes-tab-roots">
          {t("changes.tabs.roots")}
        </TabsTrigger>
      </TabsList>
      <TabsContent value="git" className="space-y-3">
        <Button asChild size="sm" variant="outline">
          <Link to="/git" data-testid="open-card-git-panel">
            {t("cardGit.openPanel")}
          </Link>
        </Button>
        <ChangesGitPanel projectId={activeProjectId} />
      </TabsContent>
      <TabsContent value="files">
        <ProjectFilesPanel projectId={activeProjectId} />
      </TabsContent>
      <TabsContent value="roots">
        <ChangesWorkspaceRootsPanel projectId={activeProjectId} />
      </TabsContent>
    </Tabs>
  );
}
