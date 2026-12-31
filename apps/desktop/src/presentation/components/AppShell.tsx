import { useQuery } from "@tanstack/react-query";
import { useRouterState } from "@tanstack/react-router";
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
import { IdeEditorSplit } from "@/presentation/features/ide/IdeEditorSplit";
import { IdeNewRequestComposer } from "@/presentation/features/ide/IdeNewRequestComposer";
import { IdeRail } from "@/presentation/features/ide/IdeRail";
import { IdeRightSidebar } from "@/presentation/features/ide/IdeRightSidebar";
import { IdeShellTabsSync } from "@/presentation/features/ide/IdeShellTabsSync";
import { IdeShortcuts } from "@/presentation/features/ide/IdeShortcuts";
import { IdeSidebarPeek } from "@/presentation/features/ide/IdeSidebarPeek";
import { IdeStatusBar } from "@/presentation/features/ide/IdeStatusBar";
import { IdeTabStrip } from "@/presentation/features/ide/IdeTabStrip";
import { IdeTitleBar } from "@/presentation/features/ide/IdeTitleBar";
import { WorkspaceSidebar } from "@/presentation/features/ide/WorkspaceSidebar";
import { AttentionNotices } from "@/presentation/features/notifications/AttentionNotices";
import { useLeaveProjectPages } from "@/presentation/hooks/useLeaveProjectPages";
import { cn } from "@/presentation/lib/cn";
import { useIdeStore } from "@/stores/ideStore";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function AppShell({ children }: { children: ReactNode }) {
  const { settings } = useGateways();
  useLeaveProjectPages();
  const themePreference = useUiStore((s) => s.themePreference);
  const locale = useUiStore((s) => s.locale);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);
  const sidebarOpen = useUiStore((s) => s.sidebarMode) === "expanded";
  const rightOpen = useIdeStore((s) => s.rightOpen);
  const selectedCardId = useIdeStore((s) => s.selectedCardId);
  const setSelectedCard = useIdeStore((s) => s.setSelectedCard);
  const setRightTab = useIdeStore((s) => s.setRightTab);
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

  return (
    <CommandPaletteProvider>
      <BottomPanelProvider>
        <div className="flex h-full min-h-0 flex-col overflow-hidden bg-surface-canvas">
          <IdeTitleBar />
          <CommandPalette />
          <AttentionNotices />
          <LeaveApp />
          <IdeShortcuts />
          <IdeShellTabsSync />
          <IdeNewRequestComposer />
          <div className="flex min-h-0 flex-1">
            <IdeRail />
            <IdeSidebarPeek />
            <Group orientation="horizontal" className="min-h-0 min-w-0 flex-1">
              {sidebarOpen ? (
                <>
                  <Panel id="workspace" defaultSize="248px" minSize="200px" maxSize="420px">
                    <WorkspaceSidebar />
                  </Panel>
                  <Separator className="w-1 bg-border-hairline" />
                </>
              ) : null}
              <Panel id="workbench" minSize="30%">
                <div className="flex h-full min-h-0 min-w-0 flex-col">
                  <IdeTabStrip />
                  <main
                    className={cn(
                      "flex min-h-0 min-w-0 flex-1 flex-col overflow-auto p-4 has-[[data-workbench]]:p-0",
                      "has-[~[data-full]]:hidden",
                    )}
                  >
                    <ApprovalsBanner />
                    <IdeEditorSplit projectId={activeProjectId} cardId={cardId}>
                      {children}
                    </IdeEditorSplit>
                  </main>
                  <BottomPanel />
                </div>
              </Panel>
              {rightOpen && cardId ? (
                <>
                  <Separator className="w-1 bg-border-hairline" />
                  <Panel id="inspector" defaultSize="276px" minSize="240px" maxSize="420px">
                    <IdeRightSidebar projectId={activeProjectId} cardId={cardId} />
                  </Panel>
                </>
              ) : null}
            </Group>
          </div>
          <IdeStatusBar />
        </div>
      </BottomPanelProvider>
    </CommandPaletteProvider>
  );
}
