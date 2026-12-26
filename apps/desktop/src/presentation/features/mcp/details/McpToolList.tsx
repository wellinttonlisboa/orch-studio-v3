import { useTranslation } from "react-i18next";
import { useChangeMcpServer } from "@/application/useCases/mcp/useChangeMcpServer";
import type { McpServerOverview } from "@/domain/mcp/mcp";
import { mcpServerRef } from "@/domain/mcp/mcpServerRef";
import { Badge } from "@/presentation/components/ui/badge";
import { Switch } from "@/presentation/components/ui/switch";

/** What the server offers and what the agents may call. */
export function McpToolList({ server }: { server: McpServerOverview }) {
  const { t } = useTranslation();
  const { setTool } = useChangeMcpServer(mcpServerRef(server));
  const tools = server.check?.tools ?? [];

  return (
    <section className="space-y-2">
      <h3 className="text-sm font-medium">{t("mcp.tools.title")}</h3>
      <p className="text-xs text-muted-foreground">
        {t(tools.length ? "mcp.tools.hint" : "mcp.tools.none")}
      </p>
      {tools.length ? (
        <>
          <ul className="divide-y rounded-lg border">
            {tools.map((tool) => (
              <li key={tool.name} className="flex items-center gap-3 px-3 py-2">
                <div className="min-w-0 flex-1">
                  <p className="truncate font-mono text-xs">{tool.name}</p>
                  {tool.description ? (
                    <p className="line-clamp-2 text-xs text-muted-foreground">{tool.description}</p>
                  ) : null}
                </div>
                <Badge variant={tool.access === "read" ? "secondary" : "outline"}>
                  {t(`mcp.tools.${tool.access}`)}
                </Badge>
                <Switch
                  checked={tool.allowed}
                  aria-label={t("mcp.tools.allow", { name: tool.name })}
                  onCheckedChange={(allowed) => setTool.mutate({ tool: tool.name, allowed })}
                />
              </li>
            ))}
          </ul>
          <p className="text-xs text-muted-foreground">{t("mcp.tools.cursorNote")}</p>
        </>
      ) : null}
    </section>
  );
}
