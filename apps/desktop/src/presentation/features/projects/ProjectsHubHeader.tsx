import { FolderPlus } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Badge } from "@/presentation/components/ui/badge";
import { Separator } from "@/presentation/components/ui/separator";
import {
  AddProjectMenu,
  type AddProjectWay,
} from "@/presentation/features/projects/toolbar/AddProjectMenu";

type ProjectsHubHeaderProps = {
  showsArchived: boolean;
  showAddMenu: boolean;
  showCount: boolean;
  countLabel: string | number;
  onAdd: (way: AddProjectWay) => void;
};

/** Projects catalog title row with optional count and add menu. */
export function ProjectsHubHeader({
  showsArchived,
  showAddMenu,
  showCount,
  countLabel,
  onAdd,
}: ProjectsHubHeaderProps) {
  const { t } = useTranslation();

  return (
    <header className="space-y-4" data-testid="projects-hub-header">
      <div className="flex flex-wrap items-start gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg border border-border-hairline bg-surface-elevated text-accent-brand-bright shadow-sm">
          <FolderPlus className="size-4" aria-hidden />
        </span>
        <div className="min-w-0 flex-1 space-y-0.5">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="text-xl font-bold leading-7 tracking-tight">
              {t(showsArchived ? "projects.archived.title" : "projects.hub.title")}
            </h1>
            {showCount ? (
              <Badge
                variant="secondary"
                className="h-6 rounded-full px-2.5 tabular-nums font-medium"
                data-testid="projects-catalog-count"
              >
                {countLabel}
              </Badge>
            ) : null}
          </div>
          {!showsArchived ? (
            <p className="text-sm text-muted-foreground">{t("projects.hub.subtitle")}</p>
          ) : null}
        </div>
        {showAddMenu ? (
          <span className="ml-auto shrink-0">
            <AddProjectMenu onPick={onAdd} />
          </span>
        ) : null}
      </div>
      <Separator />
    </header>
  );
}
