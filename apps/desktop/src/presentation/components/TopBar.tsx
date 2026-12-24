import { useTranslation } from "react-i18next";
import { CommandPalette } from "@/presentation/components/CommandPalette";
import { LanguageSwitcher } from "@/presentation/components/LanguageSwitcher";
import { OrchBrandWordmark } from "@/presentation/components/orch/OrchBrandWordmark";
import { ThemeToggle } from "@/presentation/components/ThemeToggle";
import { Separator } from "@/presentation/components/ui/separator";

export function TopBar() {
  const { t } = useTranslation();

  return (
    <header className="flex h-titlebar shrink-0 items-center justify-between border-b border-border-hairline bg-surface-docked px-4">
      <h1 className="sr-only">{t("app.title")}</h1>
      <div className="flex items-center gap-3">
        <OrchBrandWordmark />
      </div>
      <div className="flex items-center gap-2">
        <CommandPalette />
        <Separator orientation="vertical" className="mx-1 h-6" />
        <LanguageSwitcher />
        <ThemeToggle />
      </div>
    </header>
  );
}
