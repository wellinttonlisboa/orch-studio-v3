import { useTranslation } from "react-i18next";
import {
  useMcpKnowledgeExposure,
  useSetMcpKnowledgeExposure,
} from "@/application/useCases/mcp/useMcpKnowledgeExposure";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Label } from "@/presentation/components/ui/label";
import { Textarea } from "@/presentation/components/ui/textarea";
import { ProjectRequiredState } from "@/presentation/features/knowledge/ProjectRequiredState";

function clientConfig(projectId: string): string {
  const server = { command: "cs", args: ["mcp", "serve", "--project", projectId] };
  return JSON.stringify({ mcpServers: { "code-studio": server } }, null, 2);
}

/** What other tools may ask about the project. */
export function McpExposeKnowledgeTab() {
  const { activeProjectId } = useActiveProject();
  return activeProjectId ? (
    <ExposePanel projectId={activeProjectId} />
  ) : (
    <ProjectRequiredState messageKey="mcp.expose.needsProject" />
  );
}

function ExposePanel({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const exposure = useMcpKnowledgeExposure(projectId);
  const save = useSetMcpKnowledgeExposure(projectId);
  const own = exposure.data;
  return (
    <div className="space-y-4">
      {exposure.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : null}
      {own ? (
        <div className="space-y-3 rounded-lg border border-border-hairline bg-surface-1 p-4">
          {(["search", "list"] as const).map((tool) => (
            <div key={tool} className="flex items-center gap-2">
              <Checkbox
                id={`expose-${tool}`}
                checked={own[tool]}
                disabled={save.isPending}
                onCheckedChange={(checked) => save.mutate({ ...own, [tool]: checked === true })}
              />
              <Label htmlFor={`expose-${tool}`}>{t(`mcp.expose.${tool}`)}</Label>
            </div>
          ))}
        </div>
      ) : null}
      <div className="space-y-2">
        <Label htmlFor="mcp-client-config">{t("mcp.expose.clientConfig")}</Label>
        <Textarea
          id="mcp-client-config"
          readOnly
          className="font-mono text-xs"
          rows={8}
          value={clientConfig(projectId)}
        />
        <Button
          variant="outline"
          size="sm"
          onClick={() => void navigator.clipboard.writeText(clientConfig(projectId))}
        >
          {t("mcp.expose.copyConfig")}
        </Button>
      </div>
    </div>
  );
}
