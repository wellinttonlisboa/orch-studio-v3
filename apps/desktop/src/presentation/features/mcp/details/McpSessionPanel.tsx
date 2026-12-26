import { useTranslation } from "react-i18next";
import { useChangeMcpServer } from "@/application/useCases/mcp/useChangeMcpServer";
import type { McpServerOverview, McpSession } from "@/domain/mcp/mcp";
import { mcpServerRef } from "@/domain/mcp/mcpServerRef";
import { Button } from "@/presentation/components/ui/button";

type Props = { server: McpServerOverview; session: McpSession; onSignIn: () => void };

export function McpSessionPanel({ server, session, onSignIn }: Props) {
  const { t, i18n } = useTranslation();
  const { signOut } = useChangeMcpServer(mcpServerRef(server));
  const when = (at: number) =>
    new Date(at).toLocaleString(i18n.language, { dateStyle: "short", timeStyle: "short" });
  const access = session.renews
    ? t("mcp.session.renews")
    : session.expiresAt
      ? t("mcp.session.until", { when: when(session.expiresAt) })
      : t("mcp.session.open");

  return (
    <section className="space-y-2">
      <h3 className="text-sm font-medium">{t("mcp.session.title")}</h3>
      <div className="flex flex-wrap items-center gap-2 rounded-lg border p-3 text-sm">
        <div className="min-w-0 flex-1">
          <p className="truncate">
            {t("mcp.session.by", { issuer: session.issuer, when: when(session.signedInAt) })}
          </p>
          <p className="text-xs text-muted-foreground">{access}</p>
        </div>
        <Button variant="outline" size="sm" onClick={onSignIn}>
          {t("mcp.session.again")}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          disabled={signOut.isPending}
          onClick={() => signOut.mutate()}
        >
          {t("mcp.session.signOut")}
        </Button>
      </div>
    </section>
  );
}
