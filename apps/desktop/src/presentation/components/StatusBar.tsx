import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useSystemHealth } from "@/application/useCases/useSystemHealth";
import { Badge } from "@/presentation/components/ui/badge";

export function StatusBar() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const healthQuery = useSystemHealth({ refetchInterval: 30_000 });

  const healthLabel = healthQuery.data
    ? t(`health.status.${healthQuery.data.status}`)
    : healthQuery.isError
      ? t("state.error")
      : t("state.loading");

  const transportLabel =
    system.kind === "tauri_ipc" ? t("transport.tauri_ipc") : t("transport.http");

  const version = healthQuery.data?.version ?? "—";

  const healthVariant = healthQuery.data?.status === "ok" ? "default" : "secondary";

  return (
    <footer className="flex h-[var(--spacing-statusbar)] shrink-0 items-center gap-3 border-t border-[var(--color-border-hairline)] bg-[var(--color-surface-2)]/85 px-4 text-xs text-[var(--color-text-secondary)] backdrop-blur-md">
      <span className="flex items-center gap-2">
        {t("shell.status.health")}
        <Badge variant={healthVariant}>{healthLabel}</Badge>
      </span>
      <span className="hidden sm:inline">
        {t("shell.status.transport")}:{" "}
        <strong className="font-medium text-[var(--color-text-primary)]">{transportLabel}</strong>
      </span>
      <span className="ml-auto">
        {t("shell.status.version")}:{" "}
        <strong className="font-medium text-[var(--color-text-primary)]">{version}</strong>
      </span>
    </footer>
  );
}
