import { Link } from "@tanstack/react-router";
import { CloudOff } from "lucide-react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { useErrorText } from "@/presentation/hooks/useErrorText";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Refusals that only the settings solve. */
const OF_SETTINGS = ["issue.key_refused", "issue.missing_key", "issue.moved"];

type IssuesUnreadProps = {
  error: unknown;
  /** When the list on the screen was read. Null without a list. */
  readAt: number | null;
  onRetry: () => void;
};

/** Why the tracker was not read, and what can be done about it. */
export function IssuesUnread({ error, readAt, onRetry }: IssuesUnreadProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const formats = useFormats();
  const code = error instanceof HttpRequestError ? error.body?.code : undefined;
  return (
    <Notice
      icon={CloudOff}
      tone="error"
      role="alert"
      title={errorText(error)}
      actions={
        code && OF_SETTINGS.includes(code) ? (
          <Button asChild size="sm" variant="outline">
            <Link to="/settings" search={{ scope: "project", section: "issues" }}>
              {t("issues.openSettings")}
            </Link>
          </Button>
        ) : (
          <Button type="button" size="sm" variant="outline" onClick={onRetry}>
            {t("issues.retry")}
          </Button>
        )
      }
    >
      {readAt === null ? null : t("issues.lastList", { time: formats.time(readAt) })}
    </Notice>
  );
}
