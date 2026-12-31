import { Link } from "@tanstack/react-router";
import { CheckCircle2, FolderGit2, GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useNeedsYouSnapshot } from "@/application/useCases/needsYou/useNeedsYouSnapshot";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { useAdditionalRoots } from "@/application/useCases/worktree/useAdditionalRoots";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

export function IdeStatusBar() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const health = useSystemHealth({ refetchInterval: 30_000 });
  const projectId = useUiStore((s) => s.activeProjectId);
  const cardId = useIdeStore((s) => s.selectedCardId);
  const status = useCardGitStatus(projectId, cardId).data;
  const agents = useWorkingAgents(true).data ?? [];
  const live = useCardLiveRun(projectId, cardId ?? "").data;
  const listed = agents.filter((own) => own.projectId === projectId);
  const liveMissing =
    live?.status === "running" && Boolean(cardId) && !listed.some((own) => own.run.id === live.id);
  const working = listed.length + (liveMissing ? 1 : 0);
  const needs = useNeedsYouSnapshot(projectId);
  const roots = useAdditionalRoots(projectId).data ?? [];
  const root = roots[0];
  const version = health.data?.version ?? "";
  const sidecar = version.split(".")[0] || version;

  return (
    <footer className="flex h-6 shrink-0 items-center justify-between border-t border-border-hairline bg-surface-elevated px-2.5 text-[11px] text-text-muted">
      <div className="flex items-center gap-3">
        {status ? (
          <Link
            to="/git"
            search={{ card: status.cardId }}
            className="flex items-center gap-1 font-medium text-accent-brand"
            data-testid="status-card-git"
          >
            <GitBranch className="size-3" aria-hidden />
            {status.branch}
          </Link>
        ) : null}
        {status ? (
          <span className="flex items-center gap-1">
            <FolderGit2 className="size-3" aria-hidden />
            {status.path}
          </span>
        ) : null}
        {status ? (
          <span>{t("ide.status.aheadBehind", { ahead: status.ahead, behind: status.behind })}</span>
        ) : null}
        <span className="flex items-center gap-1 font-medium text-status-emerald">
          <CheckCircle2 className="size-3" aria-hidden />
          {t("ide.status.agents", { count: working })}
        </span>
        <span>
          {status?.pullRequest
            ? t(`cardGit.checks.${status.pullRequest.checks}`, {
                defaultValue: t("cardGit.checks.none"),
              })
            : t("cardGit.checks.none")}
        </span>
        <span className="sr-only">{t("shell.status.health")}</span>
        <span className="sr-only">
          {health.data ? t(`health.status.${health.data.status}`) : t("state.loading")}
        </span>
        <span className="sr-only">
          {t(system.kind === "electron" ? "transport.electron" : "transport.http")}
        </span>
      </div>
      <div className="flex items-center gap-3">
        {root ? (
          <span>
            {t("ide.status.additionalRoot", {
              name: root.label,
              mode: root.readOnly ? t("ide.status.readOnly") : t("ide.status.readWrite"),
            })}
          </span>
        ) : null}
        <span>{t("ide.status.needsYou", { count: needs.total })}</span>
        <span>{t("ide.status.sidecar", { version: sidecar || t("ide.usage.unknown") })}</span>
        <span className="sr-only">{health.data?.version ?? ""}</span>
      </div>
    </footer>
  );
}
