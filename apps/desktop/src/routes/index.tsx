import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { AgentsPanel } from "@/components/AgentsPanel";
import { useStudioTransport } from "@/stores/studioContext";

export const Route = createFileRoute("/")({
  component: OverviewPage,
});

function OverviewPage() {
  const { t } = useTranslation();
  const transport = useStudioTransport();
  const health = useQuery({
    queryKey: ["system-health", transport.kind],
    queryFn: () => transport.getSystemHealth(),
  });

  return (
    <div className="mx-auto max-w-6xl space-y-8">
      <section className="rounded-xl border border-[var(--color-border-subtle)] bg-[var(--color-surface-0)] p-6">
        <h1 className="text-2xl font-semibold tracking-tight">{t("nav.home")}</h1>
        <p className="mt-2 text-sm text-[var(--color-text-secondary)]">
          {transport.kind === "tauri_ipc" ? t("transport.tauri_ipc") : t("transport.http")}
        </p>
        {health.data ? (
          <dl className="mt-4 grid gap-3 text-sm sm:grid-cols-3">
            <HealthDatum label={t("shell.status.version")} value={health.data.version} />
            <HealthDatum
              label={t("shell.status.health")}
              value={t(`health.status.${health.data.status}`)}
            />
            <HealthDatum label={t("shell.status.checked_at")} value={health.data.checked_at} />
          </dl>
        ) : null}
      </section>
      <AgentsPanel />
    </div>
  );
}

function HealthDatum({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] p-3">
      <dt className="text-xs text-[var(--color-text-secondary)]">{label}</dt>
      <dd className="mt-1 font-medium">{value}</dd>
    </div>
  );
}
