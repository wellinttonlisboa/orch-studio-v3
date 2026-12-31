import { useTranslation } from "react-i18next";
import { usePlanLimits } from "@/application/useCases/usage/usePlanLimits";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useFormats } from "@/presentation/hooks/useFormats";

function peak(provider: string, plans: { provider: string; windows: { usedPercent: number }[] }[]) {
  const plan = plans.find((own) => own.provider === provider);
  if (!plan?.windows.length) {
    return 0;
  }
  return Math.round(Math.max(...plan.windows.map((window) => window.usedPercent)));
}

export function WorkspaceUsageFooter() {
  const { t } = useTranslation();
  const formats = useFormats();
  const report = useUsageReport({ period: "today", projectId: null }).data;
  const { limits } = usePlanLimits(true);
  const plans = limits.data ?? [];
  const claude = peak("claude_code", plans);
  const grok = Math.max(peak("grok_build", plans), peak("cursor_cli", plans));

  return (
    <div className="flex flex-col gap-1 border-t border-border-hairline bg-surface-elevated px-2.5 py-2">
      <div className="flex items-center justify-between text-[10.5px] text-text-muted">
        <span>{t("ide.usage.today", { claude, grok })}</span>
        <strong className="text-text-primary">
          {report ? formats.usd(report.total.costUsd) : t("ide.usage.unknown")}
        </strong>
      </div>
      <div className="flex h-1 overflow-hidden rounded-sm bg-surface-canvas">
        <span className="bg-accent-brand" style={{ width: `${claude}%` }} />
        <span className="bg-status-blue" style={{ width: `${grok}%` }} />
      </div>
    </div>
  );
}
