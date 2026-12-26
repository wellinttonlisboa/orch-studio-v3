import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useExportSupportBundle } from "@/application/useCases/settings/useExportSupportBundle";
import { Button } from "@/presentation/components/ui/button";

function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} KB`;
  }
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function SettingsObservabilitySection() {
  const { t } = useTranslation();
  const { supportBundle } = useGateways();
  const exportBundle = useExportSupportBundle();

  const previewQuery = useQuery({
    queryKey: ["supportBundle", "preview", supportBundle.kind],
    queryFn: () => supportBundle.fetchSupportBundle(),
    staleTime: 60_000,
  });

  const bundle = previewQuery.data;

  return (
    <div
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="settings-observability"
    >
      <div className="space-y-1">
        <h2 className="text-sm font-medium text-text-primary">
          {t("settings.observability.title")}
        </h2>
        <p className="text-sm text-text-secondary">{t("settings.observability.subtitle")}</p>
      </div>
      {previewQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("settings.loading")}</p>
      ) : bundle ? (
        <dl className="grid gap-2 text-sm sm:grid-cols-2">
          <div>
            <dt className="text-text-muted">{t("settings.observability.diskUsage")}</dt>
            <dd className="font-medium" data-testid="settings-observability-disk-usage">
              {formatBytes(bundle.configDiskUsageBytes)}
            </dd>
          </div>
          <div>
            <dt className="text-text-muted">{t("settings.observability.configEntries")}</dt>
            <dd className="font-medium">{bundle.configEntriesScanned}</dd>
          </div>
          <div>
            <dt className="text-text-muted">{t("settings.observability.worktrees")}</dt>
            <dd className="font-medium">{bundle.worktreeCount}</dd>
          </div>
          <div>
            <dt className="text-text-muted">{t("settings.observability.journalErrors")}</dt>
            <dd className="font-medium">{bundle.journalErrorCountRecent}</dd>
          </div>
        </dl>
      ) : (
        <p className="text-sm text-destructive" role="alert">
          {t("settings.observability.previewError")}
        </p>
      )}
      <Button
        variant="secondary"
        disabled={exportBundle.isPending}
        data-testid="settings-observability-export"
        onClick={() => exportBundle.mutate()}
      >
        {t("settings.observability.export")}
      </Button>
    </div>
  );
}
