import { useTranslation } from "react-i18next";
import { IconButton } from "@/presentation/components/ui/icon-button";
import { useUiStore } from "@/stores/uiStore";

export function ThemeToggle() {
  const { t } = useTranslation();
  const theme = useUiStore((s) => s.theme);
  const toggleTheme = useUiStore((s) => s.toggleTheme);

  return (
    <IconButton
      icon="settings"
      variant="outline"
      size="sm"
      label={theme === "dark" ? t("theme.light") : t("theme.dark")}
      onClick={toggleTheme}
    />
  );
}
