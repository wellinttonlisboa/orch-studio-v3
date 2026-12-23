import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { SideNav } from "@/presentation/components/SideNav";
import { StatusBar } from "@/presentation/components/StatusBar";
import { TopBar } from "@/presentation/components/TopBar";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function AppShell({ children }: { children: ReactNode }) {
  const themePreference = useUiStore((s) => s.themePreference);
  const locale = useUiStore((s) => s.locale);
  const navCollapsed = useUiStore((s) => s.navCollapsed);
  const { i18n } = useTranslation();
  const [prefersDark, setPrefersDark] = useState(
    () => window.matchMedia("(prefers-color-scheme: dark)").matches,
  );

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
