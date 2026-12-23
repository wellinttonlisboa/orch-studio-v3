import { useQuery } from "@tanstack/react-query";
import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { SideNav } from "@/presentation/components/SideNav";
import { StatusBar } from "@/presentation/components/StatusBar";
import { TopBar } from "@/presentation/components/TopBar";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function AppShell({ children }: { children: ReactNode }) {
  const { settings } = useGateways();
  const themePreference = useUiStore((s) => s.themePreference);
  const locale = useUiStore((s) => s.locale);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);
  const navCollapsed = useUiStore((s) => s.navCollapsed);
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
    <div className="flex h-full min-h-0 flex-col overflow-hidden bg-surface-0">
      <TopBar />
      <div className="flex min-h-0 flex-1">
        <SideNav collapsed={navCollapsed} />
        <main className="min-w-0 flex-1 overflow-auto bg-surface-1 p-6">{children}</main>
      </div>
      <StatusBar />
    </div>
  );
}
