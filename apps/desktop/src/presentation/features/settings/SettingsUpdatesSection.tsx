import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useAppUpdate } from "@/application/useCases/useAppUpdate";
import { DESKTOP_APP_VERSION } from "@/domain/app/desktopAppVersion";
import { Button } from "@/presentation/components/ui/button";
import { Progress } from "@/presentation/components/ui/progress";

function statusMessageKey(
  phase: string,
):
  | "idle"
  | "checking"
  | "upToDate"
  | "available"
  | "downloading"
  | "readyToRestart"
  | "unavailable"
  | "error" {
  switch (phase) {
    case "idle":
      return "idle";
    case "checking":
      return "checking";
    case "up-to-date":
      return "upToDate";
    case "available":
      return "available";
    case "downloading":
      return "downloading";
    case "ready-to-restart":
      return "readyToRestart";
    case "unavailable":
      return "unavailable";
    default:
      return "error";
  }
}

export function SettingsUpdatesSection() {
  const { t } = useTranslation();
  const { system } = useGateways();
  const { status, check, install, restart, isSupported } = useAppUpdate();

  const statusKey = statusMessageKey(status.phase);
  const unavailableStatusKey =
    system.kind === "electron" && !isSupported
      ? "settings.updates.status.notConfigured"
      : "settings.updates.status.unavailable";
  const showCheck = isSupported && status.phase !== "checking" && status.phase !== "downloading";
  const showInstall = isSupported && status.phase === "available";
  const showRestart = isSupported && status.phase === "ready-to-restart";

  return (
    <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <h2 className="text-sm font-medium text-text-primary">{t("settings.updates.title")}</h2>
      <p className="text-sm text-text-secondary">{t("settings.updates.subtitle")}</p>
      <dl className="grid gap-2 text-sm sm:grid-cols-2">
        <div>
          <dt className="text-text-secondary">{t("settings.updates.currentVersion")}</dt>
          <dd className="font-mono text-text-primary">{DESKTOP_APP_VERSION}</dd>
        </div>
        <div>
          <dt className="text-text-secondary">{t("settings.updates.statusLabel")}</dt>
          <dd className="text-text-primary">
            {status.phase === "available"
              ? t("settings.updates.status.available", { version: status.update.version })
              : status.phase === "unavailable"
                ? t(unavailableStatusKey)
                : t(`settings.updates.status.${statusKey}`)}
          </dd>
        </div>
      </dl>
      {status.phase === "available" && status.update.notes ? (
        <p className="whitespace-pre-wrap rounded-md border border-border-hairline bg-surface-1 p-3 text-sm text-text-secondary">
          {status.update.notes}
        </p>
      ) : null}
      {status.phase === "downloading" ? (
        <DownloadProgress percent={status.percent} label={t("settings.updates.progress")} />
      ) : null}
      {status.phase === "error" ? (
        <p className="text-sm text-destructive" role="alert">
          {status.message}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-2">
        {showCheck ? (
          <Button
            type="button"
            variant="outline"
            animatedIcon="refresh"
            onClick={() => void check()}
          >
            {t("settings.updates.check")}
          </Button>
        ) : null}
        {showInstall && status.phase === "available" ? (
          <Button type="button" animatedIcon="refresh" onClick={() => void install()}>
            {t("settings.updates.install")}
          </Button>
        ) : null}
        {showRestart ? (
          <Button type="button" animatedIcon="refresh" onClick={() => void restart()}>
            {t("settings.updates.restart")}
          </Button>
        ) : null}
      </div>
    </div>
  );
}

function DownloadProgress({ percent, label }: { percent: number; label: string }) {
  return (
    <div className="space-y-2">
      <p className="text-sm text-text-secondary">{label}</p>
      <Progress value={percent} aria-label={label} />
      <p className="text-xs text-text-secondary">{percent}%</p>
    </div>
  );
}
