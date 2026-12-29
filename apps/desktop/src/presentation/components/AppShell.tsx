import { useQuery } from "@tanstack/react-query";
import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { CommandPalette } from "@/presentation/components/CommandPalette";
import { CommandPaletteProvider } from "@/presentation/components/commandPaletteContext";
import { SideNav } from "@/presentation/components/SideNav";
import { StatusBar } from "@/presentation/components/StatusBar";
import { TopBar } from "@/presentation/components/TopBar";
import { ApprovalsBanner } from "@/presentation/features/approvals/ApprovalsBanner";
import { BottomPanel } from "@/presentation/features/bottom-panel/BottomPanel";
import { BottomPanelProvider } from "@/presentation/features/bottom-panel/bottomPanelContext";
import { LeaveApp } from "@/presentation/features/closing/LeaveApp";
import { AttentionNotices } from "@/presentation/features/notifications/AttentionNotices";
import { useLeaveProjectPages } from "@/presentation/hooks/useLeaveProjectPages";
import { cn } from "@/presentation/lib/cn";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function AppShell({ children }: { children: ReactNode }) {
  const { settings } = useGateways();
  useLeaveProjectPages();
  const themePreference = useUiStore((s) => s.themePreference);
  const locale = useUiStore((s) => s.locale);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);
  const { i18n } = useTranslation();
  const [prefersDark, setPrefersDark] = useState(
    () => window.matchMedia("(prefers-color-scheme: dark)").matches,
  );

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

  return (
    <CommandPaletteProvider>
      <BottomPanelProvider>
        <div className="flex h-full min-h-0 flex-col overflow-hidden bg-(image:--shell-gradient) bg-surface-docked">
          <TopBar />
          <CommandPalette />
          <AttentionNotices />
          <LeaveApp />
          <div className="flex min-h-0 flex-1">
            <SideNav />
            <div className="flex min-h-0 min-w-0 flex-1 flex-col">
              <main
                className={cn(
                  "flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto p-4 has-[[data-workbench]]:overflow-hidden has-[[data-workbench]]:p-0 md:p-6 md:has-[[data-workbench]]:p-0",
                  "has-[~[data-full]]:hidden",
                )}
              >
                <ApprovalsBanner />
                {children}
              </main>
              <BottomPanel />
            </div>
          </div>
          <StatusBar />
        </div>
      </BottomPanelProvider>
    </CommandPaletteProvider>
  );
}
