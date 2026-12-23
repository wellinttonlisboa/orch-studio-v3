import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useRemoveProject } from "@/application/useCases/useRemoveProject";
import { RegisterProjectDialog } from "@/presentation/components/RegisterProjectDialog";
import { StandaloneRagProjectDialog } from "@/presentation/components/StandaloneRagProjectDialog";
import { StartProjectDialog } from "@/presentation/components/StartProjectDialog";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { Empty, EmptyContent, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { t } = useTranslation();
  const { projectsQuery, setActiveProjectId } = useActiveProject();
  const removeProject = useRemoveProject();
  const [registerOpen, setRegisterOpen] = useState(false);
  const [startOpen, setStartOpen] = useState(false);
  const [standaloneRagOpen, setStandaloneRagOpen] = useState(false);

  const query = projectsQuery;

  return (
    <section className="mx-auto max-w-6xl space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("projects.section.title")}</h2>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" animatedIcon="folder" onClick={() => setStartOpen(true)}>
            {t("projects.start.open")}
          </Button>
          <Button
            variant="outline"
            animatedIcon="folder"
            onClick={() => setStandaloneRagOpen(true)}
          >
            {t("projects.standaloneRag.open")}
          </Button>
          <Button animatedIcon="plus" onClick={() => setRegisterOpen(true)}>
            {t("projects.register.open")}
          </Button>
        </div>
      </div>
      {query.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {query.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
      {query.data && query.data.length === 0 ? (
        <Empty className="w-full border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{t("projects.empty")}</EmptyTitle>
          </EmptyHeader>
          <EmptyContent>
            <Button animatedIcon="plus" size="sm" onClick={() => setRegisterOpen(true)}>
              {t("projects.register.open")}
            </Button>
          </EmptyContent>
        </Empty>
      ) : null}
      {query.data && query.data.length > 0 ? (
        <Card className="gap-0 border-border bg-card/80 py-0 shadow-xs">
          <ul className="divide-y divide-border-hairline">
            {query.data.map((project) => (
              <li
                key={project.id}
                className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
              >
                <div>
                  <p className="font-medium">{project.displayName}</p>
                  <p className="text-xs text-text-secondary">{project.path}</p>
                </div>
                <div className="flex gap-2">
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() => setActiveProjectId(project.id)}
                  >
                    {t("projects.setActive")}
                  </Button>
                  <Button
                    variant="destructive"
                    size="sm"
                    animatedIcon="trash"
                    onClick={() => void removeProject.mutateAsync(project.id)}
                    disabled={removeProject.isPending}
                  >
                    {t("projects.remove")}
                  </Button>
                </div>
              </li>
            ))}
          </ul>
        </Card>
      ) : null}
      <RegisterProjectDialog open={registerOpen} onClose={() => setRegisterOpen(false)} />
      <StartProjectDialog open={startOpen} onClose={() => setStartOpen(false)} />
      <StandaloneRagProjectDialog
        open={standaloneRagOpen}
        onClose={() => setStandaloneRagOpen(false)}
      />
    </section>
  );
}
