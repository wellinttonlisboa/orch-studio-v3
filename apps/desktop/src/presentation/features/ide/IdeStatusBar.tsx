import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { StatusDot } from "@/presentation/components/common/StatusDot";
import { TerminalToggle } from "@/presentation/features/bottom-panel/TerminalToggle";
import { UsagePopover } from "@/presentation/features/usage/UsagePopover";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useIdeStore } from "@/stores/ideStore";
import { useUiStore } from "@/stores/uiStore";

function peak(provider: string, plans: { provider: string; windows: { usedPercent: number }[] }[]) {
  const plan = plans.find((own) => own.provider === provider);
  if (!plan?.windows.length) {
    return 0;
  }
  return Math.round(Math.max(...plan.windows.map((window) => window.usedPercent)));
}

export function IdeStatusBar() {
  const { t } = useTranslation();
  const formats = useFormats();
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
  const report = useUsageReport({ period: "today", projectId: null }).data;
  const { limits } = usePlanLimits(true);
  const plans = limits.data ?? [];
  const claude = peak("claude_code", plans);
  const grok = Math.max(peak("grok_build", plans), peak("cursor_cli", plans));
  const used = Math.max(claude, grok);
  const version = health.data?.version ?? "";
  const sidecar = version.split(".")[0] || version;

  return (
    <footer className="tabular-metrics flex h-statusbar shrink-0 items-center justify-between border-t border-border-hairline bg-surface-frame px-3 text-[11.5px] text-text-muted">
      <div className="flex items-center gap-3.5">
        <span>{t("ide.status.used", { percent: used })}</span>
        <span>{t("ide.status.claude", { percent: claude })}</span>
        <span>{t("ide.status.grok", { percent: grok })}</span>
        <span>
          {report
            ? t("ide.status.todayCost", { cost: formats.usd(report.total.costUsd) })
            : t("ide.usage.unknown")}
        </span>
        <UsagePopover />
      </div>
      <div className="flex items-center gap-3.5">
        <TerminalToggle />
        {status ? (
          <span className="flex items-center gap-1">
            <GitBranch className="size-3" strokeWidth={1.75} aria-hidden />
            {status.branch}
          </span>
        ) : null}
        <span className="flex items-center gap-1">
          <StatusDot tone="green" />
          {t("ide.status.agents", { count: working })}
        </span>
        <span>{t("ide.status.sidecar", { version: sidecar || t("ide.usage.unknown") })}</span>
      </div>
    </footer>
  );
}
