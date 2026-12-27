import { useTranslation } from "react-i18next";
import {
  useMcpRagExposure,
  useSetMcpRagExposure,
} from "@/application/useCases/mcp/useMcpRagExposure";
import { useRagStatus } from "@/application/useCases/rag/useRagStatus";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Label } from "@/presentation/components/ui/label";
import { Textarea } from "@/presentation/components/ui/textarea";
import { ProjectRequiredState } from "@/presentation/features/knowledge/ProjectRequiredState";

function buildClientConfig(projectId: string): string {
  return JSON.stringify(
    {
      mcpServers: {
        "code-studio-rag": {
          command: "cs",
          args: ["mcp", "serve", "--project", projectId],
        },
      },
    },
    null,
    2,
  );
}

export function McpExposeRagTab() {
  const { activeProjectId } = useActiveProject();
  return activeProjectId ? (
    <McpExposeRagPanel projectId={activeProjectId} />
  ) : (
    <ProjectRequiredState messageKey="mcp.expose.needsProject" />
  );
}

function McpExposeRagPanel({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const ragStatus = useRagStatus(projectId);
  const exposureQuery = useMcpRagExposure(projectId);
  const setExposure = useSetMcpRagExposure(projectId);
  const ragEnabled = ragStatus.data?.config.enabled ?? false;
  const exposure = exposureQuery.data;

  return (
    <div className="space-y-4">
      {!ragEnabled ? (
        <p className="text-sm text-text-secondary" role="status">
          {t("mcp.expose.ragDisabledHint")}
        </p>
      ) : null}
      {exposureQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : null}
      {exposure ? (
        <div className="space-y-3 rounded-lg border border-border-hairline bg-surface-1 p-4">
          <div className="flex items-center gap-2">
            <Checkbox
              id="expose-search"
              checked={exposure.exposeRagSearch}
              disabled={!ragEnabled || setExposure.isPending}
              onCheckedChange={(checked) =>
                setExposure.mutate({
                  ...exposure,
                  exposeRagSearch: checked === true,
                })
              }
            />
            <Label htmlFor="expose-search">{t("mcp.expose.toolSearch")}</Label>
          </div>
          <div className="flex items-center gap-2">
            <Checkbox
              id="expose-status"
              checked={exposure.exposeRagStatus}
              disabled={!ragEnabled || setExposure.isPending}
              onCheckedChange={(checked) =>
                setExposure.mutate({
                  ...exposure,
                  exposeRagStatus: checked === true,
                })
              }
            />
            <Label htmlFor="expose-status">{t("mcp.expose.toolStatus")}</Label>
          </div>
          <div className="flex items-center gap-2">
            <Checkbox
              id="expose-knowledge"
              checked={exposure.exposeKnowledgeList}
              disabled={!ragEnabled || setExposure.isPending}
              onCheckedChange={(checked) =>
                setExposure.mutate({
                  ...exposure,
                  exposeKnowledgeList: checked === true,
                })
              }
            />
            <Label htmlFor="expose-knowledge">{t("mcp.expose.toolKnowledge")}</Label>
          </div>
        </div>
      ) : null}
      <div className="space-y-2">
        <Label htmlFor="mcp-client-config">{t("mcp.expose.clientConfig")}</Label>
        <Textarea
          id="mcp-client-config"
          readOnly
          className="font-mono text-xs"
          rows={8}
          value={buildClientConfig(projectId)}
        />
        <Button
          variant="outline"
          size="sm"
          onClick={() => void navigator.clipboard.writeText(buildClientConfig(projectId))}
        >
          {t("mcp.expose.copyConfig")}
        </Button>
      </div>
    </div>
  );
}
