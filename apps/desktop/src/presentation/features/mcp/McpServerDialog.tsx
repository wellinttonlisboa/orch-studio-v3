import { useMutation, useQueryClient } from "@tanstack/react-query";
import { type FormEvent, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import type { McpServer, McpServerInput, McpTransport } from "@/domain/mcp/mcp";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

const emptyTransport = (): McpTransport => ({
  kind: "stdio",
  command: "",
  args: [],
  env: [],
  url: null,
  headers: [],
});

type Props = {
  open: boolean;
  server: McpServer | null;
  projectId: string | null;
  onClose: () => void;
};

export function McpServerDialog({ open, server, projectId, onClose }: Props) {
  const { t } = useTranslation();
  const { mcp } = useGateways();
  const queryClient = useQueryClient();
  const [scope, setScope] = useState<"global" | "project">("global");
  const [form, setForm] = useState<McpServerInput>({
    id: "",
    displayName: "",
    enabled: true,
    transport: emptyTransport(),
  });

  useEffect(() => {
    if (server) {
      setScope(server.scopeKind);
      setForm({
        id: server.id,
        displayName: server.displayName,
        enabled: server.enabled,
        transport: server.transport,
      });
    } else {
      setScope(projectId ? "project" : "global");
      setForm({
        id: "",
        displayName: "",
        enabled: true,
        transport: emptyTransport(),
      });
    }
  }, [server, projectId]);

  const saveMutation = useMutation({
    mutationFn: async () => {
      const pid = scope === "project" ? projectId : null;
      if (scope === "project" && !pid) {
        throw new Error("project required");
      }
      if (server) {
        return mcp.updateMcpServer(pid, server.id, form);
      }
      return mcp.addMcpServer(pid, form);
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["mcpServers"] });
      onClose();
    },
  });

  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    void saveMutation.mutateAsync();
  };

  const saveError =
    saveMutation.isError && saveMutation.error instanceof Error ? saveMutation.error.message : null;

  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <form onSubmit={onSubmit}>
          <DialogHeader>
            <DialogTitle>
              {server ? t("mcp.dialog.editTitle") : t("mcp.dialog.addTitle")}
            </DialogTitle>
          </DialogHeader>
          {saveError ? (
            <Alert variant="destructive">
              <AlertTitle>{t("mcp.mutation.saveError")}</AlertTitle>
              <AlertDescription>{saveError}</AlertDescription>
            </Alert>
          ) : null}
          <div className="space-y-3 py-2">
            <div className="space-y-2">
              <Label htmlFor="mcp-scope">{t("mcp.dialog.scope")}</Label>
              <Select
                value={scope}
                onValueChange={(value) => setScope(value as "global" | "project")}
                disabled={Boolean(server)}
              >
                <SelectTrigger id="mcp-scope">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="global">{t("mcp.scope.global")}</SelectItem>
                  <SelectItem value="project" disabled={!projectId}>
                    {t("mcp.scope.project")}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
            <div className="space-y-2">
              <Label htmlFor="mcp-id">{t("mcp.dialog.id")}</Label>
              <Input
                id="mcp-id"
                required
                disabled={Boolean(server)}
                value={form.id}
                onChange={(e) => setForm((prev) => ({ ...prev, id: e.target.value }))}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="mcp-name">{t("mcp.dialog.name")}</Label>
              <Input
                id="mcp-name"
                required
                value={form.displayName}
                onChange={(e) => setForm((prev) => ({ ...prev, displayName: e.target.value }))}
              />
            </div>
            <div className="flex items-center gap-2">
              <Checkbox
                id="mcp-enabled"
                checked={form.enabled}
                onCheckedChange={(checked) =>
                  setForm((prev) => ({ ...prev, enabled: checked === true }))
                }
              />
              <Label htmlFor="mcp-enabled">{t("mcp.dialog.enabled")}</Label>
            </div>
            <div className="space-y-2">
              <Label htmlFor="mcp-transport">{t("mcp.dialog.transport")}</Label>
              <Select
                value={form.transport.kind}
                onValueChange={(value) =>
                  setForm((prev) => ({
                    ...prev,
                    transport: { ...prev.transport, kind: value as "stdio" | "http" },
                  }))
                }
              >
                <SelectTrigger id="mcp-transport">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="stdio">stdio</SelectItem>
                  <SelectItem value="http">http</SelectItem>
                </SelectContent>
              </Select>
            </div>
            {form.transport.kind === "stdio" ? (
              <div className="space-y-2">
                <Label htmlFor="mcp-command">{t("mcp.dialog.command")}</Label>
                <Input
                  id="mcp-command"
                  required
                  value={form.transport.command ?? ""}
                  onChange={(e) =>
                    setForm((prev) => ({
                      ...prev,
                      transport: { ...prev.transport, command: e.target.value },
                    }))
                  }
                />
              </div>
            ) : (
              <div className="space-y-2">
                <Label htmlFor="mcp-url">{t("mcp.dialog.url")}</Label>
                <Input
                  id="mcp-url"
                  required
                  value={form.transport.url ?? ""}
                  onChange={(e) =>
                    setForm((prev) => ({
                      ...prev,
                      transport: { ...prev.transport, url: e.target.value },
                    }))
                  }
                />
              </div>
            )}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("action.cancel")}
            </Button>
            <Button type="submit" disabled={saveMutation.isPending} animatedIcon="check">
              {t("action.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
