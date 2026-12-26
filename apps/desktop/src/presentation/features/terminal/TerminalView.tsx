import { useQueryClient } from "@tanstack/react-query";
import { Columns2Icon, PanelLeftIcon, PlusIcon, XIcon } from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Group, Panel, Separator } from "react-resizable-panels";
import { useTerminalAgentProfiles } from "@/application/useCases/agentProfile/useTerminalAgentProfiles";
import { useListTerminalSessions } from "@/application/useCases/terminal/useListTerminalSessions";
import { useStartTerminalSession } from "@/application/useCases/terminal/useStartTerminalSession";
import { useStopTerminalSession } from "@/application/useCases/terminal/useStopTerminalSession";
import { useWriteTerminalInput } from "@/application/useCases/terminal/useWriteTerminalInput";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import type { JournalEntry } from "@/domain/journal/journalEntry";
import { terminalScopeFromFeatureScope } from "@/domain/terminal/terminalApiScope";
import type { TerminalSession } from "@/domain/terminal/terminalSession";
import { OrchActiveCliSelector } from "@/presentation/components/orch/OrchActiveCliSelector";
import { OrchAgentProfileSelector } from "@/presentation/components/orch/OrchAgentProfileSelector";
import { OrchBrandWordmark } from "@/presentation/components/orch/OrchBrandWordmark";
import { Button } from "@/presentation/components/ui/button";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/presentation/components/ui/tooltip";
import { JournalInspectorDrawer } from "@/presentation/features/terminal/JournalInspectorDrawer";
import { JournalView } from "@/presentation/features/terminal/JournalView";
import {
  type NewTerminalPaletteAction,
  OrchNewTerminalPalette,
} from "@/presentation/features/terminal/OrchNewTerminalPalette";
import { TerminalXtermPane } from "@/presentation/features/terminal/TerminalXtermPane";

const JOURNAL_TAB = "__journal__";

export function TerminalView() {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("terminal");
  const agentsQuery = useDetectedAgents();
  const profilesQuery = useTerminalAgentProfiles(scope, activeProjectId, canUseProjectScope);
  const [activeProfileSlug, setActiveProfileSlug] = useState<string | null>(null);
  const [toolbarCliKind, setToolbarCliKind] = useState<string | null>(null);
  const sessionsQuery = useListTerminalSessions();
  const startSession = useStartTerminalSession();
  const stopSession = useStopTerminalSession();
  const writeInput = useWriteTerminalInput();

  const [openTabIds, setOpenTabIds] = useState<string[]>([]);
  const [activeTab, setActiveTab] = useState<string>(JOURNAL_TAB);
  const [splitEnabled, setSplitEnabled] = useState(false);
  const [secondarySessionId, setSecondarySessionId] = useState<string | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [selectedJournalId, setSelectedJournalId] = useState<string | null>(null);

  const sessions = sessionsQuery.data ?? [];
  const sessionById = useMemo(() => {
    const map = new Map<string, TerminalSession>();
    for (const session of sessions) {
      map.set(session.id, session);
    }
    return map;
  }, [sessions]);

  useEffect(() => {
    if (openTabIds.length === 0 && sessions.length > 0) {
      const running = sessions.filter((s) => s.state === "running" || s.state === "active");
      const seed = (running.length > 0 ? running : sessions).map((s) => s.id).slice(0, 4);
      setOpenTabIds(seed);
      if (activeTab === JOURNAL_TAB && seed[0]) {
        setActiveTab(seed[0]);
      }
    }
  }, [activeTab, openTabIds.length, sessions]);

  const invalidateSessions = useCallback(() => {
    void queryClient.invalidateQueries({ queryKey: ["terminal-sessions"] });
  }, [queryClient]);

  const openSessionTab = useCallback((sessionId: string) => {
    setActiveTab(sessionId);
    setOpenTabIds((prev) => (prev.includes(sessionId) ? prev : [...prev, sessionId]));
  }, []);

  const spawnTerminalSession = useCallback(
    async (action: NewTerminalPaletteAction) => {
      if (action.type === "journal") {
        setActiveTab(JOURNAL_TAB);
        return;
      }
      const useProject = action.scope === "project" && canUseProjectScope;
      const profile =
        activeProfileSlug != null
          ? profilesQuery.profiles.find((item) => item.slug === activeProfileSlug)
          : null;
      const cliFromProfile = profile?.providerId;
      const toolbarCli = toolbarCliKind && toolbarCliKind !== "shell" ? toolbarCliKind : null;
      const resolvedCli =
        action.type === "agent"
          ? action.agentKind
          : (toolbarCli ?? (cliFromProfile && cliFromProfile !== "shell" ? cliFromProfile : null));
      const created = await startSession.mutateAsync({
        projectId: useProject ? activeProjectId : null,
        workingDirectory: null,
        agentSlug: resolvedCli,
        cliProvider: resolvedCli ?? "shell",
        scope: terminalScopeFromFeatureScope(useProject ? "project" : "global"),
      });
      invalidateSessions();
      openSessionTab(created.id);
    },
    [
      activeProfileSlug,
      activeProjectId,
      canUseProjectScope,
      invalidateSessions,
      openSessionTab,
      profilesQuery.profiles,
      startSession,
      toolbarCliKind,
    ],
  );

  const launchFromPalette = useCallback(
    async (action: NewTerminalPaletteAction) => {
      try {
        await spawnTerminalSession(action);
      } catch {
        // PTY failures surface via React Query mutation state in future toolbar affordances.
      }
    },
    [spawnTerminalSession],
  );

  const onNewTerminalClick = useCallback(() => {
    void spawnTerminalSession({ type: "shell", scope: "global" });
  }, [spawnTerminalSession]);

  const onCloseTab = async (sessionId: string) => {
    setOpenTabIds((prev) => prev.filter((id) => id !== sessionId));
    if (activeTab === sessionId) {
      setActiveTab(JOURNAL_TAB);
    }
    if (secondarySessionId === sessionId) {
      setSecondarySessionId(null);
      setSplitEnabled(false);
    }
    const meta = sessionById.get(sessionId);
    if (meta && meta.state !== "exited" && meta.state !== "stopped") {
      await stopSession.mutateAsync(sessionId);
      invalidateSessions();
    }
  };

  const onRerunInTerminal = useCallback(
    async (entry: JournalEntry) => {
      const scopeWire =
        entry.scope === "project" || entry.scope === "card" ? entry.scope : "generic";
      const created = await startSession.mutateAsync({
        projectId: entry.projectId,
        cardId: entry.cardId,
        workingDirectory: entry.workingDirectory || null,
        agentSlug: entry.cliProvider,
        cliProvider: entry.cliProvider ?? "shell",
        scope: scopeWire,
        title: entry.commandOrTitle.slice(0, 80),
      });
      invalidateSessions();
      openSessionTab(created.id);
      if (entry.commandOrTitle) {
        window.setTimeout(() => {
          void writeInput.mutateAsync({
            sessionId: created.id,
            data: `${entry.commandOrTitle}\n`,
          });
        }, 450);
      }
    },
    [invalidateSessions, openSessionTab, startSession, writeInput],
  );

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
      const key = event.key.toLowerCase();
      if (mod && key === "t" && !event.shiftKey) {
        event.preventDefault();
        setPaletteOpen(true);
        return;
      }
      if (mod && event.shiftKey && key === "t") {
        event.preventDefault();
        setPaletteOpen(true);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const primarySessionId = activeTab !== JOURNAL_TAB ? activeTab : (openTabIds[0] ?? null);
  const splitSecondary =
    secondarySessionId && openTabIds.includes(secondarySessionId)
      ? secondarySessionId
      : (openTabIds.find((id) => id !== primarySessionId) ?? null);

  return (
    <div className="flex min-h-0 flex-1 flex-col bg-surface-0" data-testid="terminal-workspace">
      <header className="flex shrink-0 flex-wrap items-center gap-2 border-b border-border px-3 py-2">
        <OrchBrandWordmark className="mr-2" />
        <span className="text-sm font-medium text-muted-foreground">
          {t("terminal.workspace.title")}
        </span>
        <TooltipProvider delayDuration={300}>
          <div className="ml-auto flex flex-wrap items-center gap-1">
            <ScopeSwitcher
              scope={scope}
              onScopeChange={setScope}
              projectLabel={projectLabel}
              data-testid="terminal-scope-switcher"
            />
            <OrchAgentProfileSelector
              profiles={profilesQuery.profiles}
              value={activeProfileSlug}
              onValueChange={setActiveProfileSlug}
              data-testid="terminal-agent-profile-selector"
            />
            <OrchActiveCliSelector
              agents={agentsQuery.data?.agents ?? []}
              value={toolbarCliKind}
              onValueChange={setToolbarCliKind}
              data-testid="terminal-active-cli-selector"
            />
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  variant="outline"
                  size="icon"
                  animatedIcon="terminal"
                  data-testid="terminal-new"
                  aria-label={t("terminal.workspace.newTooltip")}
                  onClick={onNewTerminalClick}
                >
                  <PlusIcon className="size-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>{t("terminal.workspace.newTooltip")}</TooltipContent>
            </Tooltip>
            {activeTab !== JOURNAL_TAB ? (
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    variant="ghost"
                    size="icon"
                    onClick={() => void onCloseTab(activeTab)}
                    disabled={!openTabIds.includes(activeTab)}
                    aria-label={t("terminal.workspace.closeTabTooltip")}
                  >
                    <XIcon className="size-4" />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{t("terminal.workspace.closeTabTooltip")}</TooltipContent>
              </Tooltip>
            ) : null}
            {activeTab !== JOURNAL_TAB ? (
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label={t("terminal.workspace.journalTabTooltip")}
                    onClick={() => setActiveTab(JOURNAL_TAB)}
                  >
                    <PanelLeftIcon className="size-4" />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{t("terminal.workspace.journalTabTooltip")}</TooltipContent>
              </Tooltip>
            ) : null}
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  variant={splitEnabled ? "secondary" : "ghost"}
                  size="icon"
                  aria-pressed={splitEnabled}
                  aria-label={t("terminal.workspace.splitTooltip")}
                  onClick={() => {
                    setSplitEnabled((value) => !value);
                    if (!splitEnabled && primarySessionId && splitSecondary) {
                      setSecondarySessionId(splitSecondary);
                    }
                  }}
                  disabled={openTabIds.length < 2}
                >
                  <Columns2Icon className="size-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>{t("terminal.workspace.splitTooltip")}</TooltipContent>
            </Tooltip>
          </div>
        </TooltipProvider>
      </header>

      <Tabs
        value={activeTab}
        onValueChange={setActiveTab}
        className="flex min-h-0 flex-1 flex-col gap-0"
      >
        <TabsList variant="line" className="h-9 w-full justify-start rounded-none border-b px-2">
          {openTabIds.map((sessionId) => {
            const session = sessionById.get(sessionId);
            const title = session?.title ?? sessionId.slice(0, 8);
            return (
              <TabsTrigger
                key={sessionId}
                value={sessionId}
                className="group max-w-[12rem] gap-1 pr-1"
                data-testid="terminal-tab"
              >
                <span className="truncate">{title}</span>
              </TabsTrigger>
            );
          })}
          <TabsTrigger value={JOURNAL_TAB} data-testid="terminal-tab-journal">
            {t("terminal.workspace.journalTab")}
          </TabsTrigger>
        </TabsList>

        {openTabIds.map((sessionId) => (
          <TabsContent
            key={sessionId}
            value={sessionId}
            className="mt-0 flex min-h-0 flex-1 flex-col overflow-hidden p-0"
          >
            <div className="flex min-h-0 flex-1 flex-col">
              {splitEnabled && splitSecondary && splitSecondary !== sessionId ? (
                <Group orientation="horizontal" className="h-full min-h-0 flex-1">
                  <Panel id="terminal-primary" defaultSize="50%" minSize="25%" className="min-h-0">
                    <TerminalXtermPane sessionId={sessionId} />
                  </Panel>
                  <Separator className="w-1 bg-border/80 hover:bg-accent-brand/40" />
                  <Panel
                    id="terminal-secondary"
                    defaultSize="50%"
                    minSize="25%"
                    className="min-h-0"
                  >
                    <TerminalXtermPane sessionId={splitSecondary} />
                  </Panel>
                </Group>
              ) : (
                <TerminalXtermPane sessionId={sessionId} />
              )}
            </div>
          </TabsContent>
        ))}

        <TabsContent
          value={JOURNAL_TAB}
          className="mt-0 flex min-h-0 flex-1 flex-col overflow-hidden p-0"
        >
          <div className="flex min-h-0 min-w-0 flex-1 flex-col">
            <JournalView
              defaultProjectId={scope === "project" ? activeProjectId : null}
              selectedEntryId={selectedJournalId}
              onSelectEntry={setSelectedJournalId}
            />
          </div>
          <JournalInspectorDrawer
            entryId={selectedJournalId}
            onClose={() => setSelectedJournalId(null)}
            onRerun={(entry) => void onRerunInTerminal(entry)}
          />
        </TabsContent>
      </Tabs>

      <OrchNewTerminalPalette
        open={paletteOpen}
        onOpenChange={setPaletteOpen}
        agents={agentsQuery.data?.agents ?? []}
        canUseProjectScope={canUseProjectScope}
        onSelect={(action) => void launchFromPalette(action)}
      />
    </div>
  );
}
