import { useTranslation } from "react-i18next";
import { LanguageSwitcher } from "@/presentation/components/LanguageSwitcher";
import { ProjectSwitcher } from "@/presentation/components/ProjectSwitcher";
import { ThemeToggle } from "@/presentation/components/ThemeToggle";

export function TopBar() {
  const { t } = useTranslation();

  return (
    <header className="flex h-12 shrink-0 items-center justify-between border-b border-[var(--color-border-subtle)] bg-[var(--color-surface-2)] px-4">
      <div className="flex items-center gap-3">
        <div
          className="size-2 rounded-full bg-[var(--color-accent)] shadow-[0_0_12px_var(--color-accent-muted)]"
          aria-hidden
        />
        <span className="text-sm font-semibold tracking-tight">{t("app.title")}</span>
        <span className="rounded border border-[var(--color-border-subtle)] px-1.5 py-0.5 text-[10px] uppercase tracking-wider text-[var(--color-text-secondary)]">
          v3
        </span>
      </div>
      <div className="flex items-center gap-3">
        <ProjectSwitcher />
        <LanguageSwitcher />
        <ThemeToggle />
      </div>
    </header>
  );
}
