import { Lock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useAnswerCliHistory } from "@/application/useCases/usage/useAnswerCliHistory";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";

/** Asks once whether the sessions of the CLIs may be read. Settings changes the answer. */
export function CliHistoryNotice() {
  const { t } = useTranslation();
  const { mutate, isPending, error } = useAnswerCliHistory();
  return (
    <Notice
      icon={Lock}
      tone="next"
      title={t("usage.history.ask")}
      actions={
        <>
          <Button size="sm" variant="ghost" disabled={isPending} onClick={() => mutate(false)}>
            {t("usage.history.notNow")}
          </Button>
          <Button size="sm" disabled={isPending} onClick={() => mutate(true)}>
            {t("usage.history.allow")}
          </Button>
        </>
      }
      data-testid="cli-history-notice"
    >
      <p>{t("usage.history.what")}</p>
      <p className="mt-1.5 font-mono text-xs text-text-muted">
        ~/.claude/projects &nbsp;·&nbsp; ~/.codex/sessions &nbsp;·&nbsp; Grok Build
      </p>
      {error ? <RequestErrorText error={error} /> : null}
    </Notice>
  );
}
