import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useMcpServers } from "@/application/useCases/mcp/useMcpServers";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { McpProbeResult, McpServer } from "@/domain/mcp/mcp";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { McpServerDialog } from "@/presentation/features/mcp/McpServerDialog";

export function McpConnectedTab() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const serversQuery = useMcpServers(activeProjectId, true);
  const { mcp } = useGateways();
  const queryClient = useQueryClient();
  const [dialogOpen, setDialogOpen] = useState(false);
  const [editing, setEditing] = useState<McpServer | null>(null);
  const [probe, setProbe] = useState<McpProbeResult | null>(null);

  const deleteMutation = useMutation({
    mutationFn: (server: McpServer) =>
      mcp.deleteMcpServer(server.scopeKind === "project" ? server.projectId : null, server.id),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: ["mcpServers"] }),
  });

  const probeMutation = useMutation({
    mutationFn: (server: McpServer) => mcp.probeMcpServer(server.transport),
    onSuccess: (result: McpProbeResult) => setProbe(result),
  });

  const deleteError =
    deleteMutation.isError && deleteMutation.error instanceof Error
      ? deleteMutation.error.message
      : null;
  const probeMutationError =
    probeMutation.isError && probeMutation.error instanceof Error
      ? probeMutation.error.message
      : null;

  return (
    <div className="space-y-4">
      {deleteError ? (
        <Alert variant="destructive">
          <AlertTitle>{t("mcp.mutation.deleteError")}</AlertTitle>
          <AlertDescription>{deleteError}</AlertDescription>
        </Alert>
      ) : null}
      {probeMutationError ? (
        <Alert variant="destructive">
          <AlertTitle>{t("mcp.mutation.probeError")}</AlertTitle>
          <AlertDescription>{probeMutationError}</AlertDescription>
        </Alert>
      ) : null}
      <div className="flex justify-end">
        <Button
          animatedIcon="plus"
          size="sm"
          onClick={() => {
            setEditing(null);
            setDialogOpen(true);
          }}
        >
          {t("mcp.connected.add")}
        </Button>
      </div>
      {serversQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : null}
      {serversQuery.data?.map((server) => (
        <Card
          key={`${server.scopeKind}-${server.id}`}
          className="gap-3 border-border bg-card/80 py-4 shadow-xs"
        >
          <div className="flex flex-wrap items-center justify-between gap-2 px-4">
            <div>
              <p className="font-medium">{server.displayName}</p>
              <p className="text-xs text-text-secondary">{server.id}</p>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <Badge variant={server.enabled ? "default" : "secondary"}>
                {server.enabled ? t("mcp.server.enabled") : t("mcp.server.disabled")}
              </Badge>
              <Button
                variant="outline"
                size="xs"
                disabled={probeMutation.isPending}
                onClick={() => void probeMutation.mutateAsync(server)}
              >
                {t("mcp.connected.probe")}
              </Button>
              <Button
                variant="outline"
                size="xs"
                onClick={() => {
                  setEditing(server);
                  setDialogOpen(true);
                }}
              >
                {t("mcp.connected.edit")}
              </Button>
              <Button
                variant="destructive"
                size="xs"
                animatedIcon="trash"
                disabled={deleteMutation.isPending}
                onClick={() => void deleteMutation.mutateAsync(server)}
              >
                {t("mcp.connected.delete")}
              </Button>
            </div>
          </div>
        </Card>
      ))}
      {probe ? (
        <Card className="border-border bg-surface-1 py-3 shadow-xs">
          <div className="space-y-2 px-4 text-sm">
            <p className="font-medium">{t("mcp.probe.title")}</p>
            <Badge variant={probe.ok ? "default" : "destructive"}>
              {probe.ok ? t("mcp.probe.ok") : t("mcp.probe.failed")}
            </Badge>
            {probe.serverName ? (
              <p className="text-text-secondary">
                {probe.serverName} {probe.serverVersion ?? ""}
              </p>
            ) : null}
            {probe.errorMessage ? <p className="text-destructive">{probe.errorMessage}</p> : null}
            {probe.tools.length > 0 ? (
              <ul className="list-disc pl-5 text-text-secondary">
                {probe.tools.map((tool) => (
                  <li key={tool.name}>
                    {tool.name}: {tool.description}
                  </li>
                ))}
              </ul>
            ) : null}
          </div>
        </Card>
      ) : null}
      <McpServerDialog
        open={dialogOpen}
        server={editing}
        projectId={activeProjectId}
        onClose={() => setDialogOpen(false)}
      />
    </div>
  );
}
