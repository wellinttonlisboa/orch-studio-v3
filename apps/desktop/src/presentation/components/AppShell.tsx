import { useQuery } from "@tanstack/react-query";
import { useNavigate, useRouterState } from "@tanstack/react-router";
import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Group, Panel, Separator } from "react-resizable-panels";
import { useGateways } from "@/application/gateways";
import { CommandPalette } from "@/presentation/components/CommandPalette";
import { CommandPaletteProvider } from "@/presentation/components/commandPaletteContext";
import { ApprovalsBanner } from "@/presentation/features/approvals/ApprovalsBanner";
import { BottomPanel } from "@/presentation/features/bottom-panel/BottomPanel";
import { BottomPanelProvider } from "@/presentation/features/bottom-panel/bottomPanelContext";
import { LeaveApp } from "@/presentation/features/closing/LeaveApp";
import { IdeCenterTopBar } from "@/presentation/features/ide/IdeCenterTopBar";
import { IdeRail } from "@/presentation/features/ide/IdeRail";
import { IdeRightSidebar } from "@/presentation/features/ide/IdeRightSidebar";
import { IdeShellNavSync } from "@/presentation/features/ide/IdeShellNavSync";
import { IdeShortcuts } from "@/presentation/features/ide/IdeShortcuts";
import { IdeSidebarPeek } from "@/presentation/features/ide/IdeSidebarPeek";
import { IdeStackedWorkbench } from "@/presentation/features/ide/IdeStackedWorkbench";
import { IdeStatusBar } from "@/presentation/features/ide/IdeStatusBar";
import { IdeTitleBar } from "@/presentation/features/ide/IdeTitleBar";
import { navigateShellHref } from "@/presentation/features/ide/navigateShellHref";
import { WorkspaceSidebar } from "@/presentation/features/ide/WorkspaceSidebar";
import { NewRequestDialog } from "@/presentation/features/mission-control/NewRequestDialog";
import { AttentionNotices } from "@/presentation/features/notifications/AttentionNotices";
import { useLeaveProjectPages } from "@/presentation/hooks/useLeaveProjectPages";
import { useOpenWork } from "@/presentation/hooks/useOpenWork";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function AppShell({ children }: { children: ReactNode }) {
  const { settings } = useGateways();
  useLeaveProjectPages();
  const navigate = useNavigate();
  const themePreference = useUiStore((s) => s.themePreference);
  const locale = useUiStore((s) => s.locale);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);
  const sidebarOpen = useUiStore((s) => s.sidebarMode) === "expanded";
  const rightOpen = useIdeStore((s) => s.rightOpen);
  const selectedCardId = useIdeStore((s) => s.selectedCardId);
  const setSelectedCard = useIdeStore((s) => s.setSelectedCard);
  const setRightTab = useIdeStore((s) => s.setRightTab);
  const composerOpen = useIdeStore((s) => s.composerOpen);
  const composerType = useIdeStore((s) => s.composerType);
  const closeComposer = useIdeStore((s) => s.closeComposer);
  const openWork = useOpenWork();
  const goBack = useShellNavStore((s) => s.goBack);
  const goForward = useShellNavStore((s) => s.goForward);
  const closeTopPanel = useShellNavStore((s) => s.closeTopPanel);
  const { i18n } = useTranslation();
  const [prefersDark, setPrefersDark] = useState(
    () => window.matchMedia("(prefers-color-scheme: dark)").matches,
  );
  const location = useRouterState({
    select: (s) => ({
      pathname: s.location.pathname,
      search: s.location.search as { card?: string },
    }),
  });
  const boardPage = location.pathname === "/board" || location.pathname === "/board/";
  const activeProjectId = useUiStore((s) => s.activeProjectId);
  const boardCard = location.pathname.startsWith("/board/")
    ? location.pathname.slice("/board/".length).split("/")[0] || null
    : null;
  const cardId = selectedCardId ?? location.search.card ?? boardCard;

  const persistedSettings = useQuery({
    queryKey: ["settings", "app", "hydrate", settings.kind],
    queryFn: () => settings.getAppSettings(),
    staleTime: Number.POSITIVE_INFINITY,
  });

  useEffect(() => {
    if (!persistedSettings.data) {
      return;
    }
    setThemePreference(persistedSettings.data.theme);
    setLocale(persistedSettings.data.language);
  }, [persistedSettings.data, setLocale, setThemePreference]);

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => setPrefersDark(media.matches);
    media.addEventListener("change", listener);
    return () => media.removeEventListener("change", listener);
  }, []);

  useEffect(() => {
    const resolved = resolveTheme(themePreference, prefersDark);
    document.documentElement.classList.toggle("dark", resolved === "dark");
  }, [prefersDark, themePreference]);

  useEffect(() => {
    void i18n.changeLanguage(locale);
  }, [i18n, locale]);

  useEffect(() => {
    if (boardCard) {
      setSelectedCard(activeProjectId, boardCard);
    } else if (location.search.card) {
      setSelectedCard(activeProjectId, location.search.card);
    }
    if (location.pathname.startsWith("/git")) {
      setRightTab("git");
    }
  }, [
    activeProjectId,
    boardCard,
    location.pathname,
    location.search.card,
    setRightTab,
    setSelectedCard,
  ]);

  const walk = (href: string | null) => {
    if (href) {
      navigateShellHref(navigate as never, href);
    }
  };

  return (
    <CommandPaletteProvider>
      <BottomPanelProvider>
        <div className="flex h-full min-h-0 flex-col overflow-hidden bg-surface-frame">
          <CommandPalette />
          <AttentionNotices />
          <LeaveApp />
          <IdeShortcuts />
          <IdeShellNavSync />
          <NewRequestDialog
            open={composerOpen}
            projectId={activeProjectId}
            initialWorkType={composerType}
            onOpenChange={(open) => {
              if (!open) {
                closeComposer();
              }
            }}
            onStarted={(result, _workType, projectId) => {
              openWork({
                projectId,
                cardId: result.cardId,
                conversationId: result.sessionId,
              });
            }}
          />
          <Group orientation="horizontal" className="min-h-0 min-w-0 flex-1">
            <Panel id="shell" minSize="30%">
              <div className="flex h-full min-h-0 min-w-0 flex-col">
                <div className="flex h-titlebar shrink-0 items-stretch">
                  <IdeTitleBar onBack={() => walk(goBack())} onForward={() => walk(goForward())} />
                  <div className="min-w-0 flex-1">
                    <IdeCenterTopBar />
                  </div>
                </div>
                <div className="flex min-h-0 flex-1">
                  <div
                    className={cn(
                      "flex shrink-0 border-r border-border-hairline bg-surface-frame",
                      sidebarOpen ? "w-[320px]" : "w-rail",
                    )}
                  >
                    <IdeRail />
                    <IdeSidebarPeek />
                    {sidebarOpen ? <WorkspaceSidebar /> : null}
                  </div>
                  <div className="flex min-h-0 min-w-0 flex-1 flex-col bg-surface-canvas">
                    <main
                      className={cn(
                        "flex min-h-0 min-w-0 flex-1 flex-col overflow-auto has-[[data-workbench]]:p-0",
                        "has-[~[data-full]]:hidden",
                      )}
                    >
                      <ApprovalsBanner />
                      <IdeStackedWorkbench
                        projectId={activeProjectId}
                        cardId={cardId}
                        onClosePanel={() => walk(closeTopPanel())}
                      >
                        {children}
                      </IdeStackedWorkbench>
                    </main>
                    <BottomPanel />
                  </div>
                </div>
              </div>
            </Panel>
            {rightOpen && !boardPage && activeProjectId ? (
              <>
                <Separator className="w-px bg-border-hairline" />
                <Panel id="inspector" defaultSize="350px" minSize="280px" maxSize="420px">
                  <IdeRightSidebar projectId={activeProjectId} cardId={cardId} />
                </Panel>
              </>
            ) : null}
          </Group>
          <IdeStatusBar />
        </div>
      </BottomPanelProvider>
    </CommandPaletteProvider>
  );
}
