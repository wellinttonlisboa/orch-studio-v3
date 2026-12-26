import { useTranslation } from "react-i18next";
import type { McpServerOverview } from "@/domain/mcp/mcp";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";
import { McpStatusBadge } from "@/presentation/features/mcp/McpStatusBadge";

type Props = { server: McpServerOverview; checking: boolean; onSignIn: () => void };

/** Where the server stands and what it waits for. */
export function McpStatusNotice({ server, checking, onSignIn }: Props) {
  const { t, i18n } = useTranslation();
  const { status, check, checkedAt } = server;
  if (checking) {
    return (
      <p role="status" className="text-sm text-muted-foreground">
        {t("mcp.details.checking")}
      </p>
    );
  }
  if (status === "ready" || status === "off") {
    return (
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        <McpStatusBadge status={status} />
        {checkedAt
          ? t("mcp.details.checkedAt", {
              when: new Date(checkedAt).toLocaleString(i18n.language, {
                dateStyle: "short",
                timeStyle: "short",
              }),
            })
          : null}
      </p>
    );
  }
  return (
    <Alert variant={status === "failed" ? "destructive" : "default"}>
      <AlertTitle>{t(`mcp.status.${status}`)}</AlertTitle>
      <AlertDescription>
        <p>
          {status === "failed"
            ? t(`mcp.failure.${check?.failure}`, { command: server.transport.command })
            : t(`mcp.details.why.${status}`)}
        </p>
        {status === "failed" && check?.detail ? (
          <p className="font-mono text-xs break-all">{check.detail}</p>
        ) : null}
        {status === "needs_sign_in" ? (
          <Button size="sm" className="mt-1" onClick={onSignIn}>
            {t("mcp.action.signIn")}
          </Button>
        ) : null}
      </AlertDescription>
    </Alert>
  );
}
