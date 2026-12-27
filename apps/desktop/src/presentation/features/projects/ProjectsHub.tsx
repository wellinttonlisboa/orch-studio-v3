import { useNavigate } from "@tanstack/react-router";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useInitializeProject } from "@/application/useCases/projects/useInitializeProject";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { useRemoveProject } from "@/application/useCases/useRemoveProject";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import {
  filterProjectHub,
  type ProjectHubFilterId,
  type ProjectHubViewMode,
} from "@/domain/project/projectHubFilter";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { ProjectHubCard } from "@/presentation/features/projects/ProjectHubCard";
import { ProjectHubDoctorDialog } from "@/presentation/features/projects/ProjectHubDoctorDialog";
import { ProjectHubListRow } from "@/presentation/features/projects/ProjectHubListRow";
import { useUiStore } from "@/stores/uiStore";

const FILTER_IDS: ProjectHubFilterId[] = ["all", "initialized", "needs_attention"];

const FILTER_I18N: Record<ProjectHubFilterId, string> = {
  all: "projects.hub.filter.all",
  initialized: "projects.hub.filter.initialized",
  needs_attention: "projects.hub.filter.needsAttention",
};

type ProjectsHubProps = {
  activeProjectId: string | null;
  onOpenClone: () => void;
  onOpenRegister: () => void;
};

const CARD_ROW_HEIGHT = 280;
const LIST_ROW_HEIGHT = 96;
const MD_BREAKPOINT_PX = 768;

function useHubCardColumns() {
  const [columns, setColumns] = useState(2);

  useEffect(() => {
    const media = window.matchMedia(`(min-width: ${MD_BREAKPOINT_PX}px)`);
    const update = () => setColumns(media.matches ? 2 : 1);
    update();
    media.addEventListener("change", update);
    return () => media.removeEventListener("change", update);
  }, []);

  return columns;
}

export function ProjectsHub({ activeProjectId, onOpenClone, onOpenRegister }: ProjectsHubProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const terminals = useBottomTerminals();
  const hubQuery = useProjectsHub();
  const { activateProject } = useProjectCatalogMutations();
  const removeProject = useRemoveProject();
  const initializeProject = useInitializeProject();
  const cardColumns = useHubCardColumns();

  const viewMode = useUiStore((s) =>
    s.projectsViewMode === "list" ? "list" : "cards",
  ) as ProjectHubViewMode;
  const setViewMode = useUiStore((s) => s.setProjectsViewMode);

  const [search, setSearch] = useState("");
  const [filterId, setFilterId] = useState<ProjectHubFilterId>("all");
  const [doctorProjectId, setDoctorProjectId] = useState<string | null>(null);
  const [doctorOpen, setDoctorOpen] = useState(false);

  const entries = hubQuery.data ?? [];
  const filtered = useMemo(
    () => filterProjectHub(entries, { search, filterId }),
    [entries, search, filterId],
  );

  const scrollerRef = useRef<HTMLDivElement>(null);
  const cardRowCount = Math.ceil(filtered.length / cardColumns);
  const virtualCount = viewMode === "cards" ? cardRowCount : filtered.length;
  const virtualizer = useVirtualizer({
    count: virtualCount,
    getScrollElement: () => scrollerRef.current,
    estimateSize: () => (viewMode === "cards" ? CARD_ROW_HEIGHT : LIST_ROW_HEIGHT),
    overscan: 6,
  });

  const openProject = async (entry: ProjectHubEntry) => {
    await activateProject.mutateAsync(entry.id);
    await navigate({ to: "/board" });
  };

  const openTerminal = async (entry: ProjectHubEntry) => {
    await activateProject.mutateAsync(entry.id);
    terminals.open({ type: "project", projectId: entry.id });
  };

  const runInitialize = async (entry: ProjectHubEntry) => {
    await initializeProject.mutateAsync({ path: entry.path, initGit: !entry.git.hasGit });
    await hubQuery.refetch();
  };

  return (
    <section className="flex h-full min-h-0 flex-col bg-surface-docked">
      <div className="shrink-0 space-y-4 border-b border-border-hairline px-6 py-5">
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 className="text-xl font-semibold tracking-tight">{t("projects.hub.title")}</h2>
            <p className="text-sm text-text-muted tabular-nums">
              {t("projects.hub.repoCount", { count: entries.length })}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" data-testid="projects-clone-open" onClick={onOpenClone}>
              {t("projects.catalog.cloneGitHub")}
            </Button>
            <Button data-testid="projects-hub-add" animatedIcon="plus" onClick={onOpenRegister}>
              {t("projects.hub.addProject")}
            </Button>
          </div>
        </div>

        <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
          <Input
            className="max-w-xl bg-surface-interactive"
            data-testid="projects-catalog-search"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            placeholder={t("projects.hub.searchPlaceholder")}
            aria-label={t("projects.hub.searchPlaceholder")}
          />
          <Tabs
            value={viewMode}
            onValueChange={(value) => setViewMode(value as "cards" | "list")}
            data-testid="projects-view-mode"
          >
            <TabsList>
              <TabsTrigger value="cards" data-testid="view-mode-cards">
                {t("projects.catalog.view.cards")}
              </TabsTrigger>
              <TabsTrigger value="list" data-testid="view-mode-list">
                {t("projects.catalog.view.list")}
              </TabsTrigger>
            </TabsList>
          </Tabs>
        </div>

        <div className="flex flex-wrap gap-2">
          {FILTER_IDS.map((id) => (
            <Button
              key={id}
              type="button"
              size="sm"
              variant={filterId === id ? "secondary" : "ghost"}
              onClick={() => setFilterId(id)}
            >
              {t(FILTER_I18N[id])}
            </Button>
          ))}
        </div>

        <p className="text-xs text-text-muted tabular-nums" data-testid="projects-catalog-count">
          {t("projects.hub.showing", { shown: filtered.length, total: entries.length })}
          <span className="sr-only" data-testid="projects-catalog-filtered-total">
            {filtered.length}
          </span>
          <span className="sr-only" data-testid="catalog-window-count">
            {filtered.length}
          </span>
        </p>
      </div>

      <div ref={scrollerRef} className="min-h-0 flex-1 overflow-y-auto px-6 py-4">
        {hubQuery.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
        {hubQuery.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}

        {!hubQuery.isLoading && entries.length === 0 ? (
          <Empty className="border border-dashed">
            <EmptyHeader>
              <EmptyTitle>{t("projects.empty")}</EmptyTitle>
            </EmptyHeader>
          </Empty>
        ) : null}

        {!hubQuery.isLoading && entries.length > 0 && filtered.length === 0 ? (
          <Empty className="border border-dashed">
            <EmptyHeader>
              <EmptyTitle>{t("projects.catalog.noMatches")}</EmptyTitle>
            </EmptyHeader>
          </Empty>
        ) : null}

        {filtered.length > 0 ? (
          <div
            className="relative w-full"
            style={{ height: virtualizer.getTotalSize() }}
            data-testid="projects-catalog-window"
          >
            {virtualizer.getVirtualItems().map((virtualRow) => (
              <div
                key={virtualRow.key}
                className="absolute left-0 top-0 w-full"
                style={{ transform: `translateY(${virtualRow.start}px)` }}
              >
                {viewMode === "cards" ? (
                  <div
                    className="grid gap-3 pb-3"
                    style={{ gridTemplateColumns: `repeat(${cardColumns}, minmax(0, 1fr))` }}
                  >
                    {Array.from({ length: cardColumns }, (_, column) => {
                      const slotKey = `row-${virtualRow.index}-col-${column}`;
                      const entry = filtered[virtualRow.index * cardColumns + column];
                      if (!entry) {
                        return <div key={slotKey} />;
                      }
                      return (
                        <ProjectHubCard
                          key={entry.id}
                          entry={entry}
                          isActive={entry.id === activeProjectId}
                          onOpen={() => void openProject(entry)}
                          onOpenTerminal={() => void openTerminal(entry)}
                          onDoctor={() => {
                            setDoctorProjectId(entry.id);
                            setDoctorOpen(true);
                          }}
                          onInitialize={() => void runInitialize(entry)}
                          onRemove={() => void removeProject.mutateAsync(entry.id)}
                          initializePending={initializeProject.isPending}
                          openPending={activateProject.isPending}
                        />
                      );
                    })}
                  </div>
                ) : (
                  <ProjectHubListRow
                    entry={filtered[virtualRow.index]}
                    isActive={filtered[virtualRow.index].id === activeProjectId}
                    onOpen={() => void openProject(filtered[virtualRow.index])}
                    onOpenTerminal={() => void openTerminal(filtered[virtualRow.index])}
                    onDoctor={() => {
                      setDoctorProjectId(filtered[virtualRow.index].id);
                      setDoctorOpen(true);
                    }}
                    openPending={activateProject.isPending}
                    className="mb-2"
                  />
                )}
              </div>
            ))}
          </div>
        ) : null}
      </div>

      <ProjectHubDoctorDialog
        projectId={doctorProjectId}
        open={doctorOpen}
        onOpenChange={setDoctorOpen}
      />
    </section>
  );
}
