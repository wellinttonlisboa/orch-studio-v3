import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { resolveTheme, type ThemePreference, useUiStore } from "@/stores/uiStore";

const ORDER: ThemePreference[] = ["light", "dark", "system"];

export function ThemeToggle() {
  const { t } = useTranslation();
  const themePreference = useUiStore((s) => s.themePreference);
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const label = t(`commandPalette.theme.${themePreference}`);

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button animatedIcon="settings" variant="outline" size="icon-sm" aria-label={label} />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {ORDER.map((mode) => (
          <DropdownMenuItem
            key={mode}
            onClick={() => {
              setThemePreference(mode);
              const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
              const resolved = resolveTheme(mode, prefersDark);
              document.documentElement.classList.toggle("dark", resolved === "dark");
            }}
          >
            {t(`commandPalette.theme.${mode}`)}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
