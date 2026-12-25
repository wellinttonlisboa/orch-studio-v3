import {
  FolderOpen,
  FolderTree,
  GitBranch,
  GitCommitHorizontal,
  Shield,
  Terminal,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { HubIconAction } from "@/presentation/features/projects/ProjectHubCard";
import { ProjectHubDoctorDot } from "@/presentation/features/projects/ProjectHubDoctorDot";
import { cn } from "@/presentation/lib/cn";

type ProjectHubListRowProps = {
  entry: ProjectHubEntry;
  isActive: boolean;
  onOpen: () => void;
  onOpenTerminal: () => void;
  onDoctor: () => void;
  openPending: boolean;
  className?: string;
};

export function ProjectHubListRow({
  entry,
  isActive,
  onOpen,
  onOpenTerminal,
  onDoctor,
  openPending,
  className,
}: ProjectHubListRowProps) {
  const { t } = useTranslation();
  const pillKey = `projects.hub.pill.${entry.layout.hubLabel}` as const;
  const dirtyLabel = entry.git.isClean
    ? t("projects.hub.git.clean")
    : t("projects.hub.git.dirty", { count: entry.git.dirtyChangeCount });

  return (
    <div
      className={cn(
        "flex items-center justify-between gap-3 rounded-md border border-border-hairline bg-surface-elevated px-4 py-3",
        isActive && "ring-1 ring-white/10",
        className,
      )}
      data-testid="catalog-project-row"
    >
      <div className="flex min-w-0 flex-1 items-center gap-3">
        <FolderTree className="size-4 shrink-0 text-text-muted" aria-hidden />
        <div className="min-w-0 flex-1">
          <Badge variant="outline" className="mb-1 font-normal text-[10px] text-text-secondary">
            {t(pillKey)}
          </Badge>
          <p className="truncate font-medium text-text-primary">{entry.displayName}</p>
          <p className="truncate font-mono text-xs text-text-muted tabular-nums">
            {entry.shortPath}
          </p>
          {entry.git.hasGit ? (
            <p className="mt-1 flex items-center gap-1.5 truncate text-xs text-text-secondary tabular-nums">
              <GitCommitHorizontal className="size-3 shrink-0" aria-hidden />
              <span>{entry.git.currentBranch ?? "—"}</span>
              <GitBranch className="size-3 shrink-0" aria-hidden />
              <span>
                {t("projects.hub.git.base")}: {entry.git.baseBranch ?? "—"}
              </span>
              <Badge variant="outline" className="h-5 font-normal text-[10px]">
                {dirtyLabel}
              </Badge>
              <ProjectHubDoctorDot level={entry.doctor.level} />
            </p>
          ) : (
            <p className="mt-1 flex items-center gap-2 text-xs text-text-secondary">
              <ProjectHubDoctorDot level={entry.doctor.level} />
              <span>{t("projects.hub.git.absent")}</span>
            </p>
          )}
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-1">
        <HubIconAction
          label={t("projects.hub.action.terminal")}
          icon={<Terminal className="size-4" />}
          onClick={onOpenTerminal}
        />
        <HubIconAction
          label={t("projects.hub.action.doctor")}
          icon={<Shield className="size-4" />}
          onClick={onDoctor}
        />
        <Button
          size="sm"
          className="gap-1.5"
          data-testid="hub-project-open"
          onClick={onOpen}
          disabled={openPending}
        >
          <FolderOpen className="size-4" aria-hidden />
          {t("projects.hub.action.open")}
        </Button>
      </div>
    </div>
  );
}
