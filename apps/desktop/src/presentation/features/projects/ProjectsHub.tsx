import { Archive } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectStandings } from "@/application/useCases/projects/useProjectStandings";
import { useArchivedProjects, useProjects } from "@/application/useCases/useProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { inOrder, type Project } from "@/domain/project/project";
import { type ProjectHubViewMode, searchProjectHub } from "@/domain/project/projectHubFilter";
import { RemoveProjectDialog } from "@/presentation/components/RemoveProjectDialog";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { Segmented } from "@/presentation/components/ui/segmented";
import { ArchivedProjects } from "@/presentation/features/projects/ArchivedProjects";
import { ProjectHubCard } from "@/presentation/features/projects/ProjectHubCard";
import { ProjectHubDoctorDialog } from "@/presentation/features/projects/ProjectHubDoctorDialog";
import { ProjectHubListRow } from "@/presentation/features/projects/ProjectHubListRow";
import { projectState } from "@/presentation/features/projects/projectState";
import { useProjectActions } from "@/presentation/features/projects/useProjectActions";
import { useUiStore } from "@/stores/uiStore";

type ProjectsHubProps = {
  activeProjectId: string | null;
  onOpenClone: () => void;
  onOpenRegister: () => void;
};

/** Every project, the pinned ones first. */
export function ProjectsHub({ activeProjectId, onOpenClone, onOpenRegister }: ProjectsHubProps) {
  const { t } = useTranslation();
  const hub = useProjectsHub();
  const projects = useProjects().data;
  const archived = useArchivedProjects().data?.length ?? 0;
  const standingOf = useProjectStandings();
  const viewMode = useUiStore((s) => s.projectsViewMode);
  const setViewMode = useUiStore((s) => s.setProjectsViewMode);
  const [search, setSearch] = useState("");
  const [showsArchived, setShowsArchived] = useState(false);
  const [checked, setChecked] = useState<string | null>(null);
  const [leaving, setLeaving] = useState<Project | null>(null);
  const actions = useProjectActions({ check: setChecked, askToRemove: setLeaving });

  const byId = useMemo(() => new Map(projects?.map((own) => [own.id, own])), [projects]);
  const items = useMemo(
    () =>
      inOrder(
        searchProjectHub(hub.data ?? [], search).flatMap((entry) => {
          const project = byId.get(entry.id);
          // The name and the icon are the ones of now, even while the rest is read again.
          const { displayName, favorite } = project ?? entry;
          return project ? { entry, project, displayName, favorite } : [];
        }),
      ),
    [byId, hub.data, search],
  );
  const pinned = items.filter((own) => own.favorite);
  const others = items.filter((own) => !own.favorite);
  const total = projects?.length ?? 0;
  const list = viewMode === "list";
  const Item = list ? ProjectHubListRow : ProjectHubCard;
  const group = (own: typeof items) => (
    <div
      className={
        list
          ? "divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated"
          : "grid grid-cols-[repeat(auto-fill,minmax(min(100%,300px),1fr))] gap-3.5"
      }
    >
      {own.map(({ entry, project }) => (
        <Item
          key={entry.id}
          entry={entry}
          project={project}
          state={projectState(entry, standingOf(entry.id))}
          active={entry.id === activeProjectId}
          actions={actions}
        />
      ))}
    </div>
  );

  return (
    <section className="min-w-0">
      <div className="space-y-4">
        <header className="flex flex-wrap items-center gap-3">
          <h1 className="text-lg font-semibold">
            {t(showsArchived ? "projects.archived.title" : "projects.hub.title")}
          </h1>
          <span
            className="text-sm text-text-muted tabular-nums"
            data-testid="projects-catalog-count"
          >
            {showsArchived ? archived : items.length}
          </span>
          <div className="ml-auto flex gap-2">
            <Button variant="outline" data-testid="projects-clone-open" onClick={onOpenClone}>
              {t("projects.catalog.cloneGitHub")}
            </Button>
            <Button data-testid="projects-hub-add" onClick={onOpenRegister}>
              {t("projects.hub.addProject")}
            </Button>
          </div>
        </header>
        <div className="flex flex-wrap items-center gap-2.5">
          {showsArchived ? null : (
            <Input
              className="w-80 max-w-full"
              data-testid="projects-catalog-search"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder={t("projects.hub.searchPlaceholder")}
              aria-label={t("projects.hub.searchPlaceholder")}
            />
          )}
          <div className="ml-auto flex items-center gap-2.5">
            {archived > 0 || showsArchived ? (
              <Button
                size="sm"
                variant="ghost"
                data-testid="projects-archived"
                onClick={() => setShowsArchived(!showsArchived)}
              >
                {showsArchived ? null : <Archive aria-hidden />}
                {showsArchived
                  ? t("projects.archived.back")
                  : t("projects.archived.show", { count: archived })}
              </Button>
            ) : null}
            {showsArchived ? null : (
              <Segmented<ProjectHubViewMode>
                label={t("projects.catalog.view.label")}
                value={list ? "list" : "cards"}
                onChange={setViewMode}
                options={[
                  { value: "cards", label: t("projects.catalog.view.cards") },
                  { value: "list", label: t("projects.catalog.view.list") },
                ]}
                data-testid="view-mode"
              />
            )}
          </div>
        </div>

        {showsArchived ? <ArchivedProjects /> : null}
        {hub.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
        {hub.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
        {!showsArchived && hub.isSuccess && items.length === 0 ? (
          <Empty className="border border-dashed">
            <EmptyHeader>
              <EmptyTitle>
                {t(total === 0 ? "projects.empty" : "projects.catalog.noMatches")}
              </EmptyTitle>
            </EmptyHeader>
          </Empty>
        ) : null}
        {showsArchived || items.length === 0 ? null : (
          <div className="space-y-4" data-testid="projects-catalog-window">
            {pinned.length > 0 ? (
              <section className="space-y-2.5">
                <h2 className="text-[13px] font-semibold text-text-secondary">
                  {t("projects.pinned")}
                </h2>
                {group(pinned)}
              </section>
            ) : null}
            {others.length > 0 ? (
              <section className="space-y-2.5">
                {pinned.length > 0 ? (
                  <h2 className="text-[13px] font-semibold text-text-secondary">
                    {t("projects.others")}
                  </h2>
                ) : null}
                {group(others)}
              </section>
            ) : null}
          </div>
        )}
      </div>

      <ProjectHubDoctorDialog
        projectId={checked}
        open={checked !== null}
        onOpenChange={(open) => (open ? undefined : setChecked(null))}
      />
      <RemoveProjectDialog project={leaving} onClose={() => setLeaving(null)} />
    </section>
  );
}
