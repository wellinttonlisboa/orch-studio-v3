import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useStudioTransport } from "@/stores/studioContext";

export function StatusBar() {
  const { t } = useTranslation();
  const transport = useStudioTransport();
  const healthQuery = useQuery({
    queryKey: ["system-health", transport.kind],
    queryFn: () => transport.getSystemHealth(),
    refetchInterval: 30_000,
  });

  const healthLabel = healthQuery.data
    ? t(`health.status.${healthQuery.data.status}`)
    : healthQuery.isError
      ? t("state.error")
      : t("state.loading");

  const transportLabel =
    transport.kind === "tauri_ipc" ? t("transport.tauri_ipc") : t("transport.http");

  const version = healthQuery.data?.version ?? "—";

  return (
    <footer className="flex h-8 shrink-0 items-center gap-6 border-t border-[var(--color-border-subtle)] bg-[var(--color-surface-2)] px-4 text-xs text-[var(--color-text-secondary)]">
      <span>
        {t("shell.status.health")}:{" "}
        <strong className="font-medium text-[var(--color-text-primary)]">{healthLabel}</strong>
      </span>
      <span>
        {t("shell.status.transport")}:{" "}
        <strong className="font-medium text-[var(--color-text-primary)]">{transportLabel}</strong>
      </span>
      <span>
        {t("shell.status.version")}:{" "}
        <strong className="font-medium text-[var(--color-text-primary)]">{version}</strong>
      </span>
    </footer>
  );
}
