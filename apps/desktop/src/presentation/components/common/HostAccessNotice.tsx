import { Link } from "@tanstack/react-router";
import { GitPullRequest, KeyRound } from "lucide-react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { livesElsewhere } from "@/domain/mergeRequest/projectHost";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { useErrorText } from "@/presentation/hooks/useErrorText";

/** Asks for the sign-in to the server of the project. */
export function SignInNotice({ host }: { host: string }) {
  const { t } = useTranslation();
  return (
    <Notice
      icon={KeyRound}
      tone="you"
      title={t("mergeRequests.signIn.title", { host })}
      data-testid="merge-requests-sign-in"
      actions={
        <Button asChild size="sm">
          <Link to="/settings" search={{ scope: "project", section: "codeHost" }}>
            {t("mergeRequests.signIn.action")}
          </Link>
        </Button>
      }
    >
      {t("mergeRequests.signIn.text")}
    </Notice>
  );
}

/** Why the project has no merge requests here. */
export function HostErrorNotice({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const code = error instanceof HttpRequestError ? error.body?.code : undefined;
  const elsewhere = livesElsewhere(code);
  return (
    <Notice
      icon={GitPullRequest}
      tone={elsewhere ? "neutral" : "error"}
      title={errorText(error)}
      data-testid="merge-requests-elsewhere"
      actions={
        elsewhere ? (
          <Button asChild size="sm" variant="outline">
            <Link to="/settings" search={{ scope: "project", section: "git" }}>
              {t("mergeRequests.elsewhere.action")}
            </Link>
          </Button>
        ) : (
          <Button type="button" size="sm" variant="outline" onClick={onRetry}>
            {t("unread.retry")}
          </Button>
        )
      }
    >
      {elsewhere ? t("mergeRequests.elsewhere.text") : null}
    </Notice>
  );
}
