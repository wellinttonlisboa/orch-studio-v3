import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { TerminalToggle } from "@/presentation/features/bottom-panel/TerminalToggle";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

export function StatusBar() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const health = useSystemHealth({ refetchInterval: 30_000 });

  const projectId = useUiStore((s) => s.activeProjectId);
  const agents = useWorkingAgents(true).data ?? [];
  const working = agents.filter((own) => own.projectId === projectId).length;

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
      {working > 0 ? (
        <span className="text-status-blue">{t("shell.status.working", { count: working })}</span>
      ) : null}
      <span className="ml-auto">
        {t("shell.status.version")} {health.data?.version ?? "—"}
      </span>
      <TerminalToggle />
    </footer>
  );
}
