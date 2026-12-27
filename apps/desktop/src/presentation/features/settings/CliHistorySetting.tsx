import { useTranslation } from "react-i18next";
import { useAnswerCliHistory } from "@/application/useCases/usage/useAnswerCliHistory";
import { useUsageReport } from "@/application/useCases/usage/useUsageReport";
import type { CliHistory } from "@/domain/usage/usageReport";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Whether the sessions of the CLIs are read, and the way back. */
export function CliHistorySetting() {
  const { t } = useTranslation();
  const formats = useFormats();
  const history = useUsageReport({ period: "24h", projectId: null }).data?.history;
  const { mutate, isPending, error } = useAnswerCliHistory();
  if (!history) {
    return null;
  }
  const allowed = history.permission === "allowed";
  const state = ({ reading, sessions, readAtUnixMs }: CliHistory) => {
    const count = t("usage.history.sessions", { count: sessions });
    if (reading || readAtUnixMs === null) {
      return t("usage.history.reading", { count: sessions });
    }
    return t("usage.history.read", { ago: formats.ago(readAtUnixMs), count });
  };
  return (
    <div
      className="flex items-center justify-between gap-4 rounded-lg border border-border px-4 py-3"
      data-testid="settings-cli-history"
    >
      <div>
        <p className="text-sm font-medium">{t("usage.history.setting")}</p>
        <p className="text-xs text-text-secondary">
          {allowed ? state(history) : t("usage.history.what")}
        </p>
        {error ? <RequestErrorText error={error} /> : null}
      </div>
      <Button
        size="sm"
        variant="outline"
        disabled={isPending}
        onClick={() => mutate(!allowed)}
        data-testid="settings-cli-history-answer"
      >
        {t(allowed ? "usage.history.erase" : "usage.history.allow")}
      </Button>
    </div>
  );
}
