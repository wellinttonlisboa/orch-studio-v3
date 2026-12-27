import { useTranslation } from "react-i18next";
import { type McpRegistryServer, registryAccess } from "@/domain/mcp/mcpRegistry";
import { BrandIcon } from "@/presentation/components/BrandIcon";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";

type Props = { server: McpRegistryServer; onPick: () => void };

/** A server that was found. Its name and description are shown as they were published. */
export function McpRegistryRow({ server, onPick }: Props) {
  const { t } = useTranslation();
  const [option] = server.options;
  const access = option && registryAccess(option);
  const asked = option?.inputs.filter((input) => input.required).length ?? 0;
  return (
    <li className="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 border-b px-3 py-2.5 last:border-b-0 md:grid-cols-[auto_minmax(0,1fr)_10rem_auto]">
      <BrandIcon name={server.title} />
      <div className="min-w-0">
        <p className="flex items-baseline gap-2">
          <span className="max-w-[60%] shrink-0 truncate text-sm font-medium">{server.title}</span>
          {server.recommended ? (
            <Badge variant="info">{t("mcp.registry.recommended")}</Badge>
          ) : null}
          <code className="truncate text-xs text-muted-foreground">{server.name}</code>
        </p>
        <p className="truncate text-[13px] text-text-secondary" title={server.description}>
          {server.description}
        </p>
        <p className="truncate text-xs text-muted-foreground">
          {t(`mcp.registry.publisher.${server.publisherKind}`, { name: server.publisher })}
          {" · "}
          {t("mcp.registry.version", { version: server.version })}
        </p>
      </div>
      <div className="hidden space-y-1 md:block">
        {option ? (
          <>
            <p className="text-xs text-text-secondary">
              {t(`mcp.registry.source.${option.source}`)}
            </p>
            <Badge variant="secondary">
              {t(`mcp.registry.access.${access}`, { count: asked })}
            </Badge>
          </>
        ) : (
          <Badge variant="outline">{t("mcp.registry.unknownWay")}</Badge>
        )}
      </div>
      <Button
        variant="outline"
        size="sm"
        aria-label={t("mcp.registry.seeNamed", { name: server.title })}
        onClick={onPick}
      >
        {t("mcp.registry.see")}
      </Button>
    </li>
  );
}
