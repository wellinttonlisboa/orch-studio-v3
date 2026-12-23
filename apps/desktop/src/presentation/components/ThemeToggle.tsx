import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { useUiStore } from "@/stores/uiStore";

export function ThemeToggle() {
  const { t } = useTranslation();
  const theme = useUiStore((s) => s.theme);
  const toggleTheme = useUiStore((s) => s.toggleTheme);
  const label = theme === "dark" ? t("theme.light") : t("theme.dark");

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          animatedIcon="settings"
          variant="outline"
          size="icon-sm"
          aria-label={label}
          onClick={toggleTheme}
        />
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
