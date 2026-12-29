import { Archive, LayoutGrid, List } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useArchivedProjects } from "@/application/useCases/useProjects";
import type { Project } from "@/domain/project/project";
import { findProjects, isIn, NO_FILTER } from "@/domain/project/projectFilter";
import { orderProjects } from "@/domain/project/projectOrder";
import type { ProjectRow, ProjectViewMode } from "@/domain/project/projectRow";
import { RemoveProjectDialog } from "@/presentation/components/RemoveProjectDialog";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyContent, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Segmented } from "@/presentation/components/ui/segmented";
import { placeOf } from "@/presentation/features/project-health/healthPlace";
import { ProjectHealthDialog } from "@/presentation/features/project-health/ProjectHealthDialog";
import { ArchivedProjects } from "@/presentation/features/projects/ArchivedProjects";
import { ProjectHubCard } from "@/presentation/features/projects/ProjectHubCard";
import { ProjectsEmptyState } from "@/presentation/features/projects/ProjectsEmptyState";
import { ProjectsHubHeader } from "@/presentation/features/projects/ProjectsHubHeader";
import { ProjectTable } from "@/presentation/features/projects/ProjectTable";
import type { AddProjectWay } from "@/presentation/features/projects/toolbar/AddProjectMenu";
import { ProjectOrderMenu } from "@/presentation/features/projects/toolbar/ProjectOrderMenu";
import { ProjectSearch } from "@/presentation/features/projects/toolbar/ProjectSearch";
import { ProjectSituations } from "@/presentation/features/projects/toolbar/ProjectSituations";
import { useProjectActions } from "@/presentation/features/projects/useProjectActions";
import { useProjectRows } from "@/presentation/features/projects/useProjectRows";
import { useUiStore } from "@/stores/uiStore";

type ProjectsHubProps = {
  activeProjectId: string | null;
  onAdd: (way: AddProjectWay) => void;
};

/** Every project, what happens in each one, and the ways to find and to open them. */
export function ProjectsHub({ activeProjectId, onAdd }: ProjectsHubProps) {
  const { t } = useTranslation();
  const { rows, isLoading, isError, isSuccess } = useProjectRows();
  const archived = useArchivedProjects().data?.length ?? 0;
  const list = useUiStore((s) => s.projectsViewMode) === "list";
  const setViewMode = useUiStore((s) => s.setProjectsViewMode);
  const order = useUiStore((s) => s.projectsOrder);
  const setOrder = useUiStore((s) => s.setProjectsOrder);
  const [filter, setFilter] = useState(NO_FILTER);
  const [showsArchived, setShowsArchived] = useState(false);
  const [checked, setChecked] = useState<string | null>(null);
  const [leaving, setLeaving] = useState<Project | null>(null);
  const checkedRow = rows.find((own) => own.project.id === checked);
  const actions = useProjectActions({ check: setChecked, askToRemove: setLeaving });

  // With one project there is nothing to look for.
  const filters = rows.length > 1 && !showsArchived;
  const { situation } = filter;
  const found = useMemo(
    () => (filters ? findProjects(rows, filter, Date.now()) : rows),
    [filter, filters, rows],
  );
  const shown = useMemo(
    () =>
      orderProjects(
        filters && situation ? found.filter((row) => isIn(row, situation)) : found,
        order,
      ),
    [filters, found, order, situation],
  );
  const pinned = shown.filter((row) => row.project.favorite);
  const others = shown.filter((row) => !row.project.favorite);
  const count = showsArchived
    ? archived
    : shown.length < rows.length
      ? t("projects.filter.of", { found: shown.length, total: rows.length })
      : rows.length;

  const grid = (own: ProjectRow[]) => (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,380px),1fr))] gap-4">
      {own.map((row) => (
        <ProjectHubCard
          key={row.project.id}
          row={row}
          active={row.project.id === activeProjectId}
          actions={actions}
        />
      ))}
    </div>
  );

  const showCount = typeof count === "string" || (typeof count === "number" && count > 0);
  const showAddMenu = showsArchived || rows.length > 0;

  return (
    <section
      className={
        rows.length === 0 && !showsArchived && isSuccess
          ? "flex min-h-[min(72vh,640px)] min-w-0 flex-col gap-4"
          : "min-w-0 space-y-4"
      }
    >
      <ProjectsHubHeader
        showsArchived={showsArchived}
        showAddMenu={showAddMenu}
        showCount={showCount}
        countLabel={count}
        onAdd={onAdd}
      />
      {filters ? (
        <div className="flex flex-wrap items-start gap-2.5">
          <ProjectSearch
            rows={rows}
            filter={filter}
            found={found.length}
            onChange={setFilter}
            onOpen={(projectId) => void actions.open(projectId)}
          />
          {/* In the list the titles of the columns do it. */}
          {list ? null : <ProjectOrderMenu order={order} onChange={setOrder} />}
          <Segmented<ProjectViewMode>
            label={t("projects.catalog.view.label")}
            value={list ? "list" : "cards"}
            onChange={setViewMode}
            options={[
              { value: "cards", label: t("projects.catalog.view.cards"), icon: LayoutGrid },
              { value: "list", label: t("projects.catalog.view.list"), icon: List },
            ]}
            className="h-9"
            data-testid="view-mode"
          />
        </div>
      ) : null}
      {filters || archived > 0 || showsArchived ? (
        <div className="flex flex-wrap items-center gap-2">
          {filters ? (
            <ProjectSituations
              rows={found}
              value={situation}
              onChange={(next) => setFilter({ ...filter, situation: next })}
            />
          ) : null}
          {archived > 0 || showsArchived ? (
            <Button
              size="sm"
              variant="ghost"
              className="ml-auto text-xs"
              data-testid="projects-archived"
              onClick={() => setShowsArchived(!showsArchived)}
            >
              {showsArchived ? null : <Archive aria-hidden />}
              {showsArchived
                ? t("projects.archived.back")
                : t("projects.archived.show", { count: archived })}
            </Button>
          ) : null}
        </div>
      ) : null}

      {showsArchived ? <ArchivedProjects /> : null}
      {isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
      {!showsArchived && isSuccess && shown.length === 0 ? (
        rows.length === 0 ? (
          <ProjectsEmptyState onSelect={onAdd} />
        ) : (
          <Empty className="border border-dashed">
            <EmptyHeader>
              <EmptyTitle>{t("projects.filter.none")}</EmptyTitle>
            </EmptyHeader>
            <EmptyContent>
              <Button size="sm" variant="docked" onClick={() => setFilter(NO_FILTER)}>
                {t("projects.filter.clear")}
              </Button>
            </EmptyContent>
          </Empty>
        )
      ) : null}
      {showsArchived || shown.length === 0 ? null : (
        <div className="space-y-4" data-testid="projects-catalog-window">
          {list && filters ? (
            <ProjectTable
              rows={shown}
              activeProjectId={activeProjectId}
              order={order}
              onOrder={setOrder}
              actions={actions}
            />
          ) : (
            [
              { id: "pinned", own: pinned },
              { id: "others", own: others },
            ].map(({ id, own }) =>
              own.length > 0 ? (
                <section key={id} className="space-y-2.5">
                  {pinned.length > 0 ? (
                    <h2 className="text-[13px] font-semibold text-text-secondary">
                      {t(`projects.${id}`)}
                    </h2>
                  ) : null}
                  {grid(own)}
                </section>
              ) : null,
            )
          )}
        </div>
      )}

      {checkedRow ? (
        <ProjectHealthDialog
          project={checkedRow.project}
          place={placeOf(checkedRow.entry)}
          onClose={() => setChecked(null)}
        />
      ) : null}
      <RemoveProjectDialog project={leaving} onClose={() => setLeaving(null)} />
    </section>
  );
}
