import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useRemoveProject } from "@/application/useCases/useRemoveProject";
import { RegisterProjectDialog } from "@/presentation/components/RegisterProjectDialog";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { t } = useTranslation();
  const { projectsQuery, setActiveProjectId } = useActiveProject();
  const removeProject = useRemoveProject();
  const [registerOpen, setRegisterOpen] = useState(false);

  const query = projectsQuery;

  return (
    <section className="mx-auto max-w-6xl space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("projects.section.title")}</h2>
        <button
          type="button"
          className="rounded bg-[var(--color-accent)] px-3 py-1.5 text-sm text-white"
          onClick={() => setRegisterOpen(true)}
        >
          {t("projects.register.open")}
        </button>
      </div>
      {query.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {query.isError ? <p className="text-sm text-red-500">{t("state.error")}</p> : null}
      {query.data && query.data.length === 0 ? (
        <p className="text-sm text-[var(--color-text-secondary)]">{t("projects.empty")}</p>
      ) : null}
      {query.data && query.data.length > 0 ? (
        <ul className="divide-y divide-[var(--color-border-subtle)] rounded-lg border border-[var(--color-border-subtle)]">
          {query.data.map((project) => (
            <li
              key={project.id}
              className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
            >
              <div>
                <p className="font-medium">{project.displayName}</p>
                <p className="text-xs text-[var(--color-text-secondary)]">{project.path}</p>
              </div>
              <div className="flex gap-2">
                <button
                  type="button"
                  className="rounded border border-[var(--color-border-subtle)] px-2 py-1 text-xs"
                  onClick={() => setActiveProjectId(project.id)}
                >
                  {t("projects.setActive")}
                </button>
                <button
                  type="button"
                  className="rounded border border-red-500/50 px-2 py-1 text-xs text-red-400 disabled:opacity-50"
                  onClick={() => void removeProject.mutateAsync(project.id)}
                  disabled={removeProject.isPending}
                >
                  {t("projects.remove")}
                </button>
              </div>
            </li>
          ))}
        </ul>
      ) : null}
      <RegisterProjectDialog open={registerOpen} onClose={() => setRegisterOpen(false)} />
    </section>
  );
}
