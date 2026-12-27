import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useProjects } from "@/application/useCases/useProjects";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { Card } from "@/presentation/components/ui/card";
import { RecentUsage } from "@/presentation/features/home/RecentUsage";
import { useFormats } from "@/presentation/hooks/useFormats";

function KpiTile({ label, value }: { label: string; value: string }) {
  return (
    <Card className="h-full gap-2 border-border bg-card/80 px-4 py-4 shadow-xs">
      <p className="text-xs text-text-secondary">{label}</p>
      <p className="text-lg font-semibold tracking-tight">{value}</p>
    </Card>
  );
}

export function HomeOverview() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const health = useSystemHealth();
  const projects = useProjects();
  const agents = useDetectedAgents();
  const usage = useUsageReport({ period: "7d", projectId: null }).data;
  const formats = useFormats();

  const installedAgents = (agents.data?.agents ?? []).filter((row) => row.installed).length;

  return (
    <div className="mx-auto w-full max-w-6xl space-y-6" data-testid="home-overview">
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <KpiTile label={t("home.kpi.projects")} value={String(projects.data?.length ?? 0)} />
        <KpiTile label={t("home.kpi.agents")} value={String(installedAgents)} />
        <KpiTile
          label={t("home.kpi.health")}
          value={health.data ? t(`health.status.${health.data.status}`) : "—"}
        />
        <KpiTile
          label={t("home.kpi.spend7d")}
          value={usage ? formats.usd(usage.total.costUsd) : "—"}
        />
      </div>
      {usage ? <RecentUsage report={usage} /> : null}
      <p className="text-xs text-text-muted">
        <span>{system.kind === "electron" ? t("transport.electron") : t("transport.http")}</span>
        {health.data ? (
          <>
            {" · "}
            <span>{health.data.version}</span>
          </>
        ) : null}
      </p>
    </div>
  );
}
