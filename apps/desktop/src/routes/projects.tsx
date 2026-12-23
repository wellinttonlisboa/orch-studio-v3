import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useStudioTransport } from "@/stores/studioContext";

export const Route = createFileRoute("/projects")({
  component: ProjectsPage,
});

function ProjectsPage() {
  const { t } = useTranslation();
  const transport = useStudioTransport();
  const query = useQuery({
    queryKey: ["projects", transport.kind],
    queryFn: () => transport.listProjects(),
  });

  return (
    <section className="mx-auto max-w-6xl space-y-4">
      <h2 className="text-lg font-semibold">{t("projects.section.title")}</h2>
      {query.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {query.isError ? <p className="text-sm text-red-500">{t("state.error")}</p> : null}
      {query.data && query.data.length === 0 ? (
        <p className="text-sm text-[var(--color-text-secondary)]">{t("projects.empty")}</p>
      ) : null}
      {query.data && query.data.length > 0 ? (
        <ul className="divide-y divide-[var(--color-border-subtle)] rounded-lg border border-[var(--color-border-subtle)]">
          {query.data.map((project) => (
            <li key={project.id} className="px-4 py-3">
              <p className="font-medium">{project.display_name}</p>
              <p className="text-xs text-[var(--color-text-secondary)]">{project.path}</p>
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
