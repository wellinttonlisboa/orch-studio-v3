import { GlobeIcon, SearchIcon, ShieldIcon, WifiOffIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useMcpRegistry } from "@/application/useCases/mcp/useMcpRegistry";
import { type McpRegistryServer, SHORTEST_REGISTRY_SEARCH } from "@/domain/mcp/mcpRegistry";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { McpRegistryMessage } from "@/presentation/features/mcp/add/McpRegistryMessage";
import { McpRegistryRow } from "@/presentation/features/mcp/add/McpRegistryRow";
import { useSettled } from "@/presentation/hooks/useSettled";

type Props = {
  text: string;
  onType: (text: string) => void;
  onPick: (server: McpRegistryServer) => void;
  onManual: () => void;
  onRecommended: () => void;
};

/** Finds servers that anybody published in the public MCP registry. */
export function McpRegistrySearch({ text, onType, onPick, onManual, onRecommended }: Props) {
  const { t } = useTranslation();
  const settled = useSettled(text);
  const registry = useMcpRegistry(settled);
  const servers = registry.data?.pages.flatMap((page) => page.servers) ?? [];
  const asked = settled.trim().length >= SHORTEST_REGISTRY_SEARCH;

  return (
    <>
      <Input
        type="search"
        aria-label={t("mcp.registry.search")}
        placeholder={t("mcp.registry.search")}
        value={text}
        onChange={(event) => onType(event.target.value)}
      />
      {asked ? (
        <p className="flex items-center gap-2 text-[13px] text-text-secondary">
          <ShieldIcon className="size-3.5 shrink-0 text-status-amber" aria-hidden />
          {t("mcp.registry.warning")}
        </p>
      ) : (
        <McpRegistryMessage
          icon={GlobeIcon}
          title={t("mcp.registry.begin.title")}
          text={t("mcp.registry.begin.text", { count: SHORTEST_REGISTRY_SEARCH })}
        />
      )}
      {asked && registry.isPending ? (
        <p role="status" className="text-sm text-muted-foreground">
          {t("state.loading")}
        </p>
      ) : null}
      {asked && registry.isError && !servers.length ? (
        <McpRegistryMessage
          icon={WifiOffIcon}
          trouble
          title={t("mcp.registry.offline.title")}
          text={t("mcp.registry.offline.text")}
        >
          <Button
            variant="outline"
            size="sm"
            disabled={registry.isFetching}
            onClick={() => void registry.refetch()}
          >
            {t("mcp.registry.offline.retry")}
          </Button>
          <Button variant="ghost" size="sm" onClick={onRecommended}>
            {t("mcp.registry.offline.recommended")}
          </Button>
        </McpRegistryMessage>
      ) : null}
      {asked && registry.isSuccess && !servers.length ? (
        <McpRegistryMessage
          icon={SearchIcon}
          title={t("mcp.registry.nothing.title")}
          text={t("mcp.registry.nothing.text")}
        >
          <Button variant="outline" size="sm" onClick={onManual}>
            {t("mcp.registry.manually")}
          </Button>
        </McpRegistryMessage>
      ) : null}
      {asked && servers.length ? (
        <>
          <ul className="min-h-0 overflow-y-auto rounded-lg border bg-card">
            {servers.map((server) => (
              <McpRegistryRow key={server.name} server={server} onPick={() => onPick(server)} />
            ))}
          </ul>
          <div className="flex items-center justify-between gap-3">
            <p role="status" className="text-xs text-muted-foreground">
              {registry.isFetchNextPageError
                ? t("mcp.registry.offline.title")
                : t("mcp.registry.results", { count: servers.length })}
            </p>
            {registry.hasNextPage ? (
              <Button
                variant="outline"
                size="sm"
                disabled={registry.isFetchingNextPage}
                onClick={() => void registry.fetchNextPage()}
              >
                {t("mcp.registry.more")}
              </Button>
            ) : null}
          </div>
        </>
      ) : null}
    </>
  );
}
