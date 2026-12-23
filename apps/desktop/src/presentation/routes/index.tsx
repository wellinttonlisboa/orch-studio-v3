import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { AgentsPanel } from "@/presentation/components/AgentsPanel";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/presentation/components/ui/card";

export const Route = createFileRoute("/")({
  component: OverviewPage,
});

function OverviewPage() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const health = useSystemHealth();

  return (
    <div className="mx-auto max-w-6xl space-y-8">
      <Card className="border-border/60 bg-card shadow-md backdrop-blur-md">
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
      </Card>
      <AgentsPanel />
    </div>
  );
}

function HealthDatum({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <Card className="h-full gap-4 border-border bg-card/80 px-4 py-4 shadow-xs">
        <p className="text-xs text-[var(--color-text-secondary)]">{label}</p>
        <p className="mt-1 font-medium">{value}</p>
      </Card>
    </div>
  );
}
