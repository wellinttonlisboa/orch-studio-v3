import { useTranslation } from "react-i18next";
import { useUiStore } from "@/stores/uiStore";

export function ThemeToggle() {
  const { t } = useTranslation();
  const theme = useUiStore((s) => s.theme);
  const toggleTheme = useUiStore((s) => s.toggleTheme);

  return (
    <button
      type="button"
      onClick={toggleTheme}
      className="rounded border border-[var(--color-border-subtle)] px-2 py-1 text-xs text-[var(--color-text-secondary)] hover:bg-[var(--color-surface-3)]"
      aria-label={theme === "dark" ? t("theme.light") : t("theme.dark")}
    >
      {theme === "dark" ? "☀" : "☾"}
    </button>
  );
}
