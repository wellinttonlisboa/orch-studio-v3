import { useTranslation } from "react-i18next";
import {
  useMcpRagExposure,
  useSetMcpRagExposure,
} from "@/application/useCases/mcp/useMcpRagExposure";
import { useRagStatus } from "@/application/useCases/rag/useRagStatus";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Label } from "@/presentation/components/ui/label";
import { Textarea } from "@/presentation/components/ui/textarea";
import { ProjectRequiredState } from "@/presentation/features/knowledge/ProjectRequiredState";

function buildClientConfig(projectId: string): string {
  return JSON.stringify(
    {
      mcpServers: {
        "orch-v3-rag": {
          command: "orch",
          args: ["mcp", "serve", "--project", projectId],
        },
      },
    },
    null,
    2,
  );
}

export function McpExposeRagTab() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const ragStatus = useRagStatus(activeProjectId);
  const exposureQuery = useMcpRagExposure(activeProjectId);
  const setExposure = useSetMcpRagExposure(activeProjectId);

  if (!activeProjectId) {
    return <ProjectRequiredState messageKey="mcp.expose.needsProject" />;
  }

  const ragEnabled = ragStatus.data?.config.enabled ?? false;
  const exposure = exposureQuery.data;
  const exposeError =
    setExposure.isError && setExposure.error instanceof Error ? setExposure.error.message : null;

  return (
    <div className="space-y-4">
      {exposeError ? (
        <Alert variant="destructive">
          <AlertTitle>{t("mcp.mutation.exposeError")}</AlertTitle>
          <AlertDescription>{exposeError}</AlertDescription>
        </Alert>
      ) : null}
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
                void setExposure.mutateAsync({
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
                void setExposure.mutateAsync({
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
                void setExposure.mutateAsync({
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
          value={buildClientConfig(activeProjectId)}
        />
        <Button
          variant="outline"
          size="sm"
          onClick={() => void navigator.clipboard.writeText(buildClientConfig(activeProjectId))}
        >
          {t("mcp.expose.copyConfig")}
        </Button>
      </div>
    </div>
  );
}
