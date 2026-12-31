import { Link, useRouterState } from "@tanstack/react-router";
import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useActionsOfProject } from "@/application/useCases/projectAction/useActionsOfProject";
import { useProjectOverrides } from "@/application/useCases/settings/useProjectOverrides";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { useCardWorktreeStatuses } from "@/application/useCases/worktree/useCardWorktreeStatuses";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

export function StatusBar() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const health = useSystemHealth({ refetchInterval: 30_000 });

  const projectId = useUiStore((s) => s.activeProjectId);
  const agents = useWorkingAgents(true).data ?? [];
  const working = agents.filter((own) => own.projectId === projectId).length;
  const location = useRouterState({
    select: (state) => ({
      search: state.location.search as { card?: string },
      pathname: state.location.pathname,
    }),
  });
  const worktrees = useCardWorktreeStatuses(projectId).data ?? [];
  const boardCard = location.pathname.startsWith("/board/")
    ? location.pathname.slice("/board/".length).split("/")[0] || null
    : null;
  const cardId = location.search.card ?? boardCard ?? worktrees[0]?.cardId ?? null;
  const cardGit = useCardGitStatus(projectId, cardId).data;

  const project = useProjectOverrides().data?.find((own) => own.projectId === projectId);
  const toConfirm = project?.commandsToConfirm ?? 0;
  const inActions = useActionsOfProject(projectId).some((own) => !own.trusted);

  const label = health.data
    ? t(`health.status.${health.data.status}`)
    : t(health.isError ? "state.error" : "state.loading");
  const transport = t(system.kind === "electron" ? "transport.electron" : "transport.http");

  return (
    <footer className="flex h-statusbar shrink-0 items-center gap-4 border-t border-border-hairline bg-surface-docked/70 px-3.5 text-xs text-text-secondary">
      <span className="flex items-center gap-1.5">
        <span
          aria-hidden
          className={cn(
            "size-[7px] rounded-full bg-status-amber",
            health.data?.status === "ok" && "bg-status-emerald",
            health.isError && "bg-status-rose",
          )}
        />
        <span className="sr-only">{t("shell.status.health")}</span>
        {label}
      </span>
      <span className="hidden sm:inline">{transport}</span>
      {cardGit ? (
        <Link
          to="/git"
          search={{ card: cardGit.cardId }}
          className="flex items-center gap-1.5 font-mono"
          data-testid="status-card-git"
        >
          <GitBranch className="size-3.5" aria-hidden />
          <span>{cardGit.branch}</span>
          <span>
            {t("cardGit.statusAheadBehind", { ahead: cardGit.ahead, behind: cardGit.behind })}
          </span>
        </Link>
      ) : null}
      {working > 0 ? (
        <span className="text-status-blue">{t("shell.status.working", { count: working })}</span>
      ) : null}
      {toConfirm > 0 ? (
        <Link
          to="/settings"
          search={
            inActions
              ? { scope: "project", section: "project", setting: "project.actions" }
              : { scope: "project", section: "stageHooks" }
          }
          className="text-status-amber hover:underline"
          data-testid="status-commands-to-confirm"
        >
          {t("shell.status.commandsToConfirm", { count: toConfirm })}
        </Link>
      ) : null}
      <span className="ml-auto">
        {t("shell.status.version")} {health.data?.version ?? "—"}
      </span>
    </footer>
  );
}
