import {
  FolderOpen,
  FolderTree,
  GitBranch,
  GitCommitHorizontal,
  MoreVertical,
  Shield,
  Terminal,
  WandSparkles,
} from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { ProjectHubDoctorDot } from "@/presentation/features/projects/ProjectHubDoctorDot";
import { cn } from "@/presentation/lib/cn";

type ProjectHubCardProps = {
  entry: ProjectHubEntry;
  isActive: boolean;
  onOpen: () => void;
  onOpenTerminal: () => void;
  onDoctor: () => void;
  onInitializeOrch: () => void;
  onRemove: () => void;
  initializePending: boolean;
  openPending: boolean;
};

export function ProjectHubCard({
  entry,
  isActive,
  onOpen,
  onOpenTerminal,
  onDoctor,
  onInitializeOrch,
  onRemove,
  initializePending,
  openPending,
}: ProjectHubCardProps) {
  const { t } = useTranslation();
  const pillKey = `projects.hub.pill.${entry.layout.hubLabel}` as const;
  const gitLabel = entry.git.hasGit ? t("projects.hub.git.present") : t("projects.hub.git.absent");
  const dirtyLabel = entry.git.isClean
    ? t("projects.hub.git.clean")
    : t("projects.hub.git.dirty", { count: entry.git.dirtyChangeCount });
  const doctorSummary =
    entry.doctor.level === "ok"
      ? t("projects.hub.doctor.ok", {
          pass: entry.doctor.passCount,
          total: entry.doctor.totalCount,
        })
      : t("projects.hub.doctor.issues", {
          warn: entry.doctor.warnCount,
          fail: entry.doctor.failCount,
        });

  return (
    <article
      className={cn(
        "flex flex-col rounded-lg border border-border-subtle bg-surface-elevated shadow-xs",
        "ring-1 ring-inset ring-white/5",
        isActive && "ring-white/10",
      )}
      data-testid="hub-project-card"
    >
      <header className="flex items-start gap-3 border-b border-border-hairline px-4 py-3">
        <FolderTree className="mt-0.5 size-4 shrink-0 text-text-muted" aria-hidden />
        <div className="min-w-0 flex-1">
          <p className="truncate font-medium text-text-primary">{entry.displayName}</p>
          <p className="truncate font-mono text-xs text-text-muted tabular-nums">
            {entry.shortPath}
          </p>
        </div>
        <Badge variant="outline" className="shrink-0 font-normal text-text-secondary">
          {t(pillKey)}
        </Badge>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              aria-label={t("projects.hub.overflow")}
              data-testid="hub-project-overflow"
            >
              <MoreVertical className="size-4" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onClick={onRemove}>{t("projects.remove")}</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </header>

      <div className="space-y-2 px-4 py-3 text-xs text-text-secondary">
        <MetaRow
          icon={<GitCommitHorizontal className="size-3.5" />}
          label={`${gitLabel}${entry.git.currentBranch ? ` · ${entry.git.currentBranch}` : ""}`}
        />
        {entry.git.hasGit ? (
          <MetaRow
            icon={<GitBranch className="size-3.5" />}
            label={`${t("projects.hub.git.base")}: ${entry.git.baseBranch ?? "—"} · ${t("projects.hub.git.worktrees", { count: entry.git.worktreeCount })} · ${dirtyLabel}`}
          />
        ) : null}
        <MetaRow
          icon={<Shield className="size-3.5" />}
          label={
            <span className="inline-flex items-center gap-2">
              <ProjectHubDoctorDot level={entry.doctor.level} />
              <span>{doctorSummary}</span>
              {entry.lastActivityLabel ? (
                <span className="text-text-muted">{entry.lastActivityLabel}</span>
              ) : null}
            </span>
          }
        />
        <MetaRow
          icon={<FolderOpen className="size-3.5" />}
          label={t("projects.hub.meta.row", {
            vault: entry.counts.vaultSecretCount,
            cards: entry.counts.activeCards,
            agents: entry.counts.activeAgentSessions,
            orch: entry.layout.orchInitialized
              ? t("projects.hub.meta.orchOk")
              : t("projects.hub.meta.orchMissing"),
          })}
        />
      </div>

      <footer className="flex items-center justify-between gap-2 border-t border-border-hairline px-3 py-2">
        <div className="flex items-center gap-1">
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
          {!entry.layout.orchInitialized ? (
            <HubIconAction
              label={t("projects.hub.action.initializeOrch")}
              icon={<WandSparkles className="size-4" />}
              onClick={onInitializeOrch}
              disabled={initializePending}
            />
          ) : null}
        </div>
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
      </footer>
    </article>
  );
}

function MetaRow({ icon, label }: { icon: ReactNode; label: ReactNode }) {
  return (
    <div className="flex items-center gap-2 tabular-nums">
      <span className="text-text-muted">{icon}</span>
      <span className="min-w-0 truncate">{label}</span>
    </div>
  );
}

export function HubIconAction({
  label,
  icon,
  onClick,
  disabled,
}: {
  label: string;
  icon: ReactNode;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          aria-label={label}
          className="text-text-secondary hover:text-text-primary"
          onClick={onClick}
          disabled={disabled}
        >
          {icon}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
