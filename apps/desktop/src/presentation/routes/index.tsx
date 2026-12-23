import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { AgentsPanel } from "@/presentation/components/AgentsPanel";
import {
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/presentation/components/ui/card";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";

export const Route = createFileRoute("/")({
  component: OverviewPage,
});

function OverviewPage() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const health = useSystemHealth();

  return (
    <div className="mx-auto max-w-6xl space-y-8">
      <SurfaceCard>
        <CardHeader>
          <CardTitle className="text-2xl">{t("nav.home")}</CardTitle>
          <CardDescription>
            {system.kind === "tauri_ipc" ? t("transport.tauri_ipc") : t("transport.http")}
          </CardDescription>
        </CardHeader>
        {health.data ? (
          <CardContent>
            <dl className="grid gap-3 text-sm sm:grid-cols-3">
              <HealthDatum label={t("shell.status.version")} value={health.data.version} />
              <HealthDatum
                label={t("shell.status.health")}
                value={t(`health.status.${health.data.status}`)}
              />
              <HealthDatum label={t("shell.status.checked_at")} value={health.data.checkedAt} />
            </dl>
          </CardContent>
        ) : null}
      </SurfaceCard>
      <AgentsPanel />
    </div>
  );
}

function HealthDatum({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <SurfaceCard variant="outline" padding="sm" className="h-full">
        <p className="text-xs text-[var(--color-text-secondary)]">{label}</p>
        <p className="mt-1 font-medium">{value}</p>
      </SurfaceCard>
    </div>
  );
}
