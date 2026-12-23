import { useTranslation } from "react-i18next";
import { CommandPalette } from "@/presentation/components/CommandPalette";
import { LanguageSwitcher } from "@/presentation/components/LanguageSwitcher";
import { ProjectSwitcher } from "@/presentation/components/ProjectSwitcher";
import { ThemeToggle } from "@/presentation/components/ThemeToggle";
import { Badge } from "@/presentation/components/ui/badge";
import { Separator } from "@/presentation/components/ui/separator";

export function TopBar() {
  const { t } = useTranslation();

  return (
    <header className="flex h-titlebar shrink-0 items-center justify-between border-b border-border-hairline bg-surface-2/90 px-4 backdrop-blur-md">
      <div className="flex items-center gap-3">
        <div
          className="size-2 rounded-full bg-accent-brand shadow-[0_0_12px_var(--accent-muted)]"
          aria-hidden
        />
        <span className="text-sm font-semibold tracking-tight">{t("app.title")}</span>
        <Badge variant="outline">v3</Badge>
      </div>
      <div className="flex items-center gap-2">
        <CommandPalette />
        <ProjectSwitcher />
        <Separator orientation="vertical" className="mx-1 h-6" />
        <LanguageSwitcher />
        <ThemeToggle />
      </div>
    </header>
  );
}
