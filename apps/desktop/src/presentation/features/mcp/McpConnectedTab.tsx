import { PlugIcon } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCheckMcpServer } from "@/application/useCases/mcp/useCheckMcpServer";
import { useMcpServers } from "@/application/useCases/mcp/useMcpServers";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import {
  type McpServerFilter,
  matchesMcpServer,
  mcpServerFilters,
  needsAttention,
} from "@/domain/mcp/mcpServerFilter";
import { type McpServerRef, mcpServerRef, sameMcpServer } from "@/domain/mcp/mcpServerRef";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { AddMcpServerDialog } from "@/presentation/features/mcp/add/AddMcpServerDialog";
import { McpServerDialog } from "@/presentation/features/mcp/details/McpServerDialog";
import { McpServerRow } from "@/presentation/features/mcp/McpServerRow";
import { RequestErrorText } from "@/presentation/features/mcp/RequestErrorText";
import { McpSignInDialog } from "@/presentation/features/mcp/signIn/McpSignInDialog";
import { useMcpIcon } from "@/presentation/features/mcp/useMcpIcon";

type OpenDialog = { kind: "add" } | { kind: "details" | "signIn"; ref: McpServerRef } | null;

export function McpConnectedTab() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const servers = useMcpServers(activeProjectId);
  const check = useCheckMcpServer();
  const iconOf = useMcpIcon();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<McpServerFilter>("all");
  const [dialog, setDialog] = useState<OpenDialog>(null);
  const [checking, setChecking] = useState<McpServerRef[]>([]);

  const all = servers.data ?? [];
  const shown = all.filter((server) => matchesMcpServer(server, filter, query));
  const waiting = all.filter(needsAttention).length;
  const opened =
    dialog && dialog.kind !== "add"
      ? all.find((server) => sameMcpServer(server, dialog.ref))
      : undefined;
  const close = () => setDialog(null);

  /** Checks a server and, when it only lacks the sign-in, goes straight to it. */
  const checkServer = async (ref: McpServerRef, then?: "details") => {
    setChecking((refs) => [...refs, ref]);
    try {
      const { failure } = await check.mutateAsync(ref);
      if (then) setDialog({ kind: failure === "needs_sign_in" ? "signIn" : then, ref });
    } catch {
      // The failure was already announced; the server stays in the list to be fixed.
      if (then) setDialog({ kind: then, ref });
    } finally {
      setChecking((refs) => refs.filter((other) => other !== ref));
    }
  };
  const checkAll = () => {
    for (const server of all) {
      if (server.enabled) void checkServer(mcpServerRef(server));
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <Input
          type="search"
          className="w-64"
          value={query}
          aria-label={t("mcp.list.search")}
          placeholder={t("mcp.list.search")}
          onChange={(event) => setQuery(event.target.value)}
        />
        <NativeSelect
          value={filter}
          aria-label={t("mcp.list.filter")}
          onChange={(event) => setFilter(event.target.value as McpServerFilter)}
        >
          {mcpServerFilters.map((option) => (
            <NativeSelectOption key={option} value={option}>
              {t(`mcp.filter.${option}`)}
            </NativeSelectOption>
          ))}
        </NativeSelect>
        <span className="flex-1" />
        <Button
          variant="outline"
          animatedIcon="refresh"
          disabled={!all.length || checking.length > 0}
          onClick={checkAll}
        >
          {t("mcp.action.checkAll")}
        </Button>
        <Button animatedIcon="plus" onClick={() => setDialog({ kind: "add" })}>
          {t("mcp.action.add")}
        </Button>
      </div>
      {servers.isError ? (
        <Alert variant="destructive">
          <AlertTitle>{t("mcp.list.unavailable")}</AlertTitle>
          <AlertDescription>
            <RequestErrorText error={servers.error} />
          </AlertDescription>
        </Alert>
      ) : null}
      {waiting > 0 ? (
        <Alert>
          <AlertTitle>{t("mcp.attention.title", { count: waiting })}</AlertTitle>
          <AlertDescription>{t("mcp.attention.text")}</AlertDescription>
        </Alert>
      ) : null}
      {servers.isPending ? (
        <p className="text-sm text-muted-foreground">{t("state.loading")}</p>
      ) : null}
      {servers.isSuccess && !shown.length ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <PlugIcon aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t(all.length ? "mcp.list.noMatch" : "mcp.list.empty")}</EmptyTitle>
            <EmptyDescription>
              {t(all.length ? "mcp.list.noMatchText" : "mcp.list.emptyText")}
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : null}
      {(["global", "project"] as const).map((scope) => {
        const group = shown.filter((server) => server.scopeKind === scope);
        return group.length ? (
          <section key={scope} className="space-y-2" aria-label={t(`mcp.scope.${scope}`)}>
            <h3 className="text-sm font-medium">
              {t(`mcp.scope.${scope}`)}{" "}
              <span className="font-normal text-muted-foreground">
                {t(`mcp.scope.${scope}Text`)}
              </span>
            </h3>
            <ul className="divide-y rounded-lg border bg-card">
              {group.map((server) => {
                const ref = mcpServerRef(server);
                return (
                  <McpServerRow
                    key={server.id}
                    server={server}
                    icon={iconOf(server)}
                    checking={checking.some((other) => sameMcpServer(server, other))}
                    onOpen={() => setDialog({ kind: "details", ref })}
                    onCheck={() => void checkServer(ref)}
                    onSignIn={() => setDialog({ kind: "signIn", ref })}
                  />
                );
              })}
            </ul>
          </section>
        ) : null;
      })}
      {dialog?.kind === "add" ? (
        <AddMcpServerDialog
          projectId={activeProjectId}
          servers={all}
          onClose={close}
          onAdded={(server) => {
            close();
            void checkServer(mcpServerRef(server), "details");
          }}
        />
      ) : null}
      {dialog?.kind === "details" && opened ? (
        <McpServerDialog
          server={opened}
          icon={iconOf(opened)}
          checking={checking.some((ref) => sameMcpServer(opened, ref))}
          onCheck={() => void checkServer(mcpServerRef(opened))}
          onSignIn={() => setDialog({ kind: "signIn", ref: mcpServerRef(opened) })}
          onClose={close}
        />
      ) : null}
      {dialog?.kind === "signIn" && opened ? (
        <McpSignInDialog
          server={opened}
          icon={iconOf(opened)}
          onSignedIn={() => void checkServer(mcpServerRef(opened))}
          onClose={close}
        />
      ) : null}
    </div>
  );
}
