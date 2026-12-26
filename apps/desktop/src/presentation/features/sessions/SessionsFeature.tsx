import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAgentSession } from "@/application/useCases/agentSession/useAgentSession";
import { useAgentSessions } from "@/application/useCases/agentSession/useAgentSessions";
import { useCreateAgentSession } from "@/application/useCases/agentSession/useCreateAgentSession";
import { useDeleteAgentSession } from "@/application/useCases/agentSession/useDeleteAgentSession";
import { useSendAgentSessionMessage } from "@/application/useCases/agentSession/useSendAgentSessionMessage";
import { useStopAgentSession } from "@/application/useCases/agentSession/useStopAgentSession";
import { useSessionHealth } from "@/application/useCases/sessionDurable/useSessionHealth";
import { useSendSideChatMessage } from "@/application/useCases/sessionDurable/useSideChat";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import { SessionHealthDot } from "@/presentation/components/session/SessionHealthDot";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { Input } from "@/presentation/components/ui/input";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { Textarea } from "@/presentation/components/ui/textarea";
import { SessionBehaviorPanel } from "@/presentation/features/sessions/SessionBehaviorPanel";
import { SessionDurableToolbar } from "@/presentation/features/sessions/SessionDurableToolbar";
import { SessionSideChatPanel } from "@/presentation/features/sessions/SessionSideChatPanel";

export function SessionsFeature() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const sessionsQuery = useAgentSessions(activeProjectId);
  const createSession = useCreateAgentSession(activeProjectId);
  const deleteSession = useDeleteAgentSession(activeProjectId);
  const agentsQuery = useDetectedAgents();
  const [filter, setFilter] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [newTitle, setNewTitle] = useState("");
  const [providerSlug, setProviderSlug] = useState("");
  const [composer, setComposer] = useState("");
  const [sideChatOpen, setSideChatOpen] = useState(false);

  const installedAgents = (agentsQuery.data?.agents ?? []).filter((agent) => agent.installed);
  const defaultProvider = providerSlug || installedAgents[0]?.kind || "";
  const selectedProvider = defaultProvider;

  const filtered = useMemo(() => {
    const items = sessionsQuery.data ?? [];
    const q = filter.trim().toLowerCase();
    if (!q) {
      return items;
    }
    return items.filter((session) => session.title.toLowerCase().includes(q));
  }, [filter, sessionsQuery.data]);

  useEffect(() => {
    if (!selectedId && filtered.length > 0) {
      setSelectedId(filtered[0]?.id ?? null);
    }
  }, [filtered, selectedId]);

  const selectedFromList =
    filtered.find((s) => s.id === selectedId) ??
    sessionsQuery.data?.find((s) => s.id === selectedId);
  const detailQuery = useAgentSession(activeProjectId, selectedId, selectedFromList);

  const session = detailQuery.data;
  const sendMessage = useSendAgentSessionMessage(activeProjectId, selectedId);
  const sendSideChat = useSendSideChatMessage(selectedId);
  const stopSession = useStopAgentSession(activeProjectId, selectedId);
  const healthQuery = useSessionHealth(selectedId, {
    stopping: stopSession.isPending || session?.status === "stopped",
  });
  const toggleSideChat = useCallback(() => {
    setSideChatOpen((open) => !open);
  }, []);

  useEffect(() => {
    if (!selectedId) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      const modifier = event.metaKey || event.ctrlKey;
      if (modifier && event.altKey && event.key.toLowerCase() === "s") {
        event.preventDefault();
        toggleSideChat();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selectedId, toggleSideChat]);

  if (!activeProjectId) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  const onCreate = async () => {
    const title = newTitle.trim() || t("sessions.defaultTitle");
    if (!selectedProvider) {
      return;
    }
    const created = await createSession.mutateAsync({
      title,
      providerSlug: selectedProvider,
    });
    setNewTitle("");
    setSelectedId(created.id);
  };

  const onSend = async () => {
    const content = composer.trim();
    if (!content) {
      return;
    }
    if (content === "/side" || content.startsWith("/side ")) {
      setSideChatOpen(true);
      const sideText = content === "/side" ? "" : content.slice("/side ".length).trim();
      if (sideText) {
        await sendSideChat.mutateAsync(sideText);
      }
      setComposer("");
      return;
    }
    await sendMessage.mutateAsync(content);
    setComposer("");
  };

  return (
    <div className="space-y-4" data-testid="sessions-feature">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <h1 className="text-xl font-semibold">{t("sessions.title")}</h1>
        <div className="flex flex-wrap items-end gap-2">
          <Input
            value={newTitle}
            onChange={(event) => setNewTitle(event.target.value)}
            placeholder={t("sessions.newTitlePlaceholder")}
            className="w-48"
            data-testid="sessions-new-title"
          />
          <Select value={selectedProvider} onValueChange={setProviderSlug}>
            <SelectTrigger className="w-40" aria-label={t("sessions.provider")}>
              <SelectValue placeholder={t("sessions.providerPlaceholder")} />
            </SelectTrigger>
            <SelectContent>
              {installedAgents.map((agent) => (
                <SelectItem key={agent.kind} value={agent.kind}>
                  {agent.displayName}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Button
            data-testid="sessions-create"
            disabled={!selectedProvider || createSession.isPending}
            onClick={() => void onCreate()}
          >
            {t("sessions.create")}
          </Button>
        </div>
      </div>
      <div className="grid gap-4 lg:grid-cols-[minmax(12rem,16rem)_1fr]">
        <aside className="space-y-2">
          <Input
            value={filter}
            onChange={(event) => setFilter(event.target.value)}
            placeholder={t("sessions.searchPlaceholder")}
            data-testid="sessions-search"
          />
          <ScrollArea className="h-[calc(100vh-14rem)] rounded-md border border-border">
            <ul className="divide-y divide-border-hairline" data-testid="sessions-list">
              {filtered.map((item) => (
                <SessionListItem
                  key={item.id}
                  session={item}
                  active={item.id === selectedId}
                  onSelect={() => setSelectedId(item.id)}
                  onDelete={() => void deleteSession.mutateAsync(item.id)}
                  t={t}
                />
              ))}
              {filtered.length === 0 ? (
                <li className="px-3 py-6 text-center text-sm text-text-secondary">
                  {t("sessions.empty")}
                </li>
              ) : null}
            </ul>
          </ScrollArea>
        </aside>
        <section className="flex min-h-[20rem] flex-col rounded-md border border-border bg-card/80">
          {session ? (
            <>
              <header className="flex flex-wrap items-center gap-2 border-b border-border-hairline px-4 py-3">
                <SessionHealthDot health={healthQuery.data?.health} />
                <h2 className="min-w-0 flex-1 truncate text-sm font-medium">{session.title}</h2>
                <Badge variant="outline">
                  {t(`sessions.status.${session.status}`, { defaultValue: session.status })}
                </Badge>
                {session.status === "running" ? (
                  <Button
                    variant="destructive"
                    size="sm"
                    data-testid="sessions-stop"
                    disabled={stopSession.isPending}
                    onClick={() => void stopSession.mutateAsync()}
                  >
                    {t("sessions.stop")}
                  </Button>
                ) : null}
              </header>
              <SessionDurableToolbar
                sessionId={session.id}
                sideChatOpen={sideChatOpen}
                onToggleSideChat={toggleSideChat}
              />
              <SessionBehaviorPanel sessionId={session.id} />
              <div
                className={
                  sideChatOpen
                    ? "grid min-h-0 flex-1 gap-3 p-4 lg:grid-cols-[1fr_minmax(14rem,18rem)]"
                    : "flex min-h-0 flex-1 flex-col p-4"
                }
              >
                <ScrollArea className="min-h-[12rem] flex-1" data-testid="sessions-thread">
                  <ul className="space-y-3">
                    {session.messages.map((message) => (
                      <li
                        key={`${message.role}-${message.createdAtUnixMs}-${message.content.slice(0, 32)}`}
                        className="rounded-md border border-border-hairline bg-muted/30 p-3"
                      >
                        <p className="text-[10px] font-semibold uppercase tracking-wide text-text-muted">
                          {t(`sessions.role.${message.role}`, { defaultValue: message.role })}
                        </p>
                        <pre className="mt-1 whitespace-pre-wrap font-mono text-xs">
                          {message.content}
                        </pre>
                      </li>
                    ))}
                  </ul>
                </ScrollArea>
                <SessionSideChatPanel sessionId={session.id} open={sideChatOpen} />
              </div>
              <footer className="space-y-2 border-t border-border-hairline p-4">
                <Textarea
                  value={composer}
                  onChange={(event) => setComposer(event.target.value)}
                  placeholder={t("sessions.composerPlaceholder")}
                  data-testid="sessions-composer"
                />
                <Button
                  data-testid="sessions-send"
                  disabled={
                    sendMessage.isPending || !composer.trim() || session.status === "running"
                  }
                  onClick={() => void onSend()}
                >
                  {t("sessions.send")}
                </Button>
              </footer>
            </>
          ) : (
            <p className="p-6 text-sm text-text-secondary">{t("sessions.selectSession")}</p>
          )}
        </section>
      </div>
    </div>
  );
}

function SessionListItem({
  session,
  active,
  onSelect,
  onDelete,
  t,
}: {
  session: AgentSession;
  active: boolean;
  onSelect: () => void;
  onDelete: () => void;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  return (
    <li>
      <div className="flex">
        <button
          type="button"
          className={`min-w-0 flex-1 px-3 py-2 text-left text-sm ${active ? "bg-accent-muted" : "hover:bg-muted/50"}`}
          onClick={onSelect}
        >
          <span className="line-clamp-2">{session.title}</span>
        </button>
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          aria-label={t("sessions.delete")}
          onClick={onDelete}
        >
          ×
        </Button>
      </div>
    </li>
  );
}
