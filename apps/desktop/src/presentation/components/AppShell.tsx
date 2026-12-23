import { type ReactNode, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { SideNav } from "@/presentation/components/SideNav";
import { StatusBar } from "@/presentation/components/StatusBar";
import { TopBar } from "@/presentation/components/TopBar";
import { useUiStore } from "@/stores/uiStore";

export function AppShell({ children }: { children: ReactNode }) {
  const theme = useUiStore((s) => s.theme);
  const locale = useUiStore((s) => s.locale);
  const navCollapsed = useUiStore((s) => s.navCollapsed);
  const { i18n } = useTranslation();

  useEffect(() => {
    document.documentElement.classList.toggle("dark", theme === "dark");
  }, [theme]);

  useEffect(() => {
    void i18n.changeLanguage(locale);
  }, [i18n, locale]);

  return (
    <div className="flex h-full min-h-0 flex-col overflow-hidden bg-[var(--color-surface-0)]">
      <TopBar />
      <div className="flex min-h-0 flex-1">
        <SideNav collapsed={navCollapsed} />
        <main className="min-w-0 flex-1 overflow-auto bg-[var(--color-surface-1)] p-6">
          {children}
        </main>
      </div>
      <StatusBar />
    </div>
  );
}
