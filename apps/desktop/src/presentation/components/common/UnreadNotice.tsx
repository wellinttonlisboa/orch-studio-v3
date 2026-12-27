import { Link } from "@tanstack/react-router";
import { CloudOff } from "lucide-react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { useErrorText } from "@/presentation/hooks/useErrorText";
import { useFormats } from "@/presentation/hooks/useFormats";

type UnreadNoticeProps = {
  error: unknown;
  /** Section of the settings of the project that solves some refusals, and their codes. */
  settings: { section: string; solves: readonly string[] };
  /** When the list on the screen was read. Null without a list. */
  readAt: number | null;
  onRetry: () => void;
};

/** Why a server was not read, and what can be done about it. */
export function UnreadNotice({ error, settings, readAt, onRetry }: UnreadNoticeProps) {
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
        code && settings.solves.includes(code) ? (
          <Button asChild size="sm" variant="outline">
            <Link to="/settings" search={{ scope: "project", section: settings.section }}>
              {t("unread.openSettings")}
            </Link>
          </Button>
        ) : (
          <Button type="button" size="sm" variant="outline" onClick={onRetry}>
            {t("unread.retry")}
          </Button>
        )
      }
    >
      {readAt === null ? null : t("unread.lastList", { time: formats.time(readAt) })}
    </Notice>
  );
}
