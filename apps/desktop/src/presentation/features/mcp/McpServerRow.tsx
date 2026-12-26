import { useTranslation } from "react-i18next";
import { useChangeMcpServer } from "@/application/useCases/mcp/useChangeMcpServer";
import type { McpServerOverview } from "@/domain/mcp/mcp";
import { mcpAddress } from "@/domain/mcp/mcpServerFilter";
import { mcpServerRef } from "@/domain/mcp/mcpServerRef";
import { BrandIcon } from "@/presentation/components/BrandIcon";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Switch } from "@/presentation/components/ui/switch";
import { McpStatusBadge } from "@/presentation/features/mcp/McpStatusBadge";

type Props = {
  server: McpServerOverview;
  icon: string | null;
  checking: boolean;
  onOpen: () => void;
  onCheck: () => void;
  onSignIn: () => void;
};

export function McpServerRow({ server, icon, checking, onOpen, onCheck, onSignIn }: Props) {
  const { t } = useTranslation();
  const { setEnabled } = useChangeMcpServer(mcpServerRef(server));
  const tools = server.check?.failure === null ? server.check.tools : [];
  const allowed = tools.filter((tool) => tool.allowed).length;

  return (
    <li className="flex flex-wrap items-center gap-3 p-3" data-testid={`mcp-server-${server.id}`}>
      <button
        type="button"
        className="flex min-w-0 flex-1 items-center gap-3 rounded-md text-left outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
        aria-label={t("mcp.server.open", { name: server.displayName })}
        onClick={onOpen}
      >
        <BrandIcon name={server.displayName} slug={icon} />
        <span className="min-w-0 flex-1">
          <span className="flex items-center gap-2">
            <span className="truncate text-sm font-medium">{server.displayName}</span>
            <Badge variant="outline">{t(`mcp.transport.${server.transport.kind}`)}</Badge>
          </span>
          <span className="block truncate font-mono text-xs text-muted-foreground">
            {mcpAddress(server)}
          </span>
        </span>
      </button>
      {tools.length > 0 ? (
        <span className="text-xs text-muted-foreground">
          {t("mcp.tools.allowedOf", { allowed, count: tools.length })}
        </span>
      ) : null}
      <McpStatusBadge status={server.status} />
      <span className="flex w-24 justify-end">
        {server.status === "needs_sign_in" ? (
          <Button size="xs" onClick={onSignIn}>
            {t("mcp.action.signIn")}
          </Button>
        ) : server.status === "missing_key" ? (
          <Button size="xs" onClick={onOpen}>
            {t("mcp.action.typeKey")}
          </Button>
        ) : server.status !== "off" ? (
          <Button
            variant="outline"
            size="xs"
            animatedIcon="refresh"
            disabled={checking}
            onClick={onCheck}
          >
            {checking ? t("mcp.action.checking") : t("mcp.action.check")}
          </Button>
        ) : null}
      </span>
      <Switch
        checked={server.enabled}
        disabled={setEnabled.isPending}
        aria-label={t("mcp.server.use", { name: server.displayName })}
        onCheckedChange={(enabled) => setEnabled.mutate(enabled)}
      />
    </li>
  );
}
