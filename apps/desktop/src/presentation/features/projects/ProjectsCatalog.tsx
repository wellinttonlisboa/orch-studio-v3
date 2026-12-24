import { Star } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import { useRemoveProject } from "@/application/useCases/useRemoveProject";
import type { Project } from "@/domain/project/project";
import {
  collectStackTags,
  filterProjectCatalog,
  healthAccentClass,
  kindLabelKey,
  type ProjectCatalogFilterId,
} from "@/domain/project/projectCatalogFilter";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { Empty, EmptyContent, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { Tabs, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

const FILTER_IDS: ProjectCatalogFilterId[] = [
  "all",
  "favorites",
  "recent",
  "needs_setup",
  "repository",
  "standalone_rag",
];

const FILTER_I18N: Record<ProjectCatalogFilterId, string> = {
  all: "projects.catalog.filter.all",
  favorites: "projects.catalog.filter.favorites",
  recent: "projects.catalog.filter.recent",
  needs_setup: "projects.catalog.filter.needsSetup",
  repository: "projects.catalog.filter.repository",
  standalone_rag: "projects.catalog.filter.standaloneRag",
};

type ProjectsCatalogProps = {
  projects: Project[];
  isLoading: boolean;
  isError: boolean;
  activeProjectId: string | null;
  onOpenClone: () => void;
  onOpenStart: () => void;
  onOpenStandaloneRag: () => void;
  onOpenRegister: () => void;
};

type ProjectRowProps = {
  project: Project;
  isActive: boolean;
  viewMode: "cards" | "list" | "compact";
  onActivate: () => void;
  onToggleFavorite: () => void;
  onRemove: () => void;
  removePending: boolean;
  activatePending: boolean;
  favoritePending: boolean;
};

function ProjectRow({
  project,
  isActive,
  viewMode,
  onActivate,
  onToggleFavorite,
  onRemove,
  removePending,
  activatePending,
  favoritePending,
}: ProjectRowProps) {
  const { t } = useTranslation();
  const stripe = cn("border-l-[3px]", healthAccentClass(project.healthStatus));

  const actions = (
    <div className="flex shrink-0 flex-wrap items-center gap-2">
      <Button
        variant="outline"
        size="sm"
        data-testid="catalog-set-active"
        onClick={onActivate}
        disabled={activatePending || isActive}
      >
        {t("projects.setActive")}
      </Button>
      <Button
        variant="destructive"
        size="sm"
        animatedIcon="trash"
        onClick={onRemove}
        disabled={removePending}
      >
        {t("projects.remove")}
      </Button>
    </div>
  );

  const meta = (
    <div className="flex flex-wrap items-center gap-2">
      {isActive ? (
        <Badge variant="secondary" data-testid="catalog-active-badge">
          {t("projects.catalog.activeBadge")}
        </Badge>
      ) : null}
      <Badge variant="outline">{t(kindLabelKey(project.kind))}</Badge>
      <Badge
        variant={project.healthStatus === "ready" ? "secondary" : "outline"}
        className="text-xs"
      >
        {project.healthStatus === "ready"
          ? t("projects.catalog.health.ready")
          : t("projects.catalog.health.needsSetup")}
      </Badge>
      {project.stackTags.slice(0, viewMode === "compact" ? 2 : 4).map((tag) => (
        <Badge key={tag} variant="ghost" className="text-xs">
          {tag}
        </Badge>
      ))}
    </div>
  );

  if (viewMode === "cards") {
    return (
      <Card className={cn("gap-3 py-4 shadow-xs", stripe)} data-testid="catalog-project-row">
        <CardHeader className="px-4 pb-0">
          <div className="flex items-start justify-between gap-2">
            <CardTitle className="text-base">{project.displayName}</CardTitle>
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              aria-label={t("projects.catalog.favoriteToggle")}
              data-testid="catalog-favorite-toggle"
              disabled={favoritePending}
              onClick={onToggleFavorite}
            >
              <Star
                className={cn(
                  "size-4",
                  project.favorite ? "fill-amber-400 text-amber-400" : "text-muted-foreground",
                )}
              />
            </Button>
          </div>
        </CardHeader>
        <CardContent className="space-y-3 px-4">
          <p className="text-xs text-text-secondary">{project.path}</p>
          {meta}
          {actions}
        </CardContent>
      </Card>
    );
  }

  const density = viewMode === "compact" ? "gap-2 px-3 py-2 text-sm" : "gap-3 px-4 py-3";

  return (
    <li
      className={cn("flex flex-wrap items-center justify-between", density, stripe, "bg-card/80")}
      data-testid="catalog-project-row"
    >
      <div className="min-w-0 flex-1 space-y-1">
        <div className="flex items-center gap-2">
          <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label={t("projects.catalog.favoriteToggle")}
            data-testid="catalog-favorite-toggle"
            disabled={favoritePending}
            onClick={onToggleFavorite}
          >
            <Star
              className={cn(
                "size-4",
                project.favorite ? "fill-amber-400 text-amber-400" : "text-muted-foreground",
              )}
            />
          </Button>
          <p className={cn("truncate font-medium", viewMode === "compact" && "text-sm")}>
            {project.displayName}
          </p>
        </div>
        <p className="truncate text-xs text-text-secondary">{project.path}</p>
        {viewMode === "list" ? meta : null}
      </div>
      <div className="flex flex-col items-end gap-2">
        {viewMode === "compact" ? meta : null}
        {actions}
      </div>
    </li>
  );
}

export function ProjectsCatalog({
  projects,
  isLoading,
  isError,
  activeProjectId,
  onOpenClone,
  onOpenStart,
  onOpenStandaloneRag,
  onOpenRegister,
}: ProjectsCatalogProps) {
  const { t } = useTranslation();
  const viewMode = useUiStore((s) => s.projectsViewMode);
  const setViewMode = useUiStore((s) => s.setProjectsViewMode);
  const pageSize = useUiStore((s) => s.projectsPageSize);
  const { activateProject, toggleProjectFavorite } = useProjectCatalogMutations();
  const removeProject = useRemoveProject();

  const [search, setSearch] = useState("");
  const [filterId, setFilterId] = useState<ProjectCatalogFilterId>("all");
  const [stackTag, setStackTag] = useState<string | null>(null);
  const [page, setPage] = useState(0);

  const stackTags = useMemo(() => collectStackTags(projects), [projects]);

  const filtered = useMemo(
    () => filterProjectCatalog(projects, { search, filterId, stackTag }),
    [projects, search, filterId, stackTag],
  );

  const windowEnd = Math.min((page + 1) * pageSize, filtered.length);
  const windowed = filtered.slice(0, windowEnd);
  const hasMore = windowEnd < filtered.length;

  return (
    <section className="mx-auto max-w-6xl space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-semibold">{t("projects.section.title")}</h2>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            animatedIcon="git-branch"
            data-testid="projects-clone-open"
            onClick={onOpenClone}
          >
            {t("projects.catalog.cloneGitHub")}
          </Button>
          <Button variant="outline" animatedIcon="folder" onClick={onOpenStart}>
            {t("projects.start.open")}
          </Button>
          <Button variant="outline" animatedIcon="folder" onClick={onOpenStandaloneRag}>
            {t("projects.standaloneRag.open")}
          </Button>
          <Button animatedIcon="plus" onClick={onOpenRegister}>
            {t("projects.register.open")}
          </Button>
        </div>
      </div>

      <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <Input
          className="max-w-md"
          data-testid="projects-catalog-search"
          value={search}
          onChange={(event) => {
            setSearch(event.target.value);
            setPage(0);
          }}
          placeholder={t("projects.catalog.searchPlaceholder")}
          aria-label={t("projects.catalog.searchPlaceholder")}
        />
        <Tabs
          value={viewMode}
          onValueChange={(value) => setViewMode(value as typeof viewMode)}
          data-testid="projects-view-mode"
        >
          <TabsList>
            <TabsTrigger value="cards" data-testid="view-mode-cards">
              {t("projects.catalog.view.cards")}
            </TabsTrigger>
            <TabsTrigger value="list" data-testid="view-mode-list">
              {t("projects.catalog.view.list")}
            </TabsTrigger>
            <TabsTrigger value="compact" data-testid="view-mode-compact">
              {t("projects.catalog.view.compact")}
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
            variant={filterId === id ? "default" : "outline"}
            onClick={() => {
              setFilterId(id);
              setPage(0);
            }}
          >
            {t(FILTER_I18N[id])}
          </Button>
        ))}
      </div>

      {stackTags.length > 0 ? (
        <Select
          value={stackTag ?? "__all__"}
          onValueChange={(value) => {
            setStackTag(value === "__all__" ? null : value);
            setPage(0);
          }}
        >
          <SelectTrigger className="w-full max-w-xs" data-testid="projects-stack-filter">
            <SelectValue placeholder={t("projects.catalog.stackTag.all")} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="__all__">{t("projects.catalog.stackTag.all")}</SelectItem>
            {stackTags.map((tag) => (
              <SelectItem key={tag} value={tag}>
                {tag}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ) : null}

      <p className="text-sm text-text-secondary" data-testid="projects-catalog-count">
        {t("projects.catalog.showing", { shown: windowed.length, total: filtered.length })}
        <span className="sr-only" data-testid="catalog-window-count">
          {windowed.length}
        </span>
        <span className="sr-only" data-testid="projects-catalog-filtered-total">
          {filtered.length}
        </span>
      </p>

      {isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
      {isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}

      {!isLoading && projects.length === 0 ? (
        <Empty className="w-full border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{t("projects.empty")}</EmptyTitle>
          </EmptyHeader>
          <EmptyContent>
            <Button animatedIcon="plus" size="sm" onClick={onOpenRegister}>
              {t("projects.register.open")}
            </Button>
          </EmptyContent>
        </Empty>
      ) : null}

      {!isLoading && projects.length > 0 && filtered.length === 0 ? (
        <Empty className="w-full border border-dashed">
          <EmptyHeader>
            <EmptyTitle>{t("projects.catalog.noMatches")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      ) : null}

      {windowed.length > 0 && viewMode === "cards" ? (
        <div
          className="grid gap-3 md:grid-cols-2 lg:grid-cols-3"
          data-testid="projects-catalog-window"
        >
          {windowed.map((project) => (
            <ProjectRow
              key={project.id}
              project={project}
              isActive={project.id === activeProjectId}
              viewMode={viewMode}
              onActivate={() => void activateProject.mutateAsync(project.id)}
              onToggleFavorite={() => void toggleProjectFavorite.mutateAsync({ id: project.id })}
              onRemove={() => void removeProject.mutateAsync(project.id)}
              removePending={removeProject.isPending}
              activatePending={activateProject.isPending}
              favoritePending={toggleProjectFavorite.isPending}
            />
          ))}
        </div>
      ) : null}

      {windowed.length > 0 && viewMode !== "cards" ? (
        <Card className="gap-0 border-border bg-card/80 py-0 shadow-xs">
          <ul className="divide-y divide-border-hairline" data-testid="projects-catalog-window">
            {windowed.map((project) => (
              <ProjectRow
                key={project.id}
                project={project}
                isActive={project.id === activeProjectId}
                viewMode={viewMode}
                onActivate={() => void activateProject.mutateAsync(project.id)}
                onToggleFavorite={() => void toggleProjectFavorite.mutateAsync({ id: project.id })}
                onRemove={() => void removeProject.mutateAsync(project.id)}
                removePending={removeProject.isPending}
                activatePending={activateProject.isPending}
                favoritePending={toggleProjectFavorite.isPending}
              />
            ))}
          </ul>
        </Card>
      ) : null}

      {hasMore ? (
        <div className="flex justify-center">
          <Button variant="outline" onClick={() => setPage((p) => p + 1)}>
            {t("projects.catalog.loadMore")}
          </Button>
        </div>
      ) : null}
    </section>
  );
}
